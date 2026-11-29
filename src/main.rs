#![allow(unused)]

#[allow(unused_imports)]
#[cfg(debug_assertions)]
use bevy_dylib;

use avian::prelude::*;
use bevy::input::common_conditions::*;
use bevy::prelude::*;

use stealthgame::engine::{GRAVITY, tilemap};
use stealthgame::{init, legs};

use stealthgame::engine::tilemap::create_tilemap_system;
use stealthgame::input::{PlayerInput, movement};
use stealthgame::player::{
    player_angle_legs, player_animate, player_hands, player_spawn, player_stand,
};

fn main() {
    let mut app = App::new();
    app.add_plugins(PhysicsDebugPlugin);

    init(&mut app);

    // app.insert_resource(ClearColor(Color::srgb(0.05, 0.05, 0.12)));
    app.insert_resource(Gravity(Vec2::NEG_Y * GRAVITY));
    app.init_resource::<PlayerInput>();
    app.add_systems(
        Startup,
        create_tilemap_system(50, 50, 20, 20, "tileset/example.ron", true),
    );
    app.add_systems(
        Update,
        (
            // player.ron is in assets/player.ron, to avoid hardcoding values in the code.
            player_spawn("player.ron").run_if(input_just_pressed(MouseButton::Middle)),
            tilemap::edit,
            movement,
        ),
    );
    app.add_systems(
        FixedUpdate,
        (
            legs::stand,
            legs::locomote,
            legs::render,
            legs::animate,
            player_animate,
            player_hands,
        ),
    );

    app.run();
}
