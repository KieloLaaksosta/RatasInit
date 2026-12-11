use bevy::prelude::*;
use crate::physics::components::*;

const GRAVITY_SCALE: f32 = 10_000.0; 

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                apply_gravity,
                kick,
                drift,
                apply_gravity,
                kick,
                clear_forces,
                drive_position_to_transform,
                update_rotation,
                drive_rotation_to_transform,
            )
            .chain(),
        );
    }
}

fn apply_gravity(
    sources: Query<(Entity, &Position, &GravitySource)>,
    mut bodies: Query<(Entity, &Position, &Mass, &mut GravitationalAcceleration)>,
) {
    for (body_entity, body_pos, mass, mut grav_force) in &mut bodies {
        grav_force.value = Vec2::ZERO;

        if mass.is_infinite() {
            continue;
        }

        let mut total_grav_acc = Vec2::ZERO;
        for (source_entity, source_pos, source) in &sources {
            if source_entity == body_entity {
                continue;
            }

            let delta = source_pos.value - body_pos.value;
            let dist_sq = delta.length_squared();
            if dist_sq <= f32::EPSILON {
                continue;
            }

            let inv_dist_cube = 1.0 / dist_sq; // Koska etäisyys planeettan on pieni, suhteelliset etäisyyden muutokset ovat suuria. Lineaarinen painovoima sopii peliin paremmin vaikka se onkin epäfysikaalinen.
            let accel = GRAVITY_SCALE * source.mu * delta * inv_dist_cube;
            total_grav_acc += accel;
        }

        grav_force.value = total_grav_acc;
    }
}

fn kick(
    time: Res<Time>,
    mut query: Query<(
        &mut Velocity,
        &Force,
        &GravitationalAcceleration,
        &Mass,
    )>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let half_dt = 0.5 * dt;
    for (mut velocity, force, grav_acc, mass) in &mut query {
        let acc = (force.value) * mass.inv_mass() + grav_acc.value;
        velocity.value += acc * half_dt;
    }
}

fn drift(
    time: Res<Time>,
    mut query: Query<(&mut Position, &Velocity)>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    for (mut position, velocity) in &mut query {
        position.value += velocity.value * dt;
    }
}

fn clear_forces(
    mut query: Query<&mut Force>,
) {
    for mut force in &mut query {
        force.value = Vec2::ZERO;
    }
}

fn drive_position_to_transform(
    mut query: Query<(&Position, &mut Transform)>,
) {
    for (position, mut transform) in &mut query {
        transform.translation = position.value.extend(transform.translation.z);
    }
}

fn update_rotation(
    time: Res<Time>,
    mut query: Query<(&mut Rotation, &mut AngularVelocity, &mut Torque, &Inertia)>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    for (mut rotation, mut angular_velocity, mut torque, inertia) in &mut query {
        if inertia.value > 0.0 {
            let angular_accel = torque.value / inertia.value;
            angular_velocity.value += angular_accel * dt;
        }

        rotation.radian += angular_velocity.value * dt;

        torque.value = 0.0;
    }
}

fn drive_rotation_to_transform(
    mut query: Query<(&Rotation, &mut Transform)>,
) {
    for (rotation, mut transform) in &mut query {
        transform.rotation = Quat::from_rotation_z(rotation.radian);
    }
}