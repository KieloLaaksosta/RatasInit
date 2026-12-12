use crate::{
    assets::sprites::{SpriteAtlas, SpriteId},
    physics::components::*,
};
use bevy::prelude::*;

pub fn spawn_planet(map : Entity, commands: &mut Commands, atlas: &Res<SpriteAtlas>) -> Entity {
    commands.spawn((
        ChildOf(map),
        atlas.get(SpriteId::AlienEarth),
        CircCollider { radius: 64.0 },
        Position {
            value: Vec2 { x: 0.0, y: 0.0 },
        },
        GravitySource { mu: 5.0 },
        Transform::from_scale(Vec3::splat(4.0)),
    )).id()
}
