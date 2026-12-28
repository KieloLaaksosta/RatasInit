pub mod despawning;
pub mod hp;

use bevy::prelude::*;

use crate::objects::player::player_movement_system;
use crate::objects::{
    g0::{destroy_g0_on_collision, update_g0_projectiles},
    g0_launcher::{update_g0_launcher, update_g0_preview_spin},
    spewer::update_spewer,
};
use crate::physics::collisions::do_collisions;
use crate::states::{GameState, GameplayFixedSet, GameplayUpdateSet};

use self::despawning::{despawn_despawning, destroy_colliding};
use self::hp::{update_cd_displays, update_condition_points};

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                player_movement_system,
                update_spewer,
                update_g0_launcher,
                update_g0_preview_spin,
                update_condition_points,
            )
                .in_set(GameplayUpdateSet),
        )
        .add_systems(
            PostUpdate,
            update_cd_displays.run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            FixedUpdate,
            (destroy_colliding, despawn_despawning)
                .chain()
                .after(do_collisions)
                .in_set(GameplayFixedSet),
        )
        .add_systems(
            FixedUpdate,
            (destroy_g0_on_collision, update_g0_projectiles)
                .chain()
                .after(do_collisions)
                .in_set(GameplayFixedSet),
        );
    }
}
