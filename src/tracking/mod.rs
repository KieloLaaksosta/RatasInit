pub mod orbit_render;
mod prediction;

use crate::states::{GameState, GameplayUpdateSet};
use bevy::prelude::*;

use self::{
    orbit_render::{
        OrbitPathRenderConfig, hide_orbit_paths, render_orbit_paths, setup_orbit_path_mesh,
        show_orbit_paths,
    },
    prediction::{PREDICTION_SAVED_STEPS, predict_orbits, sync_tracking_data},
};

pub struct TrackingPlugin;

impl Plugin for TrackingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackingData>()
            .init_resource::<OrbitPathRenderConfig>()
            .add_systems(OnExit(GameState::InGame), hide_orbit_paths)
            .add_systems(OnEnter(GameState::InGame), show_orbit_paths)
            .add_systems(Startup, setup_orbit_path_mesh)
            .add_systems(
                Update,
                (sync_tracking_data, predict_orbits, render_orbit_paths)
                    .chain()
                    .in_set(GameplayUpdateSet),
            );
    }
}

#[derive(Resource, Default)]
pub struct TrackingData {
    pub tracked_non_gravity: TrackedNonGravitySoa,
    pub tracked_gravity_sources: TrackedGravitySourceSoa,
    pub dynamic_gravity_sources: DynamicGravitySourceSoa,
    pub static_gravity_sources: StaticGravitySourceSoa,
    pub predicted_paths: Vec<(Entity, [Vec2; PREDICTION_SAVED_STEPS])>,
}

macro_rules! impl_soa_common {
    ($ty:ty, [$($field:ident),+ $(,)?]) => {
        impl $ty {
            #[inline]
            pub fn clear(&mut self) {
                $(self.$field.clear();)+
            }
        }
    };
}

#[derive(Default)]
pub struct TrackedNonGravitySoa {
    pub entities: Vec<Entity>,
    pub positions: Vec<Vec2>,
    pub velocities: Vec<Vec2>,
    pub grav_accelerations: Vec<Vec2>,
    pub stuck: Vec<bool>,
}

impl_soa_common!(
    TrackedNonGravitySoa,
    [entities, positions, velocities, grav_accelerations, stuck]
);

#[derive(Default)]
pub struct TrackedGravitySourceSoa {
    pub entities: Vec<Entity>,
    pub positions: Vec<Vec2>,
    pub velocities: Vec<Vec2>,
    pub grav_accelerations: Vec<Vec2>,
    pub mus: Vec<f32>,
    pub stuck: Vec<bool>,
}

impl_soa_common!(
    TrackedGravitySourceSoa,
    [
        entities,
        positions,
        velocities,
        grav_accelerations,
        mus,
        stuck
    ]
);

#[derive(Default)]
pub struct DynamicGravitySourceSoa {
    pub entities: Vec<Entity>,
    pub positions: Vec<Vec2>,
    pub velocities: Vec<Vec2>,
    pub mus: Vec<f32>,
    pub grav_accelerations: Vec<Vec2>,
}

impl_soa_common!(
    DynamicGravitySourceSoa,
    [entities, positions, velocities, mus, grav_accelerations]
);

#[derive(Default)]
pub struct StaticGravitySourceSoa {
    pub entities: Vec<Entity>,
    pub positions: Vec<Vec2>,
    pub mus: Vec<f32>,
}

impl_soa_common!(StaticGravitySourceSoa, [entities, positions, mus]);

impl TrackingData {
    #[inline]
    pub fn clear(&mut self) {
        self.tracked_non_gravity.clear();
        self.tracked_gravity_sources.clear();
        self.dynamic_gravity_sources.clear();
        self.static_gravity_sources.clear();
        self.predicted_paths.clear();
    }
}
