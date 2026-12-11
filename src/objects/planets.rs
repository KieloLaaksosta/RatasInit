use bevy::prelude::*;
use crate::{assets::sprites::{SpriteAtlas, SpriteId}, physics::components::{GravitySource, Position}};

pub fn spawn_planet(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    commands.spawn((
        atlas.get(SpriteId::AlienEarth),
        Position { value: Vec2 { x: 0.0, y: 0.0 }},
        GravitySource { mu: 5.0 },
        Transform::from_scale(Vec3::splat(4.0)),
    ));
}