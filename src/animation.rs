use std::f32::consts::PI;

use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct PointTowards {
    pub what: Entity,
    pub also: Option<Entity>,
    pub backwards: bool,
    pub offset: f32,
    pub mix: Option<(Vec2, f32)>,
}

pub fn point_sprites(
    q_connected: Query<(&mut Transform, &PointTowards)>,
    q_other: Query<&Transform, Without<PointTowards>>,
) {
    for (mut transform, towards) in q_connected {
        let other_transform = q_other.get(towards.what).unwrap();
        let mut offset =
            (other_transform.translation.xy() - transform.translation.xy()).normalize();
        if let Some(also) = towards.also {
            let also_transform = q_other.get(also).unwrap();
            offset = offset.lerp(
                -(also_transform.translation.xy() - transform.translation.xy()).normalize(),
                0.5,
            );
        }
        if let Some((towards, percent)) = towards.mix {
            offset = offset.lerp(towards, percent);
        }
        transform.rotation = Quat::from_rotation_z(
            offset.y.atan2(offset.x) + PI / 2.0 * if towards.backwards { -1.0 } else { 1.0 },
        );
        let offset = -offset * towards.offset;
        transform.translation += offset.extend(0.0);
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct ConnectedSprite(pub Entity);

pub fn update_sprites(
    q_connected: Query<(&mut Transform, &ConnectedSprite)>,
    q_other: Query<&Transform, Without<ConnectedSprite>>,
) {
    for (mut transform, ConnectedSprite(connected)) in q_connected {
        let other_transform = q_other.get(*connected).unwrap();
        transform.translation = other_transform.translation
    }
}

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, (update_sprites, point_sprites).chain());
    }
}
