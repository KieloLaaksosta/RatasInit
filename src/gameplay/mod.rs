pub mod despawning;

use bevy::prelude::*;

use crate::objects::player::player_movement_system;
use crate::objects::weapons::update_spewer;

use self::despawning::{despawn_despawning, destroy_colliding};

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, player_movement_system)
            .add_systems(Update, update_spewer)
            .add_systems(
                FixedUpdate,
                (destroy_colliding, despawn_despawning)
                    .chain()
                    .after(crate::physics::collisions::do_collisions),
            );
    }
}
