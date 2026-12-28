use bevy::prelude::*;

use crate::{
    assets::sprites::SpriteBank,
    objects::{planets::spawn_planet, player::spawn_player},
};

pub(super) fn build(world: &mut World, map_entity: Entity) {
    world.entity_mut(map_entity);
    world.resource_scope(|world, bank: Mut<SpriteBank>| {
        let mut commands = world.commands();
        spawn_player(Vec2::new(0.0, -150.0), map_entity, &mut commands, &bank);
        spawn_planet(map_entity, &mut commands, &bank);
    });
}
