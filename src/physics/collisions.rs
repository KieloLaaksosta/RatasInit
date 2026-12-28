use super::components::*;
use bevy::prelude::*;
use std::collections::HashSet;

pub const RETENTION_FACTOR: f32 = 1.0;
pub const SPATIAL_GRID_SIZE: f32 = 250.0;
pub const SPATIAL_GRID_CELLS_PER_AXIS: usize = 16;
const CORE_BUCKET_COUNT: usize = SPATIAL_GRID_CELLS_PER_AXIS * SPATIAL_GRID_CELLS_PER_AXIS;
const BUCKET_COUNT: usize = CORE_BUCKET_COUNT + 8;

#[derive(Resource)]
pub struct SpatialGrid {
    size: Vec2,
    counts: [usize; BUCKET_COUNT],
    offsets: [usize; BUCKET_COUNT + 1],
    cursors: [usize; BUCKET_COUNT],
    collider_indices: Vec<usize>,
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self {
            size: Vec2::splat(SPATIAL_GRID_SIZE),
            counts: [0; BUCKET_COUNT],
            offsets: [0; BUCKET_COUNT + 1],
            cursors: [0; BUCKET_COUNT],
            collider_indices: Vec::new(),
        }
    }
}

impl SpatialGrid {
    pub fn set_size(&mut self, size: Vec2) {
        if size.is_finite() && size.min_element() > 0.0 {
            self.size = size;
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

#[derive(Clone, Copy)]
enum ColliderShape {
    Circle { radius: f32 },
    Rectangle { half_size: Vec2, rotation: f32 },
}

#[derive(Message, Clone, Copy)]
pub struct CollisionPair {
    pub a: Entity,
    pub b: Entity,
}

pub fn do_collisions(
    objects: Query<
        Entity,
        (
            Or<(With<CircCollider>, With<RectCollider>)>,
            Without<ParticleLayer>,
        ),
    >,
    colliders: Query<(
        Entity,
        &mut Position,
        Option<&CircCollider>,
        Option<&RectCollider>,
        Option<&Rotation>,
        Option<&Mass>,
        Option<&mut Velocity>,
        Option<&ParticleLayer>,
    )>,
    messages: MessageWriter<CollisionPair>,
    mut grid: ResMut<SpatialGrid>,
) {
    collisions(objects, colliders, messages, &mut grid);
}

fn find_object_collisions(
    object_indices: &[usize],
    colliders: &[ColliderSnapshot],
    grid: &mut SpatialGrid,
) -> Vec<(Entity, Entity)> {
    let mut pairs = Vec::new();
    let mut seen_pairs = HashSet::new();
    let grid_size = grid.size;

    grid.counts.fill(0);
    for collider in colliders {
        for_each_covered_bucket(collider, grid_size, |bucket| grid.counts[bucket] += 1);
    }

    grid.offsets[0] = 0;
    for bucket in 0..BUCKET_COUNT {
        grid.offsets[bucket + 1] = grid.offsets[bucket] + grid.counts[bucket];
        grid.cursors[bucket] = grid.offsets[bucket];
    }
    grid.collider_indices.clear();
    grid.collider_indices.resize(grid.offsets[BUCKET_COUNT], 0);

    for (index, collider) in colliders.iter().enumerate() {
        for_each_covered_bucket(collider, grid_size, |bucket| {
            let slot = grid.cursors[bucket];
            grid.collider_indices[slot] = index;
            grid.cursors[bucket] += 1;
        });
    }

    for &obj_idx in object_indices {
        let obj = colliders[obj_idx];
        for_each_covered_bucket(&obj, grid_size, |bucket| {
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

                pairs.push((obj.entity, other.entity));
            }
        });
    }

    pairs
}

fn for_each_covered_bucket(
    collider: &ColliderSnapshot,
    grid_size: Vec2,
    mut visit: impl FnMut(usize),
) {
    let radius = collider.radius.max(0.0);
    let min_x = collider.pos.x - radius;
    let max_x = collider.pos.x + radius;
    let min_y = collider.pos.y - radius;
    let max_y = collider.pos.y + radius;

    let grid_min = -grid_size * 0.5;
    let grid_max = grid_size * 0.5;
    let cell_size = grid_size / SPATIAL_GRID_CELLS_PER_AXIS as f32;
    for y in 0..SPATIAL_GRID_CELLS_PER_AXIS {
        let cell_min_y = grid_min.y + y as f32 * cell_size.y;
        let cell_max_y = cell_min_y + cell_size.y;
        if max_y < cell_min_y || min_y > cell_max_y {
            continue;
        }
        for x in 0..SPATIAL_GRID_CELLS_PER_AXIS {
            let cell_min_x = grid_min.x + x as f32 * cell_size.x;
            let cell_max_x = cell_min_x + cell_size.x;
            if max_x >= cell_min_x && min_x <= cell_max_x {
                visit((y * SPATIAL_GRID_CELLS_PER_AXIS + x) as usize);
            }
        }
    }

    let overflow = [
        min_x < grid_min.x && max_y >= grid_max.y,
        max_y >= grid_max.y && max_x >= grid_min.x && min_x <= grid_max.x,
        max_x >= grid_max.x && max_y >= grid_max.y,
        min_x < grid_min.x && max_y >= grid_min.y && min_y <= grid_max.y,
        max_x >= grid_max.x && max_y >= grid_min.y && min_y <= grid_max.y,
        min_x < grid_min.x && min_y < grid_min.y,
        min_y < grid_min.y && max_x >= grid_min.x && min_x <= grid_max.x,
        max_x >= grid_max.x && min_y < grid_min.y,
    ];
    for (index, overlaps) in overflow.into_iter().enumerate() {
        if overlaps {
            visit(CORE_BUCKET_COUNT + index);
        }
    }
}

fn collisions(
    objects: Query<
        Entity,
        (
            Or<(With<CircCollider>, With<RectCollider>)>,
            Without<ParticleLayer>,
        ),
    >,
    mut colliders: Query<(
        Entity,
        &mut Position,
        Option<&CircCollider>,
        Option<&RectCollider>,
        Option<&Rotation>,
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
            |(entity, pos, circle, rectangle, _rotation, mass, _, particle_layer)| {
                let radius = match (circle, rectangle) {
                    (Some(circle), _) => circle.radius,
                    (None, Some(rectangle)) => {
                        let half_size = rectangle.half_size.abs();
                        half_size.length()
                    }
                    (None, None) => 0.0,
                };
                ColliderSnapshot {
                    entity,
                    pos: pos.value,
                    radius,
                    inv_mass: mass.map_or(0.0, |m| m.inv_mass()),
                    is_particle: particle_layer.is_some(),
                }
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
            [
                (_, mut pos_a, circ_a, rect_a, rot_a, mass_a, mut vel_a, layer_a),
                (_, mut pos_b, circ_b, rect_b, rot_b, mass_b, mut vel_b, layer_b),
            ],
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

        let shape_a = snapshot_shape(circ_a, rect_a, rot_a);
        let shape_b = snapshot_shape(circ_b, rect_b, rot_b);
        let Some((normal, penetration)) =
            collision_manifold(pos_a.value, shape_a, pos_b.value, shape_b)
        else {
            continue;
        };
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

fn snapshot_shape(
    circle: Option<&CircCollider>,
    rect: Option<&RectCollider>,
    rotation: Option<&Rotation>,
) -> ColliderShape {
    match (circle, rect) {
        (Some(circle), _) => ColliderShape::Circle {
            radius: circle.radius,
        },
        (None, Some(rect)) => ColliderShape::Rectangle {
            half_size: rect.half_size.abs(),
            rotation: rotation.map_or(0.0, |r| r.radian),
        },
        _ => ColliderShape::Circle { radius: 0.0 },
    }
}

fn axes(rotation: f32) -> [Vec2; 2] {
    [
        Vec2::from_angle(rotation),
        Vec2::from_angle(rotation + std::f32::consts::FRAC_PI_2),
    ]
}

fn collision_manifold(
    a_pos: Vec2,
    a: ColliderShape,
    b_pos: Vec2,
    b: ColliderShape,
) -> Option<(Vec2, f32)> {
    match (a, b) {
        (ColliderShape::Circle { radius: ar }, ColliderShape::Circle { radius: br }) => {
            circle_manifold(a_pos, ar, b_pos, br)
        }
        (
            ColliderShape::Rectangle {
                half_size: ah,
                rotation: ar,
            },
            ColliderShape::Rectangle {
                half_size: bh,
                rotation: br,
            },
        ) => {
            let delta = b_pos - a_pos;
            let aa = axes(ar);
            let ba = axes(br);
            let mut best_overlap = f32::INFINITY;
            let mut best_axis = Vec2::Y;
            for axis in aa.into_iter().chain(ba) {
                let ra = ah.x * axis.dot(aa[0]).abs() + ah.y * axis.dot(aa[1]).abs();
                let rb = bh.x * axis.dot(ba[0]).abs() + bh.y * axis.dot(ba[1]).abs();
                let overlap = ra + rb - delta.dot(axis).abs();
                if overlap <= 0.0 {
                    return None;
                }
                if overlap < best_overlap {
                    best_overlap = overlap;
                    best_axis = axis;
                }
            }
            Some((
                if delta.dot(best_axis) < 0.0 {
                    -best_axis
                } else {
                    best_axis
                },
                best_overlap,
            ))
        }
        (
            ColliderShape::Circle { radius },
            ColliderShape::Rectangle {
                half_size,
                rotation,
            },
        ) => circle_rect_manifold(a_pos, radius, b_pos, half_size, rotation).map(|(n, p)| (-n, p)),
        (
            ColliderShape::Rectangle {
                half_size,
                rotation,
            },
            ColliderShape::Circle { radius },
        ) => circle_rect_manifold(b_pos, radius, a_pos, half_size, rotation),
    }
}

fn circle_manifold(a: Vec2, ar: f32, b: Vec2, br: f32) -> Option<(Vec2, f32)> {
    let delta = b - a;
    let distance = delta.length();
    let penetration = ar + br - distance;
    (penetration > 0.0).then_some((
        if distance > f32::EPSILON {
            delta / distance
        } else {
            Vec2::Y
        },
        penetration,
    ))
}

fn circle_rect_manifold(
    circle: Vec2,
    radius: f32,
    rect: Vec2,
    half: Vec2,
    rotation: f32,
) -> Option<(Vec2, f32)> {
    let basis = axes(rotation);
    let local = Vec2::new((circle - rect).dot(basis[0]), (circle - rect).dot(basis[1]));
    let closest = local.clamp(-half, half);
    let difference = local - closest;
    let distance = difference.length();
    let normal_local;
    let penetration;
    if distance > f32::EPSILON {
        penetration = radius - distance;
        if penetration <= 0.0 {
            return None;
        }
        normal_local = difference / distance;
    } else {
        let dx = half.x - local.x.abs();
        let dy = half.y - local.y.abs();
        if dx < dy {
            normal_local = Vec2::new(if local.x < 0.0 { -1.0 } else { 1.0 }, 0.0);
            penetration = radius + dx;
        } else {
            normal_local = Vec2::new(0.0, if local.y < 0.0 { -1.0 } else { 1.0 });
            penetration = radius + dy;
        }
    }
    Some((
        basis[0] * normal_local.x + basis[1] * normal_local.y,
        penetration,
    ))
}
