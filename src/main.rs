#![allow(unused)]

use aseprite::AsepriteUltraPlugin;
use bevy::feathers::FeathersPlugins;
use bevy::feathers::dark_theme::create_dark_theme;
use bevy::feathers::theme::UiTheme;
#[allow(unused_imports)]
#[cfg(debug_assertions)]
use bevy_dylib;

use avian::prelude::*;
use bevy::input::common_conditions::*;
use bevy::prelude::*;

use editor::editor;
use engine::{EnginePlugin, GRAVITY, tilemap};

use engine::tilemap::create_tilemap_system;
use input::{PlayerInput, movement};
use player::{player_animate, player_hands, player_move, player_spawn};
use tiles::TilemapPlugin;

pub mod editor;
pub mod engine;
pub mod input;
pub mod legs;
pub mod player;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            TilemapPlugin,
            PhysicsPlugins::default(),
            EnginePlugin,
            AsepriteUltraPlugin,
            FeathersPlugins,
            // PhysicsDebugPlugin,
        ))
        // .insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.12)))
        .insert_resource(UiTheme(create_dark_theme()))
        .insert_resource(Gravity(Vec2::NEG_Y * GRAVITY))
        .init_resource::<PlayerInput>()
        .add_systems(
            Startup,
            (
                setup,
                create_tilemap_system(50, 50, "tileset/bricks.ron", true),
                // editor.spawn(),
            ),
        )
        .add_systems(
            Update,
            (
                // player.ron is in assets/player.ron, to avoid hardcoding values in the code.
                player_spawn("player.ron").run_if(input_just_pressed(MouseButton::Middle)),
                tilemap::edit,
                movement,
            ),
        )
        .add_systems(
            FixedUpdate,
            (
                legs::stand,
                legs::locomote,
                legs::render,
                legs::animate,
                player_move,
                player_animate,
                // player_hands,
            ),
        )
        .run();
}
