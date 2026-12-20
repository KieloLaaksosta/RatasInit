use crate::assets::animation::{Animated, AnimationState};
use crate::assets::sprites::{EsineetSprite, SheetSprites, SpriteBank};
use crate::input::{Action, ActionState};
use crate::loader::PlayerSheet;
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
    pub was_thrusting: bool,
}

impl Default for PlayerController {
    fn default() -> Self {
        Self {
            thrust_forward: 400.0,
            thrust_backward: 250.0,
            torque: 10.0,
            was_thrusting: false,
        }
    }
}

struct FrameActions {
    forward_dir: f32,
    rot_dir: f32,
}

pub fn player_movement_system(
    action_state: Res<ActionState>,
    anim_state: Res<AnimationState>,
    bank: Res<SpriteBank>,
    mut query: Query<(
        &mut PlayerController,
        &Rotation,
        &mut Force,
        &mut Torque,
        &mut AngularVelocity,
        &mut Animated,
        &mut Sprite,
    )>,
) {
    let actions = read_actions(&action_state);

    for (controller, rotation, mut force, mut torque, mut ang_vel, mut anim, mut sprite) in
        &mut query
    {
        let accelerating = update_movement(
            &actions,
            &controller,
            rotation,
            &mut force,
            &mut torque,
            &mut ang_vel,
        );

        update_thruster_animation(
            controller.was_thrusting,
            accelerating,
            anim_state.tick,
            &bank,
            &mut anim,
            &mut sprite,
        );
    }
}

fn axis(state: &ActionState, positive: Action, negative: Action) -> f32 {
    let pos = state.is_pressed(positive) as i8 as f32;
    let neg = state.is_pressed(negative) as i8 as f32;
    pos - neg
}

fn read_actions(action_state: &ActionState) -> FrameActions {
    FrameActions {
        forward_dir: axis(action_state, Action::Forward, Action::Backward),
        rot_dir: axis(action_state, Action::CounterClockwise, Action::Clockwise),
    }
}

fn update_movement(
    actions: &FrameActions,
    controller: &PlayerController,
    rotation: &Rotation,
    force: &mut Force,
    torque: &mut Torque,
    ang_vel: &mut AngularVelocity,
) -> bool {
    let mut accelerating = false;

    if actions.forward_dir != 0.0 {
        let thrust = if actions.forward_dir > 0.0 {
            controller.thrust_forward
        } else {
            -controller.thrust_backward
        };
        let forward = Vec2::from_angle(rotation.radian);
        force.value += thrust * forward;
        accelerating = true;
    }

    if actions.rot_dir != 0.0 {
        torque.value += actions.rot_dir * controller.torque;
    } else {
        ang_vel.value = 0.0;
    }

    accelerating
}

fn update_thruster_animation(
    prev_accelerating: bool,
    accelerating: bool,
    tick: u64,
    bank: &SpriteBank,
    anim: &mut Animated,
    sprite: &mut Sprite,
) {
    if accelerating && !prev_accelerating {
        anim.set_clip(PlayerSheet::ACCELERATE_START, false, tick, sprite, bank);
    } else if !accelerating && prev_accelerating {
        anim.set_clip(PlayerSheet::ACCELERATE_END, false, tick, sprite, bank);
    }

    if anim.finished {
        if anim.clip == PlayerSheet::ACCELERATE_START && accelerating {
            anim.set_clip(PlayerSheet::ACCELERATE, true, tick, sprite, bank);
        } else if anim.clip == PlayerSheet::ACCELERATE_END && !accelerating {
            anim.set_clip(PlayerSheet::IDLE, true, tick, sprite, bank);
        }
    }
}
