use crate::physics::components::*;
use crate::physics::systems::get_gravity;
use bevy::prelude::*;

pub const PREDICTION_STEPS: usize = 256;
const PREDICTION_DT: f32 = 0.05;
const POINT_COUNT: usize = PREDICTION_STEPS;
const CAPTURE_RADIUS: f32 = 64.0;
const CAPTURE_RADIUS_SQ: f32 = CAPTURE_RADIUS * CAPTURE_RADIUS;

#[derive(Resource, Default, Debug)]
pub struct TrackingData {
    pub tracked_non_gravity: TrackedNonGravitySoa,
    pub tracked_gravity_sources: TrackedGravitySourceSoa,
    pub dynamic_gravity_sources: DynamicGravitySourceSoa,
    pub static_gravity_sources: StaticGravitySourceSoa,
    pub predicted_paths: Vec<(Entity, [Vec2; POINT_COUNT])>,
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

pub struct TrackingPlugin;

impl Plugin for TrackingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackingData>()
            .add_systems(Update, (sync_tracking_data, predict_orbits).chain());
    }
}

fn sync_tracking_data(
    mut data: ResMut<TrackingData>,
    tracked_non_gravity_q: Query<
        (Entity, &Position, &Velocity),
        (With<Tracked>, Without<GravitySource>),
    >,
    tracked_gravity_q: Query<(Entity, &Position, &Velocity, &GravitySource), With<Tracked>>,
    dynamic_gravity_q: Query<(Entity, &Position, &Velocity, &GravitySource), Without<Tracked>>,
    static_gravity_q: Query<
        (Entity, &Position, &GravitySource),
        (Without<Velocity>, Without<Tracked>),
    >,
) {
    let data = &mut *data;
    data.clear();

    let total_tracked = tracked_non_gravity_q.iter().len() + tracked_gravity_q.iter().len();
    data.predicted_paths.reserve(total_tracked);

    for (entity, pos, vel) in &tracked_non_gravity_q {
        data.tracked_non_gravity.entities.push(entity);
        data.tracked_non_gravity.positions.push(pos.value);
        data.tracked_non_gravity.velocities.push(vel.value);
        data.tracked_non_gravity.grav_accelerations.push(Vec2::ZERO);
        data.tracked_non_gravity.stuck.push(false);
        data.predicted_paths
            .push((entity, [Vec2::ZERO; POINT_COUNT]));
    }

    for (entity, pos, vel, source) in &tracked_gravity_q {
        data.tracked_gravity_sources.entities.push(entity);
        data.tracked_gravity_sources.positions.push(pos.value);
        data.tracked_gravity_sources.velocities.push(vel.value);
        data.tracked_gravity_sources
            .grav_accelerations
            .push(Vec2::ZERO);
        data.tracked_gravity_sources.mus.push(source.mu);
        data.tracked_gravity_sources.stuck.push(false);
        data.predicted_paths
            .push((entity, [Vec2::ZERO; POINT_COUNT]));
    }

    for (entity, pos, vel, source) in &dynamic_gravity_q {
        data.dynamic_gravity_sources.entities.push(entity);
        data.dynamic_gravity_sources.positions.push(pos.value);
        data.dynamic_gravity_sources.velocities.push(vel.value);
        data.dynamic_gravity_sources.mus.push(source.mu);
        data.dynamic_gravity_sources
            .grav_accelerations
            .push(Vec2::ZERO);
    }

    for (entity, pos, source) in &static_gravity_q {
        data.static_gravity_sources.entities.push(entity);
        data.static_gravity_sources.positions.push(pos.value);
        data.static_gravity_sources.mus.push(source.mu);
    }
}

#[inline]
fn update_newtonian_slice(
    positions: &mut [Vec2],
    velocities: &mut [Vec2],
    grav_accelerations: &[Vec2],
    dt: f32,
) {
    for i in 0..positions.len() {
        velocities[i] += grav_accelerations[i] * dt;
        positions[i] += velocities[i] * dt;
    }
}

#[inline]
fn update_newtonian(data: &mut TrackingData, dt: f32) {
    update_newtonian_slice(
        &mut data.tracked_non_gravity.positions,
        &mut data.tracked_non_gravity.velocities,
        &data.tracked_non_gravity.grav_accelerations,
        dt,
    );
    update_newtonian_slice(
        &mut data.tracked_gravity_sources.positions,
        &mut data.tracked_gravity_sources.velocities,
        &data.tracked_gravity_sources.grav_accelerations,
        dt,
    );
    update_newtonian_slice(
        &mut data.dynamic_gravity_sources.positions,
        &mut data.dynamic_gravity_sources.velocities,
        &data.dynamic_gravity_sources.grav_accelerations,
        dt,
    );
}

fn is_captured(pos: Vec2, tg_pos: &[Vec2], dg_pos: &[Vec2], sg_pos: &[Vec2]) -> bool {
    for &src_pos in tg_pos {
        if pos.distance_squared(src_pos) <= CAPTURE_RADIUS_SQ && src_pos != pos {
            return true;
        }
    }

    for &src_pos in dg_pos {
        if pos.distance_squared(src_pos) <= CAPTURE_RADIUS_SQ {
            return true;
        }
    }

    for &src_pos in sg_pos {
        if pos.distance_squared(src_pos) <= CAPTURE_RADIUS_SQ {
            return true;
        }
    }

    false
}

fn apply_capture(data: &mut TrackingData) {
    let tg_pos = &data.tracked_gravity_sources.positions;
    let dg_pos = &data.dynamic_gravity_sources.positions;
    let sg_pos = &data.static_gravity_sources.positions;

    for i in 0..data.tracked_non_gravity.entities.len() {
        if data.tracked_non_gravity.stuck[i] {
            continue;
        }
        let pos = data.tracked_non_gravity.positions[i];
        let is_stuck = is_captured(pos, tg_pos, dg_pos, sg_pos);
        data.tracked_non_gravity.stuck[i] = is_stuck;
    }

    for i in 0..data.tracked_gravity_sources.entities.len() {
        if data.tracked_gravity_sources.stuck[i] {
            continue;
        }
        let pos = data.tracked_gravity_sources.positions[i];
        let is_stuck = is_captured(pos, tg_pos, dg_pos, sg_pos);
        data.tracked_gravity_sources.stuck[i] = is_stuck;
    }
}

#[inline]
fn next_path_point(
    path: &[Vec2; POINT_COUNT],
    step_idx: usize,
    sim_pos: Vec2,
    is_stuck: bool,
) -> Vec2 {
    if is_stuck && step_idx > 0 {
        path[step_idx - 1]
    } else {
        sim_pos
    }
}

fn record_step_positions(data: &mut TrackingData, step_idx: usize) {
    let non_grav_count = data.tracked_non_gravity.positions.len();

    for i in 0..non_grav_count {
        let sim_pos = data.tracked_non_gravity.positions[i];
        let is_stuck = data.tracked_non_gravity.stuck[i];
        let path = &mut data.predicted_paths[i].1;
        path[step_idx] = next_path_point(path, step_idx, sim_pos, is_stuck);
    }

    for i in 0..data.tracked_gravity_sources.positions.len() {
        let sim_pos = data.tracked_gravity_sources.positions[i];
        let is_stuck = data.tracked_gravity_sources.stuck[i];
        let path = &mut data.predicted_paths[non_grav_count + i].1;
        path[step_idx] = next_path_point(path, step_idx, sim_pos, is_stuck);
    }
}

fn predict_orbits(mut data: ResMut<TrackingData>) {
    if PREDICTION_STEPS == 0 || PREDICTION_DT <= 0.0 {
        return;
    }

    let data = &mut *data;

    for step_idx in 0..PREDICTION_STEPS {
        compute_all_grav_accelerations(data);
        update_newtonian(data, PREDICTION_DT);
        compute_all_grav_accelerations(data);

        apply_capture(data);
        record_step_positions(data, step_idx);
    }

}

#[inline]
fn add_gravity_from_slice(
    acc: &mut Vec2,
    target_pos: Vec2,
    source_positions: &[Vec2],
    source_mus: &[f32],
    skip_idx: Option<usize>,
) {
    for j in 0..source_positions.len() {
        if skip_idx == Some(j) {
            continue;
        }
        *acc += get_gravity(target_pos, source_positions[j], source_mus[j]);
    }
}

fn compute_all_grav_accelerations(data: &mut TrackingData) {
    let tg_pos = &data.tracked_gravity_sources.positions;
    let tg_mu = &data.tracked_gravity_sources.mus;
    let dg_pos = &data.dynamic_gravity_sources.positions;
    let dg_mu = &data.dynamic_gravity_sources.mus;
    let sg_pos = &data.static_gravity_sources.positions;
    let sg_mu = &data.static_gravity_sources.mus;

    for i in 0..data.tracked_non_gravity.entities.len() {
        let pos = data.tracked_non_gravity.positions[i];
        let mut acc = Vec2::ZERO;
        add_gravity_from_slice(&mut acc, pos, tg_pos, tg_mu, None);
        add_gravity_from_slice(&mut acc, pos, dg_pos, dg_mu, None);
        add_gravity_from_slice(&mut acc, pos, sg_pos, sg_mu, None);
        data.tracked_non_gravity.grav_accelerations[i] = acc;
    }

    for i in 0..data.tracked_gravity_sources.entities.len() {
        let pos = data.tracked_gravity_sources.positions[i];
        let mut acc = Vec2::ZERO;
        add_gravity_from_slice(&mut acc, pos, tg_pos, tg_mu, Some(i));
        add_gravity_from_slice(&mut acc, pos, dg_pos, dg_mu, None);
        add_gravity_from_slice(&mut acc, pos, sg_pos, sg_mu, None);
        data.tracked_gravity_sources.grav_accelerations[i] = acc;
    }

    for i in 0..data.dynamic_gravity_sources.entities.len() {
        let pos = data.dynamic_gravity_sources.positions[i];
        let mut acc = Vec2::ZERO;
        add_gravity_from_slice(&mut acc, pos, tg_pos, tg_mu, None);
        add_gravity_from_slice(&mut acc, pos, dg_pos, dg_mu, Some(i));
        add_gravity_from_slice(&mut acc, pos, sg_pos, sg_mu, None);
        data.dynamic_gravity_sources.grav_accelerations[i] = acc;
    }
}
