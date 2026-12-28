use crate::states::GameplayFixedSet;
use bevy::prelude::*;

pub mod collisions;
pub mod components;
pub mod systems;

use self::collisions::{CollisionPair, SpatialGrid, do_collisions};
use self::systems::{
    apply_gravity, drive_position_to_transform, drive_rotation_to_transform, update_newtonian,
    update_rotation,
};

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpatialGrid>()
            .add_message::<CollisionPair>()
            .add_systems(
                FixedUpdate,
                (
                    apply_gravity,
                    update_newtonian,
                    do_collisions,
                    drive_position_to_transform,
                    update_rotation,
                    drive_rotation_to_transform,
                )
                    .chain()
                    .in_set(GameplayFixedSet),
            );
    }
}
