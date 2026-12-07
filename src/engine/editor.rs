use bevy::{
    feathers::{
        containers::{
            group, group_body, group_header, pane, pane_body, pane_header, subpane, subpane_body,
            subpane_header,
        },
        controls::{
            FeathersButton, FeathersCheckbox, FeathersNumberInput, FeathersSelect, HardLimit,
            NumberInputValue, OptionIndex, list_rows_from_strings,
        },
        display::{caption, label},
        theme::ThemeBackgroundColor,
        tokens,
    },
    prelude::*,
    ui::{Checked, Selected},
    ui_widgets::{Activate, ValueChange, checkbox_self_update},
};
use ron::ser::PrettyConfig;
use tiles::prelude::*;

use crate::engine::{
    file_dialog::{spawn_load_dialog, spawn_save_dialog},
    load_ron,
    tilemap::{LayerInfo, LoadTilemapsDialog, TileMap, TilemapDB, save_tilemaps},
};

macro_rules! widget_names {
    ($($Name:ident),* $(,)?) => {
        $(
            #[derive(Component, Default, Debug, Clone, Copy)]
            pub struct $Name;
        )*
    };
}

widget_names!(
    TilesetSelection,
    EditorLayerInput,
    AutotileCheckbox,
    PhysicsCheckbox,
    TilemapTileInput,
    TilemapDepthSelection,
);

#[derive(Resource, Debug, Clone)]
pub struct EditorState {
    pub tilemap_layer: i32,
    pub tilemap_selection: String,
    pub tilemap_autotile: bool,
    pub tilemap_physics: bool,
    pub tilemap_z: f32,
    pub tilemap_clear: bool,
    pub tilemap_fill: bool,
    pub tilemap_tile: UVec2,
}

impl EditorState {
    pub fn from_layers(layers: &str) -> Self {
        let layers: LayerInfo = load_ron(layers).unwrap();
        let layer = layers.depths[&0].clone();
        Self {
            tilemap_layer: -1,
            tilemap_selection: layer.tileset,
            tilemap_autotile: layer.autotile,
            tilemap_physics: layer.physics,
            tilemap_z: dbg!(layer.depth),
            ..Default::default()
        }
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            tilemap_layer: 0,
            tilemap_selection: "tileset/bricks.ron".into(),
            tilemap_autotile: true,
            tilemap_physics: true,
            tilemap_z: 0.0,
            tilemap_clear: false,
            tilemap_fill: false,
            tilemap_tile: UVec2::ZERO,
        }
    }
}

const ATLASES: &[&str] = &[
    "tileset/bricks.ron",
    "tileset/example.ron",
    "tileset/rocks.ron",
];

fn editor() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            padding: px(20),
        }
        Children [
            Node {
                height: percent(100),
                padding: px(8),
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Start,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
            }
            ThemeBackgroundColor(tokens::WINDOW_BG)
            Children [
                @pane() Children [
                    @pane_header() Children [
                        @caption("Level editor")
                    ]
                    --
                    @pane_body() Children [
                        @tilemap_editor()
                    ]
                ]
            ]
        ]
    }
}

fn tilemap_editor() -> impl Scene {
    bsn! {
        @subpane() Children [
            @subpane_header() Children [
                @caption("Tilemaps")
            ]
            --
            @subpane_body()
            Children [
                @layer_selection()
                --
                @depth_selection()
                --
                @atlas_selection()
                --
                @autotile_checkbox()
                --
                @physics_checkbox()
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Clear") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut state: ResMut<EditorState>| {
                    state.tilemap_clear = true;
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Fill") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut state: ResMut<EditorState>| {
                    state.tilemap_fill = true;
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Save layers") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut commands: Commands, db: Res<TilemapDB>| {
                    spawn_save_dialog(
                        &mut commands,
                        ron::ser::to_string_pretty(&db.layers, ron::ser::PrettyConfig::default().struct_names(true)).unwrap()
                    );
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Save level") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>,
                    mut commands: Commands,
                    db: Res<TilemapDB>,
                    q_tilemaps: Query<(&TileMap, &TileStorage, &TilemapSize)>,
                    q_tiles: Query<&TileTextureIndex>
                | {
                    let data = save_tilemaps(&db, &q_tilemaps, &q_tiles);
                    spawn_save_dialog(
                        &mut commands,
                        ron::ser::to_string_pretty(&data, ron::ser::PrettyConfig::default().struct_names(true)).unwrap()
                    );
                })
                --
                @FeathersButton {
                    @caption: bsn! { @caption("Load level") }
                }
                Node {
                    flex_grow: 1.0,
                }
                on(|activate: On<Activate>, mut commands: Commands| {
                    let entity = spawn_load_dialog(&mut commands);
                    commands.entity(entity).insert(LoadTilemapsDialog);
                })
            ]
        ]
    }
}

fn layer_selection() -> impl Scene {
    bsn! {
        @horizontal()
        Children [
            @label("Layer: ")
            --
            EditorLayerInput
            @FeathersNumberInput
            NumberInputValue::I32(-1)
            Node {
                width: px(60.0),
            }
            on(|
                change: On<ValueChange<i32>>,
                mut commands: Commands,
                mut state: ResMut<EditorState>,
                tilemap_db: Res<TilemapDB>,
                q_tilemap: Query<&TileMap>,
                q_physics: Query<Entity, With<PhysicsCheckbox>>,
                q_autotile: Query<Entity, With<AutotileCheckbox>>,
                q_selection: Query<Entity, With<TilesetSelection>>,
                q_depth: Query<Entity, With<TilemapDepthSelection>>,
                q_children: Query<&Children>,
                q_option: Query<&OptionIndex>,
            | {
                if state.tilemap_layer == change.value {
                    return;
                }
                state.tilemap_layer = change.value;
                if let Some(entity) = tilemap_db.tilemaps.get(&state.tilemap_layer) {
                    let tilemap = q_tilemap.get(*entity).unwrap();

                    state.tilemap_physics = tilemap.physics;
                    state.tilemap_autotile = tilemap.autotile;
                    state.tilemap_selection = tilemap.selected_texture.clone();
                    state.tilemap_z = tilemap.z;

                    let mut depth = commands.entity(q_depth.single().unwrap());
                    depth.insert(NumberInputValue::F32(tilemap.z));

                    let mut checkbox = commands.entity(q_physics.single().unwrap());
                    if tilemap.physics {
                        checkbox.insert(Checked);
                    } else {
                        checkbox.remove::<Checked>();
                    }

                    let mut checkbox = commands.entity(q_autotile.single().unwrap());
                    if tilemap.autotile {
                        checkbox.insert(Checked);
                    } else {
                        checkbox.remove::<Checked>();
                    }

                    let mut selection = q_selection.single().unwrap();
                    let index = ATLASES.iter().position(|&s| s == &tilemap.selected_texture).unwrap();
                    set_select_index(&mut commands, selection, index, &q_children, &q_option);
                }
            })
        ]
    }
}

fn depth_selection() -> impl Scene {
    bsn! {
        @horizontal() Children [
            @label("Z Index: ")
            --
            TilemapDepthSelection
            @FeathersNumberInput
            NumberInputValue::F32(0.0)
            Node {
                width: px(60.0)
            }
            on(|change: On<ValueChange<f32>>, mut state: ResMut<EditorState>| {
                state.tilemap_z = change.value;
            })
        ]
    }
}

fn atlas_selection() -> impl Scene {
    bsn! {
        @horizontal()
        Children [
            @label("TileSet: ")
            --
            TilesetSelection
            @FeathersSelect {
                @options: list_rows_from_strings(ATLASES, Some(0)),
            }
            on(|change: On<ValueChange<Entity>>, q_index: Query<&OptionIndex>, mut editor: ResMut<EditorState>| {
                let atlas = ATLASES[q_index.get(change.value).unwrap().0].to_string();
                editor.tilemap_selection = atlas.clone();
            })
        ]
    }
}

fn autotile_checkbox() -> impl Scene {
    bsn! {
        @vertical() Children [
            AutotileCheckbox
            @checkbox("Autotile")
            on(checkbox_self_update)
            on(|change: On<ValueChange<bool>>, mut commands: Commands, mut state: ResMut<EditorState>, mut q_tile_input: Query<&mut Node, With<TilemapTileInput>>| {
                state.tilemap_autotile = change.value;
                q_tile_input.single_mut().unwrap().display = if state.tilemap_autotile {
                    Display::None
                } else {
                    Display::Flex
                };
            })
            --
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                align_items: AlignItems::Start,
                justify_content: JustifyContent::SpaceBetween,
            }
            TilemapTileInput
            Children [
                @horizontal() Children [
                    @label("Tile ID X: ")
                    --
                    @FeathersNumberInput
                    NumberInputValue::I32(0)
                    HardLimit::i32(0..=i32::MAX)
                    Node {
                        width: px(60.0),
                    }
                    on(|change: On<ValueChange<i32>>, mut editor: ResMut<EditorState>| {
                        editor.tilemap_tile.x = change.value as u32;
                    })
                ]
                --
                @horizontal() Children [
                    @label("Tile ID Y: ")
                    --
                    @FeathersNumberInput
                    NumberInputValue::I32(0)
                    HardLimit::i32(0..=i32::MAX)
                    Node {
                        width: px(60.0),
                    }
                    on(|change: On<ValueChange<i32>>, mut editor: ResMut<EditorState>| {
                        editor.tilemap_tile.y = change.value as u32;
                    })
                ]
            ]
        ]
    }
}

fn physics_checkbox() -> impl Scene {
    bsn! {
        PhysicsCheckbox
        @checkbox("Physics")
        on(checkbox_self_update)
        on(|change: On<ValueChange<bool>>, mut state: ResMut<EditorState>| {
            state.tilemap_physics = change.value;
        })
    }
}

fn checkbox(cap: &str) -> impl Scene {
    bsn! {
        @FeathersCheckbox {
            @caption: bsn! { @caption(cap) }
        }
        Checked
    }
}

fn horizontal() -> impl Scene {
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            column_gap: px(6),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::SpaceBetween,
        }
    }
}

fn vertical() -> impl Scene {
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            align_items: AlignItems::Start,
            justify_content: JustifyContent::SpaceBetween,
        }
    }
}

#[derive(Resource, Deref, DerefMut)]
struct DelayTimer(pub Timer);

fn init_layer_selection(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<EditorState>,
    mut timer: ResMut<DelayTimer>,
    q_layer_input: Query<Entity, With<EditorLayerInput>>,
) {
    timer.tick(time.delta());

    if timer.just_finished() {
        let entity = q_layer_input.single().unwrap();
        commands.entity(entity).insert(NumberInputValue::I32(0));
        commands.trigger(ValueChange {
            source: entity,
            value: 0i32,
            is_final: true,
        });
    }
}

fn set_select_index(
    commands: &mut Commands,
    select_entity: Entity,
    target_index: usize,
    q_children: &Query<&Children>,
    q_option: &Query<&OptionIndex>,
) {
    for descendant in q_children.iter_descendants(select_entity) {
        if let Ok(opt) = q_option.get(descendant) {
            if opt.0 == target_index {
                commands.entity(descendant).insert(Selected);
            } else {
                commands.entity(descendant).remove::<Selected>();
            }
        }
    }
}

pub struct EditorPlugin {
    layers: &'static str,
}

impl EditorPlugin {
    pub fn new(layers: &'static str) -> Self {
        Self { layers }
    }
}

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EditorState::from_layers(self.layers));
        app.insert_resource(DelayTimer(Timer::from_seconds(0.5, TimerMode::Once)));

        app.add_systems(Startup, editor.spawn());
        app.add_systems(FixedUpdate, init_layer_selection);
    }
}
