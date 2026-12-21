use bevy::ecs::system::Command;
use bevy::prelude::*;

mod boundary;
mod test_map;

pub use boundary::{MapBoundaryOverlay, add_boundary_overlay_plugin};

pub const MAP_RADIUS: f32 = 250.0;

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

pub fn set_map(mut messages: MessageReader<SetMapMessage>, mut commands: Commands) {
    for message in messages.read() {
        commands.queue(LoadMapCommand(message.0));
    }
}

struct LoadMapCommand(Map);

impl Command for LoadMapCommand {
    type Out = ();

    fn apply(self, world: &mut World) {
        let old_map = {
            let mut active_map = world.resource_mut::<ActiveMap>();
            active_map.current = self.0;
            active_map.entity.take()
        };

        if let Some(entity) = old_map {
            world.despawn(entity);
        }

        let map_entity = world
            .spawn((Transform::default(), Visibility::Visible))
            .id();
        world.resource_mut::<ActiveMap>().entity = Some(map_entity);

        match self.0 {
            Map::TestMap => test_map::build(world, map_entity),
        }
    }
}
