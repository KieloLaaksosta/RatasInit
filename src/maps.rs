use bevy::prelude::*;

use crate::assets::sprites::SpriteBank;
use crate::objects::planets::spawn_planet;
use crate::objects::player::spawn_player;

pub const MAP_RADIUS: f32 = 500.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Map {
    TestMap,
}

#[derive(Resource)]
pub struct ActiveMap {
    pub current: Map,
    pub entity: Option<Entity>,
}

#[derive(Message)]
pub struct SetMapMessage(pub Map);

pub fn set_map(
    mut messages: MessageReader<SetMapMessage>,
    mut commands: Commands,
    mut active_map: ResMut<ActiveMap>,
    bank: Res<SpriteBank>,
) {
    for message in messages.read() {
        active_map.current = message.0;

        if let Some(entity) = active_map.entity.take() {
            commands.entity(entity).despawn();
        }

        let map_entity = commands.spawn(Transform::default()).id();
        active_map.entity = Some(map_entity);

        match message.0 {
            Map::TestMap => {
                spawn_player(map_entity, &mut commands, &bank);
                spawn_planet(map_entity, &mut commands, &bank);
            }
        }
    }
}
