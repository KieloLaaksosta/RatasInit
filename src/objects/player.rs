use crate::assets::sprites::{EsineetSprite, SheetSprites, SpriteBank};
use crate::input::{Action, ActionState};
use crate::physics::components::*;
use bevy::prelude::*;

pub fn spawn_player(map: Entity, commands: &mut Commands, bank: &SpriteBank) -> Entity {
    commands
        .spawn((
            ChildOf(map),
            EsineetSprite::Player.sprite(bank),
            PlayerController::default(),
            CircCollider { radius: 16.0 },
            NewtonianPhysicsBundle {
                position: Position {
                    value: Vec2::new(0.0, -300.0),
                },
                mass: Mass::new(1.0),
                ..default()
            },
            RotationBundle {
                velocity: AngularVelocity { value: (10.0) },
                intertia: Inertia { value: 1.0 },
                ..default()
            },
            Transform::from_scale(Vec3::splat(4.0)),
            Tracked,
        ))
        .id()
}

#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerController {
    pub thrust_forward: f32,
    pub thrust_backward: f32,
    pub torque: f32,
}

impl Default for PlayerController {
    fn default() -> Self {
        Self {
            thrust_forward: 400.0,
            thrust_backward: 250.0,
            torque: 10.0,
        }
    }
}

pub fn player_movement_system(
    action_state: Res<ActionState>,
    mut query: Query<(
        &PlayerController,
        &Rotation,
        &mut Force,
        &mut Torque,
        &mut AngularVelocity,
    )>,
) {
    let forward_held = action_state.is_pressed(Action::Forward);
    let backward_held = action_state.is_pressed(Action::Backward);
    let forward_dir: f32 =
        (if forward_held { 1.0 } else { 0.0 }) + (if backward_held { -1.0 } else { 0.0 });

    let cw_held = action_state.is_pressed(Action::Clockwise);
    let ccw_held = action_state.is_pressed(Action::CounterClockwise);
    let rot_dir: f32 = (if cw_held { -1.0 } else { 0.0 }) + (if ccw_held { 1.0 } else { 0.0 });

    for (controller, rotation, mut force, mut torque, mut ang_vel) in &mut query {
        if forward_dir != 0.0 {
            let thrust = if forward_dir > 0.0 {
                controller.thrust_forward
            } else {
                -controller.thrust_backward
            };
            let forward = Vec2::from_angle(rotation.radian);
            force.value += thrust * forward;
        }

        if rot_dir != 0.0 {
            torque.value += rot_dir * controller.torque;
        } else {
            ang_vel.value = 0.0;
        }
    }
}
