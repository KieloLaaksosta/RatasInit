use super::components::*;
use bevy::prelude::*;

pub const RETENTION_FACTOR: f32 = 1.0;

#[derive(Clone, Copy)]
struct ColliderSnapshot {
    entity: Entity,
    pos: Vec2,
    radius: f32,
    inv_mass: f32,
}

#[derive(Message, Clone, Copy)]
pub struct CollisionPair {
    pub a: Entity,
    pub b: Entity,
}

pub fn do_collisions(
    query: Query<(
        Entity,
        &mut Position,
        &CircCollider,
        Option<&Mass>,
        Option<&mut Velocity>,
    )>,
    messages: MessageWriter<CollisionPair>,
) {
    circle_collisions(query, messages);
}

fn find_circle_collisions(colliders: &[ColliderSnapshot]) -> Vec<(Entity, Entity)> {
    let mut pairs = Vec::new();
    for i in 0..colliders.len() {
        for j in (i + 1)..colliders.len() {
            let a = colliders[i];
            let b = colliders[j];

            if a.inv_mass == 0.0 && b.inv_mass == 0.0 {
                continue;
            }

            let max_dist = a.radius + b.radius;
            if a.pos.distance_squared(b.pos) <= max_dist * max_dist {
                pairs.push((a.entity, b.entity));
            }
        }
    }
    pairs
}

fn circle_collisions(
    mut query: Query<(
        Entity,
        &mut Position,
        &CircCollider,
        Option<&Mass>,
        Option<&mut Velocity>,
    )>,
    mut messages: MessageWriter<CollisionPair>,
) {
    let snapshots: Vec<ColliderSnapshot> = query
        .iter()
        .map(|(entity, pos, collider, mass, _)| ColliderSnapshot {
            entity,
            pos: pos.value,
            radius: collider.radius,
            inv_mass: mass.map_or(0.0, |m| m.inv_mass()),
        })
        .collect();

    let candidate_pairs = find_circle_collisions(&snapshots);

    for (entity_a, entity_b) in candidate_pairs {
        let Ok(
            [
                (_, mut pos_a, col_a, mass_a, mut vel_a),
                (_, mut pos_b, col_b, mass_b, mut vel_b),
            ],
        ) = query.get_many_mut([entity_a, entity_b])
        else {
            continue;
        };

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
