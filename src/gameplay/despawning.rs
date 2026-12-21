use bevy::prelude::*;

use crate::{
    maps::MAP_RADIUS,
    objects::player::PlayerController,
    physics::{collisions::CollisionPair, components::Position},
};

const MAP_RADIUS_SQUARED: f32 = MAP_RADIUS * MAP_RADIUS;
pub const PLAYER_DESPAWN_DISTANCE: f32 = 500.0;
const PLAYER_DESPAWN_DISTANCE_SQUARED: f32 = PLAYER_DESPAWN_DISTANCE * PLAYER_DESPAWN_DISTANCE;

#[derive(Component)]
pub struct Despawning;

#[derive(Component)]
pub struct DestroyOnCollision;

pub fn destroy_colliding(
    mut collisions: MessageReader<CollisionPair>,
    marked_for_destruction: Query<(), With<DestroyOnCollision>>,
    mut commands: Commands,
) {
    for collision in collisions.read() {
        for entity in [collision.a, collision.b] {
            if marked_for_destruction.get(entity).is_ok() {
                commands.entity(entity).despawn();
            }
        }
    }
}

pub fn despawn_despawning(
    mut commands: Commands,
    despawning: Query<(Entity, &Position), With<Despawning>>,
    player: Query<&Position, With<PlayerController>>,
) {
    let Ok(player_position) = player.single() else {
        return;
    };

    for (entity, position) in &despawning {
        let outside_map = position.value.length_squared() > MAP_RADIUS_SQUARED;
        let far_from_player = position.value.distance_squared(player_position.value)
            > PLAYER_DESPAWN_DISTANCE_SQUARED;

        if outside_map && far_from_player {
            commands.entity(entity).despawn();
        }
    }
}
