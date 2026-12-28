use super::components::*;
use bevy::prelude::*;
use std::collections::HashSet;

pub const RETENTION_FACTOR: f32 = 1.0;
pub const SPATIAL_GRID_SIZE: f32 = 250.0;
pub const SPATIAL_GRID_CELLS_PER_AXIS: i32 = 10;
const SPATIAL_CELL_SIZE: f32 = SPATIAL_GRID_SIZE / SPATIAL_GRID_CELLS_PER_AXIS as f32;
const GRID_MIN: f32 = -SPATIAL_GRID_SIZE * 0.5;
const GRID_MAX: f32 = SPATIAL_GRID_SIZE * 0.5;
const CORE_BUCKET_COUNT: usize = 100;
const BUCKET_COUNT: usize = CORE_BUCKET_COUNT + 8;

#[derive(Resource)]
pub struct SpatialGrid {
    counts: [usize; BUCKET_COUNT],
    offsets: [usize; BUCKET_COUNT + 1],
    cursors: [usize; BUCKET_COUNT],
    collider_indices: Vec<usize>,
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self {
            counts: [0; BUCKET_COUNT],
            offsets: [0; BUCKET_COUNT + 1],
            cursors: [0; BUCKET_COUNT],
            collider_indices: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
struct ColliderSnapshot {
    entity: Entity,
    pos: Vec2,
    radius: f32,
    inv_mass: f32,
    is_particle: bool,
}

#[derive(Message, Clone, Copy)]
pub struct CollisionPair {
    pub a: Entity,
    pub b: Entity,
}

pub fn do_collisions(
    objects: Query<Entity, (With<CircCollider>, Without<ParticleLayer>)>,
    colliders: Query<(
        Entity,
        &mut Position,
        &CircCollider,
        Option<&Mass>,
        Option<&mut Velocity>,
        Option<&ParticleLayer>,
    )>,
    messages: MessageWriter<CollisionPair>,
    mut grid: Local<SpatialGrid>,
) {
    circle_collisions(objects, colliders, messages, &mut grid);
}

fn find_object_collisions(
    object_indices: &[usize],
    colliders: &[ColliderSnapshot],
    grid: &mut SpatialGrid,
) -> Vec<(Entity, Entity)> {
    let mut pairs = Vec::new();
    let mut seen_pairs = HashSet::new();

    grid.counts.fill(0);
    for collider in colliders {
        for_each_covered_bucket(collider, |bucket| grid.counts[bucket] += 1);
    }

    grid.offsets[0] = 0;
    for bucket in 0..BUCKET_COUNT {
        grid.offsets[bucket + 1] = grid.offsets[bucket] + grid.counts[bucket];
        grid.cursors[bucket] = grid.offsets[bucket];
    }
    grid.collider_indices.clear();
    grid.collider_indices.resize(grid.offsets[BUCKET_COUNT], 0);

    for (index, collider) in colliders.iter().enumerate() {
        for_each_covered_bucket(collider, |bucket| {
            let slot = grid.cursors[bucket];
            grid.collider_indices[slot] = index;
            grid.cursors[bucket] += 1;
        });
    }

    for &obj_idx in object_indices {
        let obj = colliders[obj_idx];
        for_each_covered_bucket(&obj, |bucket| {
            for slot in grid.offsets[bucket]..grid.offsets[bucket + 1] {
                let other_idx = grid.collider_indices[slot];
                let other = colliders[other_idx];
                if obj_idx == other_idx
                    || (!other.is_particle && obj_idx > other_idx)
                    || (obj.inv_mass == 0.0 && other.inv_mass == 0.0)
                    || !seen_pairs.insert((obj_idx.min(other_idx), obj_idx.max(other_idx)))
                {
                    continue;
                }

                let max_dist = obj.radius + other.radius;
                if obj.pos.distance_squared(other.pos) <= max_dist * max_dist {
                    pairs.push((obj.entity, other.entity));
                }
            }
        });
    }

    pairs
}

fn for_each_covered_bucket(collider: &ColliderSnapshot, mut visit: impl FnMut(usize)) {
    let radius = collider.radius.max(0.0);
    let min_x = collider.pos.x - radius;
    let max_x = collider.pos.x + radius;
    let min_y = collider.pos.y - radius;
    let max_y = collider.pos.y + radius;

    for y in 0..SPATIAL_GRID_CELLS_PER_AXIS {
        let cell_min_y = GRID_MIN + y as f32 * SPATIAL_CELL_SIZE;
        let cell_max_y = cell_min_y + SPATIAL_CELL_SIZE;
        if max_y < cell_min_y || min_y > cell_max_y {
            continue;
        }
        for x in 0..SPATIAL_GRID_CELLS_PER_AXIS {
            let cell_min_x = GRID_MIN + x as f32 * SPATIAL_CELL_SIZE;
            let cell_max_x = cell_min_x + SPATIAL_CELL_SIZE;
            if max_x >= cell_min_x && min_x <= cell_max_x {
                visit((y * SPATIAL_GRID_CELLS_PER_AXIS + x) as usize);
            }
        }
    }

    let overflow = [
        min_x < GRID_MIN && max_y >= GRID_MAX,
        max_y >= GRID_MAX && max_x >= GRID_MIN && min_x <= GRID_MAX,
        max_x >= GRID_MAX && max_y >= GRID_MAX,
        min_x < GRID_MIN && max_y >= GRID_MIN && min_y <= GRID_MAX,
        max_x >= GRID_MAX && max_y >= GRID_MIN && min_y <= GRID_MAX,
        min_x < GRID_MIN && min_y < GRID_MIN,
        min_y < GRID_MIN && max_x >= GRID_MIN && min_x <= GRID_MAX,
        max_x >= GRID_MAX && min_y < GRID_MIN,
    ];
    for (index, overlaps) in overflow.into_iter().enumerate() {
        if overlaps {
            visit(CORE_BUCKET_COUNT + index);
        }
    }
}

fn circle_collisions(
    objects: Query<Entity, (With<CircCollider>, Without<ParticleLayer>)>,
    mut colliders: Query<(
        Entity,
        &mut Position,
        &CircCollider,
        Option<&Mass>,
        Option<&mut Velocity>,
        Option<&ParticleLayer>,
    )>,
    mut messages: MessageWriter<CollisionPair>,
    grid: &mut SpatialGrid,
) {
    let snapshots: Vec<ColliderSnapshot> = colliders
        .iter()
        .map(
            |(entity, pos, collider, mass, _, particle_layer)| ColliderSnapshot {
                entity,
                pos: pos.value,
                radius: collider.radius,
                inv_mass: mass.map_or(0.0, |m| m.inv_mass()),
                is_particle: particle_layer.is_some(),
            },
        )
        .collect();

    let object_indices: Vec<usize> = objects
        .iter()
        .filter_map(|obj_entity| snapshots.iter().position(|s| s.entity == obj_entity))
        .collect();

    let candidate_pairs = find_object_collisions(&object_indices, &snapshots, grid);

    for (entity_a, entity_b) in candidate_pairs {
        let Ok(
            [(_, mut pos_a, col_a, mass_a, mut vel_a, layer_a), (_, mut pos_b, col_b, mass_b, mut vel_b, layer_b)],
        ) = colliders.get_many_mut([entity_a, entity_b])
        else {
            continue;
        };

        if layer_a.is_some() && layer_b.is_some() {
            continue;
        }

        let inv_m_a = mass_a.map_or(0.0, |m| m.inv_mass());
        let inv_m_b = mass_b.map_or(0.0, |m| m.inv_mass());
        let total_inv_mass = inv_m_a + inv_m_b;

        if total_inv_mass == 0.0 {
            continue;
        }

        let delta = pos_b.value - pos_a.value;
        let dist_sq = delta.length_squared();
        let min_dist = col_a.radius + col_b.radius;

        if dist_sq >= min_dist * min_dist {
            continue;
        }

        let dist = dist_sq.sqrt();
        let normal = if dist > f32::EPSILON {
            delta / dist
        } else {
            Vec2::Y
        };

        let penetration = min_dist - dist;
        let correction = normal * (penetration / total_inv_mass);
        pos_a.value -= correction * inv_m_a;
        pos_b.value += correction * inv_m_b;

        messages.write(CollisionPair {
            a: entity_a,
            b: entity_b,
        });

        if vel_a.is_none() && vel_b.is_none() {
            continue;
        }

        let v_a = vel_a.as_deref().map_or(Vec2::ZERO, |v| v.value);
        let v_b = vel_b.as_deref().map_or(Vec2::ZERO, |v| v.value);

        let rel_vel = v_b - v_a;
        let vel_along_normal = rel_vel.dot(normal);

        if vel_along_normal >= 0.0 {
            continue;
        }

        let j = -(1.0 + RETENTION_FACTOR) * vel_along_normal / total_inv_mass;
        let impulse = normal * j;

        if let Some(ref mut va) = vel_a {
            if inv_m_a > 0.0 {
                va.value -= impulse * inv_m_a;
            }
        }
        if let Some(ref mut vb) = vel_b {
            if inv_m_b > 0.0 {
                vb.value += impulse * inv_m_b;
            }
        }
    }
}
