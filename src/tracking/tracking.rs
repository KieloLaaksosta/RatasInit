use bevy::prelude::*;

use super::orbit_render::{render_orbit_paths, setup_orbit_path_mesh, OrbitPathRenderConfig};
use super::prediction::{
    predict_orbits, sync_tracking_data, PredictionHistory, PREDICTION_SAVED_STEPS,
};

pub struct TrackingPlugin;

impl Plugin for TrackingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackingData>()
            .init_resource::<PredictionHistory>()
            .init_resource::<OrbitPathRenderConfig>()
            .add_systems(Startup, setup_orbit_path_mesh)
            .add_systems(
                Update,
                (sync_tracking_data, predict_orbits, render_orbit_paths).chain(),
            );
    }
}

#[derive(Resource, Default, Debug)]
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

#[derive(Default, Debug)]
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

#[derive(Default, Debug)]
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

#[derive(Default, Debug)]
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

#[derive(Default, Debug)]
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
