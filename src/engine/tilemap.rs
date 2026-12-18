use std::collections::HashMap;

use avian::prelude::*;
use bevy::prelude::*;
use tiles::prelude::*;

use bevy::ecs::relationship::RelationshipSourceCollection;
use bevy::ecs::schedule::{Chain, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use serde::{Deserialize, Serialize};

use crate::engine::bitmap::{Bitmap, DIRECTIONS, Neighbors};
use crate::engine::editor::EditorState;
use crate::engine::file_dialog::{LoadFile, poll_load_file};
use crate::engine::skew::{quad_bundle, quad_bundle_tile};
use crate::engine::{CursorPos, SCALE, load_ron, load_ron_absolute, store_ron};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileSet {
    pub atlas: String,
    pub width: usize,
    pub height: usize,
    pub tilesize: UVec2,
    pub tiles: HashMap<Neighbors, UVec2>,
    pub default: UVec2,
    pub empty: UVec2,
}

impl TileSet {
    pub fn new(
        texture: &str,
        width: usize,
        height: usize,
        tilesize: UVec2,
        default: UVec2,
        empty: UVec2,
    ) -> Self {
        Self {
            atlas: texture.to_string(),
            width,
            height,
            tilesize,
            default,
            empty,
            tiles: HashMap::new(),
        }
    }

    pub fn get_atlas_pos(&self, bitmask: Neighbors) -> Option<UVec2> {
        Some(self.tiles.get(&bitmask)? * self.tilesize)
    }

    pub fn get_tile_pos(&self, bitmask: Neighbors) -> Option<UVec2> {
        self.tiles.get(&bitmask).cloned()
    }

    pub fn get_tile_index(&self, tile: UVec2) -> usize {
        tile.y as usize * self.width + tile.x as usize
    }

    pub fn get_pos_from_index(&self, index: u32) -> UVec2 {
        UVec2::new(index % self.width as u32, index / self.width as u32)
    }

    pub fn get_atlas_size(&self) -> UVec2 {
        UVec2::new(
            self.width as u32 * self.tilesize.x,
            self.height as u32 * self.tilesize.y,
        )
    }
}

#[derive(Resource, Debug, Default, Clone)]
pub struct AtlasDB {
    pub atlases: Vec<(TileSet, Handle<Image>)>,
}

impl AtlasDB {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(&mut self, server: &mut ResMut<AssetServer>, resource: &str) -> usize {
        let tileset: TileSet = load_ron(resource).unwrap();
        let atlas = server.load(&tileset.atlas);
        self.atlases.push((tileset, atlas));
        self.atlases.len() - 1
    }
}

#[derive(Component, Debug, Clone)]
pub struct TileMap {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Entity>,
    pub queue: Vec<(Entity, usize)>,
    bitmap: Bitmap,
    tileset: TileSet,
    pub physics: bool,
    pub autotile: bool,
    pub depth: i32,
    pub z: f32,
    pub selected_texture: String,
}

impl TileMap {
    pub fn new(
        width: usize,
        height: usize,
        tileset: TileSet,
        depth: i32,
        autotile: bool,
        physics: bool,
        selected_texture: String,
        z: f32,
    ) -> Self {
        Self {
            width,
            height,
            bitmap: Bitmap::new(width, height, IVec2::ZERO),
            queue: Vec::new(),
            tileset,
            tiles: vec![Entity::new(); width * height],
            depth,
            physics,
            autotile,
            selected_texture,
            z,
        }
    }

    pub fn set_tile_bit_basic(&mut self, pos: UVec2, value: bool, fallback: Option<UVec2>) {
        self.bitmap.set(pos.as_ivec2(), value);
        let entity = self.tiles[pos.y as usize * self.width + pos.x as usize];
        let index = if value {
            if self.autotile
                && let Some(&tile) = self
                    .tileset
                    .tiles
                    .get(&self.bitmap.neighbors(pos.as_ivec2()))
            {
                self.tileset.get_tile_index(tile)
            } else {
                let default = match fallback {
                    Some(f) => f,
                    None => self.tileset.default,
                };
                self.tileset.get_tile_index(default)
            }
        } else {
            self.tileset.get_tile_index(self.tileset.empty)
        };
        self.queue.push((entity, dbg!(index)));
    }

    pub fn set_tile_bit(&mut self, pos: UVec2, value: bool, fallback: Option<UVec2>) {
        self.set_tile_bit_basic(pos, value, fallback);

        if !self.autotile {
            return;
        }

        for direction in DIRECTIONS {
            let pos = pos.as_ivec2() + direction;
            if let Some(bit) = self.bitmap.get(pos) {
                self.set_tile_bit_basic(pos.as_uvec2(), bit, fallback);
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TilemapSpawnInfo {
    pub depth: f32,
    pub tileset: String,
    pub physics: bool,
    pub autotile: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerInfo {
    pub depths: HashMap<i32, TilemapSpawnInfo>,
    pub width: usize,
    pub height: usize,
}

#[derive(Resource, Debug, Clone)]
pub struct TilemapDB {
    pub tilemaps: HashMap<i32, Entity>,
    pub layers: LayerInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveableTilemapDB {
    pub map: HashMap<i32, usize>,
    pub tilemaps: Vec<SaveableTilemap>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveableTilemap {
    pub states: Vec<(bool, UVec2)>,
    pub layer: i32,
}

impl TilemapDB {
    pub fn new(layer_info: &str) -> Self {
        Self {
            tilemaps: HashMap::new(),
            layers: load_ron(layer_info).unwrap(),
        }
    }

    pub fn add_tilemap(&mut self, depth: i32, entity: Entity) {
        if self.tilemaps.insert(depth, entity).is_some() {
            panic!("Two tilemaps with the same depth!")
        }
    }
}

pub fn create_tilemap(
    depth: i32,
    commands: &mut Commands,
    tilemap_db: &mut ResMut<TilemapDB>,
    atlas_db: &mut ResMut<AtlasDB>,
    assets: &mut ResMut<AssetServer>,
    fill: bool,
) -> Entity {
    let TilemapSpawnInfo {
        depth: z,
        tileset: tileset_path,
        physics,
        autotile,
    } = tilemap_db.layers.depths[&depth].clone();
    let width = tilemap_db.layers.width;
    let height = tilemap_db.layers.height;

    atlas_db.load(assets, &tileset_path);
    let tileset: TileSet = load_ron(&tileset_path).unwrap();
    let mut tilemap = TileMap::new(
        width,
        height,
        tileset.clone(),
        depth,
        autotile,
        physics,
        tileset_path.clone(),
        z,
    );

    let texture: Handle<Image> = assets.load(tileset.atlas.clone());
    let size = TilemapSize::new(width as u32, height as u32);
    let mut storage = TileStorage::empty(size);

    let scale = 3.0;
    let (tile_width, tile_height) = (tileset.tilesize.x, tileset.tilesize.y);

    let entity = commands.spawn_empty().id();
    tilemap_db.add_tilemap(depth, entity);

    if fill {
        tilemap_fill(commands, entity, &mut tilemap, &mut storage, &size);
    }

    let tile_size = TilemapTileSize::new(tile_width as f32, tile_height as f32);
    let grid_size = tile_size.into();
    let map_type = TilemapType::default();

    commands.entity(entity).insert(TilemapBundle {
        grid_size,
        map_type,
        size,
        storage,
        texture: TilemapTexture::Single(texture),
        tile_size,
        anchor: TilemapAnchor::Center,
        transform: Transform::from_scale(Vec3::new(scale, scale, 1.0))
            .with_translation(Vec3::new(0.0, 0.0, z)),
        ..Default::default()
    });
    commands.entity(entity).insert(tilemap);

    entity
}

pub fn create_tilemap_system(depth: i32, fill: bool) -> ScheduleConfigs<ScheduleSystem> {
    (move |mut commands: Commands,
           mut tilemap_db: ResMut<TilemapDB>,
           mut atlas_db: ResMut<AtlasDB>,
           mut assets: ResMut<AssetServer>| {
        create_tilemap(
            depth,
            &mut commands,
            &mut tilemap_db,
            &mut atlas_db,
            &mut assets,
            fill,
        );
    })
    .into_configs()
}

pub fn save_tilemaps(
    db: &Res<TilemapDB>,
    q_tilemaps: &Query<(&TileMap, &TileStorage, &TilemapSize)>,
    q_tiles: &Query<&TileTextureIndex>,
) -> SaveableTilemapDB {
    let mut map = HashMap::new();
    let mut tilemaps = Vec::new();

    for (&layer, &entity) in &db.tilemaps {
        let (tilemap, storage, size) = q_tilemaps.get(entity).unwrap();

        let mut states = Vec::new();
        for y in 0..size.y {
            for x in 0..size.x {
                let position = TilePos::new(x, y);
                states.push(match storage.get(&position) {
                    Some(entity) => (
                        true,
                        tilemap
                            .tileset
                            .get_pos_from_index(q_tiles.get(entity).unwrap().0),
                    ),
                    None => (false, tilemap.tileset.empty),
                });
            }
        }

        tilemaps.push(SaveableTilemap { states, layer });
        map.insert(layer, tilemaps.len() - 1);
    }

    SaveableTilemapDB { map, tilemaps }
}

pub fn save_tilemaps_system(file: &'static str) -> ScheduleConfigs<ScheduleSystem> {
    (|db: Res<TilemapDB>,
      q_tilemaps: Query<(&TileMap, &TileStorage, &TilemapSize)>,
      q_tiles: Query<&TileTextureIndex>| {
        let db = save_tilemaps(&db, &q_tilemaps, &q_tiles);
        store_ron(file, db);
    })
    .into_configs()
}

#[derive(Component)]
pub struct LoadTilemapsDialog;

fn poll_load_tilemaps(
    mut commands: Commands,
    mut tilemap_db: ResMut<TilemapDB>,
    mut atlas_db: ResMut<AtlasDB>,
    mut assets: ResMut<AssetServer>,
    mut q_tilemaps: Query<(&mut TileMap, &mut TileStorage)>,
    q_tiles: Query<&TilePos>,
    q_dialog: Query<(Entity, &mut LoadFile), With<LoadTilemapsDialog>>,
) {
    for (entity, mut load) in q_dialog {
        if let Some(path) = poll_load_file(&mut load) {
            commands.entity(entity).despawn();

            for (_, &entity) in &tilemap_db.tilemaps {
                let (mut tilemap, mut storage) = q_tilemaps.get_mut(entity).unwrap();
                tilemap_clear(&mut commands, &mut tilemap, &mut storage, &q_tiles);
                commands.entity(entity).despawn();
            }
            tilemap_db.tilemaps.clear();

            let data: SaveableTilemapDB = load_ron_absolute(path).unwrap();

            for (&layer, &index) in &data.map {
                let data = data.tilemaps[index].clone();

                let entity = create_tilemap(
                    layer,
                    &mut commands,
                    &mut tilemap_db,
                    &mut atlas_db,
                    &mut assets,
                    false,
                );
                let (width, height) = (tilemap_db.layers.width, tilemap_db.layers.height);
                commands.queue(move |world: &mut World| {
                    let mut tilemap = world.get_mut::<TileMap>(entity).unwrap();
                    for x in 0..width {
                        for y in 0..height {
                            let pos = UVec2::new(x as u32, y as u32);
                            let i = y * width + x;
                            let (state, id) = data.states[i];
                            tilemap.set_tile_bit(pos, dbg!(state), Some(id));
                        }
                    }
                });
            }
        }
    }
}

fn tilemap_spawn_tile(
    commands: &mut Commands,
    tilemap: &mut TileMap,
    storage: &mut TileStorage,
    tilemap_entity: Entity,
    pos: TilePos,
    fallback: Option<UVec2>,
) {
    let (tile_width, tile_height) = (tilemap.tileset.tilesize.x, tilemap.tileset.tilesize.y);
    let (width, height) = (tilemap.width, tilemap.height);

    let mut entity = commands.spawn(TileBundle {
        position: pos,
        tilemap_id: TilemapId(tilemap_entity),
        texture_index: TileTextureIndex(tilemap.tileset.get_tile_index(if tilemap.autotile {
            tilemap.tileset.default
        } else {
            fallback.unwrap_or(tilemap.tileset.default)
        }) as u32),
        ..Default::default()
    });
    if tilemap.physics {
        entity.insert((
            DebugRender::none(),
            RigidBody::Static,
            Collider::rectangle(tile_width as f32 * SCALE, tile_height as f32 * SCALE),
            Transform::from_xyz(
                (pos.x * tile_width) as f32 * SCALE
                    - ((width - 1) as u32 * tile_width) as f32 * SCALE / 2.0,
                (pos.y * tile_height) as f32 * SCALE
                    - ((height - 1) as u32 * tile_height) as f32 * SCALE / 2.0,
                0.0,
            ),
        ));
    }
    let entity = entity.id();
    tilemap.tiles[pos.y as usize * width + pos.x as usize] = entity;
    tilemap.set_tile_bit(pos.into(), true, fallback);
    storage.set(&pos, entity);
}

fn edit(
    mut commands: Commands,
    cursor: Res<CursorPos>,
    mut editor: ResMut<EditorState>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    assets: Res<AssetServer>,
    tilemap_query: Query<
        (
            Entity,
            &mut TileMap,
            &mut TileStorage,
            &mut TilemapTexture,
            &mut Transform,
            &TilemapSize,
            &TilemapGridSize,
            &TilemapTileSize,
            &TilemapType,
            &TilemapAnchor,
            &GlobalTransform,
        ),
        Without<Camera2d>,
    >,
    q_tiles: Query<&TilePos>,
) {
    for (
        tilemap_entity,
        mut tilemap,
        mut storage,
        mut texture,
        mut transform,
        map_size,
        grid_size,
        tile_size,
        map_type,
        anchor,
        global_transform,
    ) in tilemap_query
    {
        if tilemap.depth != editor.tilemap_layer {
            continue;
        }

        let tilemap = tilemap.as_mut();

        let (tile_width, tile_height) = (tilemap.tileset.tilesize.x, tilemap.tileset.tilesize.y);
        let (width, height) = (tilemap.width, tilemap.height);

        if tilemap.physics != editor.tilemap_physics {
            tilemap.physics = editor.tilemap_physics;
            for entity in storage.iter() {
                if let Some(entity) = entity {
                    let pos = q_tiles.get(*entity).unwrap();
                    let mut entity = commands.entity(*entity);
                    if tilemap.physics {
                        entity.insert((
                            DebugRender::none(),
                            RigidBody::Static,
                            Collider::rectangle(
                                tile_width as f32 * SCALE,
                                tile_height as f32 * SCALE,
                            ),
                            Transform::from_xyz(
                                (pos.x * tile_width) as f32 * SCALE
                                    - ((width - 1) as u32 * tile_width) as f32 * SCALE / 2.0,
                                (pos.y * tile_height) as f32 * SCALE
                                    - ((height - 1) as u32 * tile_height) as f32 * SCALE / 2.0,
                                0.0,
                            ),
                        ));
                    } else {
                        entity.remove::<(DebugRender, RigidBody, Collider, Transform)>();
                    }
                }
            }
        }

        tilemap.autotile = editor.tilemap_autotile;

        if editor.tilemap_clear {
            tilemap_clear(&mut commands, tilemap, &mut storage, &q_tiles);
            editor.tilemap_clear = false;
        }

        if editor.tilemap_fill {
            tilemap_fill(
                &mut commands,
                tilemap_entity,
                tilemap,
                &mut storage,
                map_size,
            );
            editor.tilemap_fill = false;
        }

        if editor.tilemap_selection != tilemap.selected_texture {
            let tileset: TileSet = load_ron(&editor.tilemap_selection).unwrap();
            warn!("Cannot yet update the entire tileset, but the image will be changed.");
            *texture = TilemapTexture::Single(assets.load(&tileset.atlas));
            tilemap.selected_texture = editor.tilemap_selection.clone();
        }

        if editor.tilemap_z != tilemap.z {
            tilemap.z = editor.tilemap_z;
            transform.translation.z = tilemap.z;
        }

        if let Some(pos) = TilePos::from_world_pos(
            &(cursor.0 / global_transform.scale().xy()),
            map_size,
            grid_size,
            tile_size,
            map_type,
            anchor,
        ) {
            if mouse_input.pressed(MouseButton::Left)
                && (storage.get(&pos).is_none() || !tilemap.autotile)
            {
                tilemap_spawn_tile(
                    &mut commands,
                    tilemap,
                    &mut storage,
                    tilemap_entity,
                    pos,
                    Some(editor.tilemap_tile),
                );
            }
            if mouse_input.pressed(MouseButton::Right)
                && let Some(entity) = storage.get(&pos)
            {
                commands.entity(entity).despawn();
                tilemap.set_tile_bit(pos.into(), false, None);
                storage.remove(&pos);
            }
        }
    }
}

fn tilemap_process(q_tileset: Query<&mut TileMap>, mut q_tile: Query<&mut TileTextureIndex>) {
    for mut tileset in q_tileset {
        for (entity, index) in tileset.queue.drain(..) {
            if let Ok(mut tile) = q_tile.get_mut(entity) {
                tile.0 = index as u32
            }
        }
    }
}

fn tilemap_clear(
    commands: &mut Commands,
    tilemap: &mut TileMap,
    storage: &mut TileStorage,
    q_tiles: &Query<&TilePos>,
) {
    for entity in storage.clone().iter() {
        if let Some(entity) = entity {
            let pos = q_tiles.get(*entity).unwrap();
            commands.entity(*entity).despawn();
            tilemap.set_tile_bit(pos.into(), false, None);
            storage.remove(&pos);
        }
    }
}

fn tilemap_fill(
    commands: &mut Commands,
    tilemap_entity: Entity,
    tilemap: &mut TileMap,
    storage: &mut TileStorage,
    map_size: &TilemapSize,
) {
    let (tile_width, tile_height) = (tilemap.tileset.tilesize.x, tilemap.tileset.tilesize.y);
    let (width, height) = (tilemap.width, tilemap.height);
    for x in 0..map_size.x {
        for y in 0..map_size.y {
            let position = TilePos::new(x, y);
            let mut entity = commands.spawn(TileBundle {
                position,
                tilemap_id: TilemapId(tilemap_entity),
                texture_index: TileTextureIndex(
                    tilemap.tileset.get_tile_index(tilemap.tileset.default) as u32,
                ),
                ..Default::default()
            });
            if tilemap.physics {
                entity.insert((
                    DebugRender::none(),
                    RigidBody::Static,
                    Collider::rectangle(tile_width as f32 * SCALE, tile_height as f32 * SCALE),
                    Transform::from_xyz(
                        (x * tile_width) as f32 * SCALE
                            - ((width - 1) as u32 * tile_width) as f32 * SCALE / 2.0,
                        (y * tile_height) as f32 * SCALE
                            - ((height - 1) as u32 * tile_height) as f32 * SCALE / 2.0,
                        0.0,
                    ),
                ));
            }
            let entity = entity.id();
            tilemap.tiles[position.y as usize * tilemap.width + position.x as usize] = entity;
            storage.set(&position, entity);
        }
    }
}

fn spawn_tilemaps(layer_info: &str) -> ScheduleConfigs<ScheduleSystem> {
    let info: LayerInfo = load_ron(layer_info).unwrap();

    let configs = info
        .depths
        .keys()
        .map(|d| create_tilemap_system(*d, true))
        .collect::<Vec<_>>();

    ScheduleConfigs::Configs {
        configs,
        collective_conditions: Vec::new(),
        metadata: Chain::default(),
    }
}

fn update_layer_info(mut state: ResMut<EditorState>, mut db: ResMut<TilemapDB>) {
    let Some(layer) = db.layers.depths.get_mut(&state.tilemap_layer) else {
        return;
    };
    layer.autotile = state.tilemap_autotile;
    layer.physics = state.tilemap_physics;
    if layer.tileset != state.tilemap_selection {
        layer.tileset = state.tilemap_selection.clone();
    }
    layer.depth = state.tilemap_z;
}

pub struct TilemapPlugin {
    layers: &'static str,
}

impl TilemapPlugin {
    pub fn new(layers: &'static str) -> Self {
        Self { layers }
    }
}

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AtlasDB::new());
        app.insert_resource(TilemapDB::new(self.layers));

        app.add_systems(Startup, spawn_tilemaps(self.layers));
        app.add_systems(PreUpdate, edit);
        app.add_systems(
            FixedUpdate,
            (tilemap_process, update_layer_info, poll_load_tilemaps),
        );
    }
}
