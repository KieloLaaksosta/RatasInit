use bevy::prelude::*;
use crate::physics::components::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                update_newtonian_objects,
                drive_position_to_transform,
                update_rotation,
                drive_rotation_to_transform,
            )
                .chain(),
        );
    }
}

fn update_newtonian_objects(
    time: Res<Time>,
    mut query: Query<(
        &mut Position,
        &mut Velocity,
        &mut PreviousAcceleration,
        &mut Force,
        &Mass,
    )>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    for (mut position, mut velocity, mut prev_acc, mut force, mass) in &mut query {
        let acc = force.force * mass.inv_mass();

        position.pos += velocity.vel * dt + 0.5 * acc * dt * dt;
        velocity.vel += 0.5 * (prev_acc.prev_acc + acc) * dt;

        prev_acc.prev_acc = acc;
        force.force = Vec2::ZERO;
    }
}

fn drive_position_to_transform(
    mut query: Query<(
        &Position,
        &mut Transform,
    )>,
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