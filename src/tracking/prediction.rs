use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use super::tracking::TrackingData;
use crate::physics::components::*;
use crate::physics::systems::get_gravity;

pub const PREDICTION_STEPS: usize = 128;
pub const PREDICTION_STRIDE: usize = 4;
pub const PREDICTION_SAVED_STEPS: usize = PREDICTION_STEPS.div_ceil(PREDICTION_STRIDE);
pub const PREDICTION_HISTORY: usize = 4;

pub const PREDICTION_DT: f32 = 0.05;
pub const CAPTURE_RADIUS: f32 = 16.0;
pub const CAPTURE_RADIUS_SQ: f32 = CAPTURE_RADIUS * CAPTURE_RADIUS;

#[derive(Clone, Debug)]
pub struct PathHistory {
    pub ring: [[Vec2; PREDICTION_SAVED_STEPS]; PREDICTION_HISTORY],
    pub write_idx: usize,
    pub count: usize,
}

impl Default for PathHistory {
    fn default() -> Self {
        Self {
            ring: [[Vec2::ZERO; PREDICTION_SAVED_STEPS]; PREDICTION_HISTORY],
            write_idx: 0,
            count: 0,
        }
    }
}

impl PathHistory {
    pub fn clear(&mut self) {
        self.write_idx = 0;
        self.count = 0;
    }

    pub fn push(&mut self, path: &[Vec2; PREDICTION_SAVED_STEPS]) {
        self.ring[self.write_idx] = *path;
        self.write_idx = (self.write_idx + 1) % PREDICTION_HISTORY;
        self.count = (self.count + 1).min(PREDICTION_HISTORY);
    }

    #[inline]
    fn chronological_slot(&self, age_idx: usize) -> usize {
        let start = (self.write_idx + PREDICTION_HISTORY - self.count) % PREDICTION_HISTORY;
        (start + age_idx) % PREDICTION_HISTORY
    }

    pub fn averaged_point(&self, step_idx: usize) -> Vec2 {
        if self.count == 0 {
            return Vec2::ZERO;
        }
        if self.count == 1 {
            return self.ring[self.chronological_slot(0)][step_idx];
        }

        const CHANGE_SCALE: f32 = 4.0;
        const CHANGE_GAIN: f32 = 4.0;
        const RECENCY_BASE: f32 = 1.5;

        let mut latest_delta = 0.0_f32;
        let mut prev_pt = self.ring[self.chronological_slot(0)][step_idx];
        for age in 1..self.count {
            let pt = self.ring[self.chronological_slot(age)][step_idx];
            latest_delta = pt.distance(prev_pt);
            prev_pt = pt;
        }

        let normalized_jump = (latest_delta / CHANGE_SCALE).max(0.0);
        let motion_boost = CHANGE_GAIN * normalized_jump * normalized_jump;

        let mut weighted_sum = Vec2::ZERO;
        let mut weight_sum = 0.0_f32;

        for age in 0..self.count {
            let pt = self.ring[self.chronological_slot(age)][step_idx];
            let recency = RECENCY_BASE.powi(age as i32);
            let weight = if age + 1 == self.count {
                recency * (1.0 + motion_boost)
            } else {
                recency
            };

            weighted_sum += pt * weight;
            weight_sum += weight;
        }

        if weight_sum > 0.0 {
            weighted_sum / weight_sum
        } else {
            prev_pt
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct PredictionHistory {
    pub by_entity: HashMap<Entity, PathHistory>,
}

pub fn sync_tracking_data(
    mut data: ResMut<TrackingData>,
    mut history: ResMut<PredictionHistory>,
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
            .push((entity, [Vec2::ZERO; PREDICTION_SAVED_STEPS]));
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
            .push((entity, [Vec2::ZERO; PREDICTION_SAVED_STEPS]));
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

    let active_entities: HashSet<Entity> = data
        .predicted_paths
        .iter()
        .map(|(entity, _)| *entity)
        .collect();
    history
        .by_entity
        .retain(|entity, _| active_entities.contains(entity));
}

pub fn predict_orbits(mut data: ResMut<TrackingData>, mut history: ResMut<PredictionHistory>) {
    if PREDICTION_STEPS == 0 || PREDICTION_SAVED_STEPS == 0 || PREDICTION_DT <= 0.0 {
        return;
    }

    let data = &mut *data;

    for step_idx in 0..PREDICTION_STEPS {
        compute_all_grav_accelerations(data);
        update_newtonian(data, PREDICTION_DT);
        apply_capture(data);
        record_step_positions(data, step_idx);
    }

    for (entity, path) in &data.predicted_paths {
        history.by_entity.entry(*entity).or_default().push(path);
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
        data.tracked_non_gravity.stuck[i] = is_captured(pos, tg_pos, dg_pos, sg_pos);
    }

    for i in 0..data.tracked_gravity_sources.entities.len() {
        if data.tracked_gravity_sources.stuck[i] {
            continue;
        }
        let pos = data.tracked_gravity_sources.positions[i];
        data.tracked_gravity_sources.stuck[i] = is_captured(pos, tg_pos, dg_pos, sg_pos);
    }
}

#[inline]
fn next_path_point(
    path: &[Vec2; PREDICTION_SAVED_STEPS],
    saved_idx: usize,
    sim_pos: Vec2,
    is_stuck: bool,
) -> Vec2 {
    if is_stuck && saved_idx > 0 {
        path[saved_idx - 1]
    } else {
        sim_pos
    }
}

fn record_step_positions(data: &mut TrackingData, step_idx: usize) {
    if step_idx % PREDICTION_STRIDE != 0 {
        return;
    }

    let saved_idx = step_idx / PREDICTION_STRIDE;
    let non_grav_count = data.tracked_non_gravity.positions.len();

    for i in 0..non_grav_count {
        let sim_pos = data.tracked_non_gravity.positions[i];
        let is_stuck = data.tracked_non_gravity.stuck[i];
        let path = &mut data.predicted_paths[i].1;
        path[saved_idx] = next_path_point(path, saved_idx, sim_pos, is_stuck);
    }

    for i in 0..data.tracked_gravity_sources.positions.len() {
        let sim_pos = data.tracked_gravity_sources.positions[i];
        let is_stuck = data.tracked_gravity_sources.stuck[i];
        let path = &mut data.predicted_paths[non_grav_count + i].1;
        path[saved_idx] = next_path_point(path, saved_idx, sim_pos, is_stuck);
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
