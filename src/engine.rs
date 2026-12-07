use std::{path::PathBuf, time::Duration};

use avian::prelude::*;
use bevy::{prelude::*, time::common_conditions::on_timer};
use serde::{Serialize, de::DeserializeOwned};

use crate::engine::{
    editor::{EditorPlugin, EditorState},
    file_dialog::FileDialogPlugin,
    tilemap::{TilemapDB, TilemapPlugin},
};

pub mod bitmap;
pub mod editor;
pub mod fabrik;
pub mod file_dialog;
pub mod skew;
pub mod targets;
pub mod tilemap;

pub const GRAVITY: f32 = 700.0;
pub const SCALE: f32 = 3.0;

#[derive(PhysicsLayer, Default)]
pub enum GameLayer {
    #[default]
    Default,
    Player,
    PlayerArms,
    PlayerLegs,
}

pub fn load_binary<T: DeserializeOwned>(file: &str) -> Option<T> {
    let bytes =
        std::fs::read(format!("assets/{file}")).expect(&format!("Could not find file {file}"));
    postcard::from_bytes(&bytes).ok()
}

pub fn load_ron<T: DeserializeOwned>(file: &str) -> Option<T> {
    let string = std::fs::read_to_string(format!("assets/{file}"))
        .expect(&format!("Could not find file {file}"));
    match ron::from_str(&string) {
        Ok(data) => Some(data),
        Err(e) => {
            eprintln!("Error loading {file}: {e}");
            None
        }
    }
}

pub fn load_ron_absolute<T: DeserializeOwned>(file: PathBuf) -> Option<T> {
    let string = std::fs::read_to_string(&file).expect(&format!("Could not find file {file:?}"));
    match ron::from_str(&string) {
        Ok(data) => Some(data),
        Err(e) => {
            eprintln!("Error loading {file:?}: {e}");
            None
        }
    }
}

pub fn store_binary<T: Serialize>(file: &str, value: T) {
    let bytes = postcard::to_stdvec(&value).expect("Could not serialize struct?");
    std::fs::write(format!("assets/{file}"), bytes).unwrap();
}

pub fn store_ron<T: Serialize>(file: &str, value: T) {
    let string = ron::to_string(&value).expect("Could not serialize struct?");
    std::fs::write(format!("assets/{file}"), string).unwrap();
}

pub struct EnginePlugin {
    pub layers: &'static str,
}

impl Plugin for EnginePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            FileDialogPlugin,
            TilemapPlugin::new(self.layers),
            EditorPlugin::new(self.layers),
        ));

        app.init_gizmo_group::<DefaultGizmoConfigGroup>();
        app.init_resource::<CursorPos>();

        app.add_systems(PreUpdate, cursor_system);
        app.add_systems(
            FixedUpdate,
            (targets::WalkingTarget::process_system, skew::update_quads),
        );
    }
}

#[derive(Resource, Deref, DerefMut, Default, Debug, Clone, Copy)]
pub struct CursorPos(pub Vec2);

fn cursor_system(
    mut pos: ResMut<CursorPos>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Some(cursor) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok())
    else {
        return;
    };
    *pos = CursorPos(cursor);
}
