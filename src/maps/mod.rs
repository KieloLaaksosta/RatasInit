use crate::states::GameState;
use bevy::ecs::system::Command;
use bevy::prelude::*;

mod boundary;
mod image_map;
mod test_map;

pub use boundary::add_boundary_overlay;

#[derive(Component)]
pub struct UsesMapBoundary;

pub const MAP_RADIUS: f32 = 250.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, SubStates)]
#[source(GameState = GameState::InGame)]
pub enum MapState {
    #[default]
    TestMap,
}

#[derive(Resource)]
pub struct ActiveMap {
    pub current: MapState,
    pub entity: Option<Entity>,
}

pub fn load_map(map_state: Res<State<MapState>>, mut commands: Commands) {
    commands.queue(LoadMapCommand(*map_state.get()));
}

pub fn unload_map(mut commands: Commands) {
    commands.queue(UnloadMapCommand);
}

struct UnloadMapCommand;

impl Command for UnloadMapCommand {
    type Out = ();

    fn apply(self, world: &mut World) {
        despawn_active_map(world);
    }
}
struct LoadMapCommand(MapState);

impl Command for LoadMapCommand {
    type Out = ();

    fn apply(self, world: &mut World) {
        despawn_active_map(world);

        let map_entity = world
            .spawn((Transform::default(), Visibility::Visible))
            .id();

        let mut active_map = world.resource_mut::<ActiveMap>();
        active_map.current = self.0;
        active_map.entity = Some(map_entity);

        match self.0 {
            MapState::TestMap => {
                image_map::build(world, map_entity, "test_map.json")
                    .unwrap_or_else(|error| panic!("failed to load map: {error}"));
                test_map::build(world, map_entity);
            }
        }
    }
}

fn despawn_active_map(world: &mut World) {
    let old_entity = world.resource_mut::<ActiveMap>().entity.take();
    if let Some(entity) = old_entity {
        if let Ok(entity_mut) = world.get_entity_mut(entity) {
            entity_mut.despawn();
        }
    }
}
