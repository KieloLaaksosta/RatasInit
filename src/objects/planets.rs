use crate::{
    assets::sprites::{EsineetSprite, SheetSprites, SpriteBank},
    physics::components::*,
};
use bevy::prelude::*;

pub fn spawn_planet(map: Entity, commands: &mut Commands, bank: &SpriteBank) -> Entity {
    commands
        .spawn((
            ChildOf(map),
            EsineetSprite::AlienEarth.sprite(bank),
            CircCollider { radius: 64.0 },
            Position {
                value: Vec2 { x: 0.0, y: 0.0 },
            },
            GravitySource { mu: 5.0 },
            Transform::from_scale(Vec3::splat(4.0)),
        ))
        .id()
}
