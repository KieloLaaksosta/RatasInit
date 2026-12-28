use super::{g0_launcher::spawn_g0_launcher, spewer::spawn_spewer};
use crate::assets::animation::Animated;
use crate::assets::sprites::SpriteBank;
use crate::gameplay::hp::{ConditionPoints, spawn_cd_display};
use crate::input::{Action, ActionState};
use crate::loader::PlayerSheet;
use crate::physics::components::*;
use bevy::prelude::*;
use bevy::sprite::Anchor;

pub fn spawn_player(pos: Vec2, map: Entity, commands: &mut Commands, bank: &SpriteBank) -> Entity {
    let entry = bank.entry(PlayerSheet::SHEET);

    let id = commands
        .spawn((
            ChildOf(map),
            Animated::new(PlayerSheet::SHEET, PlayerSheet::IDLE, true),
            Sprite {
                image: entry.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: entry.layout.clone(),
                    index: PlayerSheet::IDLE.start,
                }),
                ..default()
            },
            Anchor::from(PlayerSheet::ANCHOR),
            PlayerController::default(),
            CircCollider { radius: 4.0 },
            NewtonianPhysicsBundle {
                position: Position { value: pos },
                mass: Mass::new(1.0),
                ..default()
            },
            RotationBundle {
                velocity: AngularVelocity { value: 0.0 },
                intertia: Inertia { value: 1.0 },
                ..default()
            },
            Transform::default(),
            Tracked,
            ConditionPoints::new(10.0),
        ))
        .id();

    spawn_cd_display(commands, map, id, 10.0, Vec2::ONE);
    spawn_spewer(id, commands);
    spawn_g0_launcher(id, commands);

    id
}

#[derive(Component, Clone, Copy)]
pub struct PlayerController {
    pub thrust_forward: f32,
    pub thrust_backward: f32,
    pub torque: f32,
    pub was_accelerating: bool,
    #[allow(dead_code)]
    pub out_of_bounds_time: f32,
}

impl Default for PlayerController {
    fn default() -> Self {
        Self {
            thrust_forward: 100.0,
            thrust_backward: 70.0,
            torque: 10.0,
            was_accelerating: false,
            out_of_bounds_time: 0.0,
        }
    }
}

struct FrameActions {
    forward_dir: f32,
    rot_dir: f32,
}

pub fn player_movement_system(
    action_state: Res<ActionState>,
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

    for (mut controller, rotation, mut force, mut torque, mut ang_vel, mut anim, mut sprite) in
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
            controller.was_accelerating,
            accelerating,
            &bank,
            &mut anim,
            &mut sprite,
        );

        controller.was_accelerating = accelerating;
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
    bank: &SpriteBank,
    anim: &mut Animated,
    sprite: &mut Sprite,
) {
    if accelerating && !prev_accelerating {
        anim.set_clip(PlayerSheet::ACCELERATE_START, false, sprite, bank);
    } else if !accelerating && prev_accelerating {
        anim.set_clip(PlayerSheet::ACCELERATE_END, false, sprite, bank);
    }

    if anim.finished {
        if anim.clip == PlayerSheet::ACCELERATE_START && accelerating {
            anim.set_clip(PlayerSheet::ACCELERATE, true, sprite, bank);
        } else if anim.clip == PlayerSheet::ACCELERATE_END && !accelerating {
            anim.set_clip(PlayerSheet::IDLE, true, sprite, bank);
        }
    }
}

#[allow(dead_code)]
fn update_out_of_bounds() {}
