use std::f32::consts::{FRAC_PI_2, PI};

use aseprite::prelude::*;
use avian::{parry::either::IntoEither, prelude::*};
use bevy::{
    ecs::{schedule::ScheduleConfigs, system::ScheduleSystem},
    prelude::*,
};

use serde::{Deserialize, Serialize};

use crate::{
    animation::{ConnectedSprite, PointTowards},
    engine::{
        CursorPos, GameLayer, load_ron,
        targets::{WalkingState, WalkingTarget},
    },
    input::PlayerInput,
    legs::{
        BodyHead, ConnectedBodies, DesiredVelocity, Elbow, Facing, Leg, Legged, PreviousVelocity,
    },
};

#[derive(Component, Default, Clone, Serialize, Deserialize)]
pub struct Player {
    spritesheet: String,

    width: f32,
    height: f32,
    mass: f32,

    leg_length: f32,
    leg_force: f32,
    leg_damping: f32,
    walk_force: f32,
    max_leg_rotation: f32,

    angular_force: f32,
    angular_damping: f32,

    hand_radius: f32,
    hand_mass: f32,
    hand_force: f32,
    hand_damping: f32,
    arm_max_distance: f32,
    arm_offset: Vec2,

    foot_radius: f32,
    foot_mass: f32,
    leg_offset: Vec2,

    step_max_distance: f32,
    step_max_time: f32,
    step_factor: f32,
    step_tolerance: f32,
    step_height: f32,
}

#[derive(Component, Default, Clone, Copy, Serialize, Deserialize)]
pub struct Hand;

#[derive(Component, Clone, Copy, Serialize, Deserialize)]
pub struct Legs;

#[derive(Component, Default, Clone, Copy, Serialize, Deserialize)]
pub struct Foot;

pub fn player_spawn(player: &'static str) -> ScheduleConfigs<ScheduleSystem> {
    (move |mut commands: Commands, cursor: Res<CursorPos>, server: Res<AssetServer>| {
        // ron is json but rust, this loads the file into a rust struct
        let player: Player = load_ron(player).unwrap();

        let cursor = *cursor.clone();

        let arms = commands.spawn_empty().id();

        let legs = commands
            .spawn((
                player.clone(),
                LockedAxes::ROTATION_LOCKED,
                RigidBody::Dynamic,
                Collider::circle(10.0),
                Mass(0.5),
                Dominance(1),
                Restitution::new(0.1),
                CollisionLayers::new(GameLayer::Player, [GameLayer::Default, GameLayer::Player]),
                Transform::from_xyz(cursor.x, cursor.y, -1.0),
                PreviousVelocity(Vec2::ZERO),
                DesiredVelocity(Vec2::ZERO),
                ConnectedBodies(vec![arms]),
                Legged {
                    facing: Facing::Left,
                    legs: vec![
                        Leg::new(
                            vec![Vec2::new(0.2, -1.0)],
                            Vec2::new(7.5, 0.0),
                            Vec2::new(0.3, -1.0),
                            28.0,
                            160.0,
                            16.0,
                            27.0,
                            Elbow::Down,
                        ),
                        Leg::new(
                            vec![Vec2::new(-0.2, -1.0)],
                            Vec2::new(-7.5, 0.0),
                            Vec2::new(-0.3, -1.0),
                            28.0,
                            160.0,
                            16.0,
                            27.0,
                            Elbow::Down,
                        ),
                    ],
                },
            ))
            .id();

        commands.entity(arms).insert((
            player.clone(),
            BodyHead,
            Legged {
                facing: Facing::Left,
                legs: vec![],
            },
            LockedAxes::ROTATION_LOCKED,
            RigidBody::Dynamic,
            Collider::circle(10.0),
            Mass(0.5),
            Dominance(1),
            Restitution::new(0.1),
            CollisionLayers::new(GameLayer::Player, [GameLayer::Default, GameLayer::Player]),
            Transform::from_xyz(cursor.x, cursor.y + 20.0, -1.0),
            ConnectedBodies(vec![legs]),
        ));

        commands.spawn((
            ConnectedSprite(arms),
            PointTowards {
                what: legs,
                also: None,
                backwards: false,
                offset: -12.0,
                mix: Some((Vec2::NEG_Y, 0.2)),
            },
            AseAnimation {
                aseprite: server.load(&player.spritesheet),
                animation: Animation::default(),
            },
            Sprite::default(),
            Transform::from_xyz(-0.0, -80.0, 0.0).with_scale(Vec3::splat(3.0)),
        ));

        commands.spawn(DistanceJoint::new(legs, arms).with_limits(38.0, 40.0));
    })
    .into_configs()
}

pub fn player_move(input: Res<PlayerInput>, q_player: Query<&mut DesiredVelocity, With<Player>>) {
    for mut desired in q_player {
        **desired = **input * 100.0;
    }
}

fn hand_bundle(player: &Player, x_offset: f32) -> impl Bundle {
    (
        Hand,
        RigidBody::Dynamic,
        Collider::circle(player.hand_radius),
        Mass(player.hand_mass),
        Dominance(1),
        CollisionLayers::new(
            GameLayer::PlayerArms,
            [GameLayer::Default, GameLayer::PlayerArms],
        ),
        Transform::from_xyz(x_offset, 0.0, 0.0),
    )
}

/// Just flips the player back and forth based on movement direction right now.
pub fn player_animate(
    q_player: Query<(&Legged, &GlobalTransform, &Children), With<Player>>,
    mut q_animation: Query<(&mut AseAnimation, &mut Transform)>,
) {
    for (legged, parent_transform, children) in q_player {
        for &child in children {
            if let Ok((mut animation, mut transform)) = q_animation.get_mut(child) {
                match legged.facing {
                    Facing::Left => transform.scale.x = -3.0,
                    Facing::Right => transform.scale.x = 3.0,
                }
            }
        }
    }
}

pub fn player_hands(
    mouse: Res<CursorPos>,
    q_player: Query<(&Player, &GlobalTransform, Forces, &Children)>,
    mut q_hands: Query<Forces, (With<Hand>, Without<Player>)>,
) {
    for (player, transform, mut player_forces, children) in q_player {
        for &child in children {
            if let Ok(mut hand_forces) = q_hands.get_mut(child) {
                let force = (**mouse - transform.translation().xy()) * player.hand_force;
                hand_forces.apply_force(force);
                hand_forces.apply_force(-hand_forces.linear_velocity() * player.hand_damping);
                player_forces.apply_force_at_point(
                    -force,
                    transform
                        .transform_point(Vec3::new(0.0, player.arm_offset.y, 0.0))
                        .xy(),
                );
            }
        }
    }
}
