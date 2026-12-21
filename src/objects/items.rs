use crate::{
    gameplay::despawning::{Despawning, DestroyOnCollision},
    physics::components::{
        CircCollider, Force, GravitationalAcceleration, Mass, NewtonianPhysicsBundle, Position,
        Velocity,
    },
};
use bevy::prelude::*;

pub fn spawn_shrapnell(
    map: Entity,
    commands: &mut Commands,
    position: Vec2,
    velocity: Vec2,
    mass: f32,
) -> Entity {
    commands
        .spawn((
            ChildOf(map),
            DestroyOnCollision,
            Despawning,
            Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::ONE),
                ..default()
            },
            CircCollider { radius: 1.0 },
            NewtonianPhysicsBundle {
                position: Position { value: position },
                velocity: Velocity { value: velocity },
                force: Force::default(),
                grav_force: GravitationalAcceleration::default(),
                mass: Mass::new(mass),
            },
            Transform::default(),
        ))
        .id()
}
