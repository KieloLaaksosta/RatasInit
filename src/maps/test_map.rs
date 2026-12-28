use bevy::prelude::*;

use crate::{
    assets::sprites::SpriteBank,
    objects::{planets::spawn_planet, player::spawn_player},
};

pub(super) fn build(world: &mut World, map_entity: Entity) {
    world.entity_mut(map_entity);
    world.resource_scope(|world, bank: Mut<SpriteBank>| {
        let mut commands = world.commands();
        spawn_player(map_entity, &mut commands, &bank);
        spawn_planet(map_entity, &mut commands, &bank);
    });
}
