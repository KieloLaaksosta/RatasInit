use super::g0::spawn_g0;
use crate::assets::sprites::{Sheet, SpriteBank};
use crate::input::{Action, ActionState};
use crate::maps::ActiveMap;
use crate::physics::components::{Position, Rotation, Velocity};
use bevy::prelude::*;

const G0_LEVEL_COUNT: usize = 6;
const G0_CHARGE_TIME: f32 = 1.5;
pub const G0_SPAWN_OFFSET: f32 = 12.0;
pub const G0_SPEED: f32 = 45.0;

#[derive(Component, Default)]
pub struct G0Launcher {
    pub charge_time: f32,
}

pub fn spawn_g0_launcher(player: Entity, commands: &mut Commands) {
    commands
        .entity(player)
        .insert((G0Launcher::default(), G0Preview::default()));
}

pub fn update_g0_launcher(
    time: Res<Time>,
    actions: Res<ActionState>,
    active_map: Res<ActiveMap>,
    bank: Res<SpriteBank>,
    mut launchers: Query<(
        Entity,
        &mut G0Launcher,
        &mut G0Preview,
        &Position,
        &Rotation,
        Option<&Velocity>,
    )>,
    mut previews: Query<(&mut Sprite, &mut Transform), Without<G0Launcher>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let charging = actions.is_pressed(Action::SecondaryFire);

    for (player, mut launcher, mut preview, parent_pos, parent_rot, parent_vel) in &mut launchers {
        if charging {
            launcher.charge_time = (launcher.charge_time + dt).min(G0_CHARGE_TIME);
            let level = charge_level(launcher.charge_time);
            update_g0_preview(
                &mut commands,
                &bank,
                player,
                active_map.entity,
                parent_pos.value,
                parent_rot.radian,
                &mut preview,
                &mut previews,
                level,
            );
        } else if launcher.charge_time > 0.0 {
            let level = charge_level(launcher.charge_time);
            if let Some(map) = active_map.entity {
                let forward = Vec2::from_angle(parent_rot.radian);
                let spawn_pos = parent_pos.value + forward * G0_SPAWN_OFFSET;
                let velocity =
                    parent_vel.map(|v| v.value).unwrap_or(Vec2::ZERO) + forward * G0_SPEED;
                spawn_g0(map, &mut commands, &bank, spawn_pos, velocity, level);
            }
            launcher.charge_time = 0.0;
            if let Some(entity) = preview.entity.take() {
                commands.entity(entity).despawn();
            }
        }
    }
}

#[derive(Component, Default)]
pub(crate) struct G0Preview {
    entity: Option<Entity>,
}

fn charge_level(charge_time: f32) -> usize {
    ((charge_time / G0_CHARGE_TIME * G0_LEVEL_COUNT as f32).ceil() as usize)
        .clamp(1, G0_LEVEL_COUNT)
        - 1
}

fn update_g0_preview(
    commands: &mut Commands,
    bank: &SpriteBank,
    player: Entity,
    map: Option<Entity>,
    player_pos: Vec2,
    rotation: f32,
    preview: &mut G0Preview,
    visuals: &mut Query<(&mut Sprite, &mut Transform), Without<G0Launcher>>,
    level: usize,
) {
    let forward = Vec2::from_angle(rotation);
    let preview_pos = player_pos + forward * G0_SPAWN_OFFSET;
    if let Some(entity) = preview.entity {
        if let Ok((mut sprite, mut transform)) = visuals.get_mut(entity) {
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = level;
            }
            transform.translation = preview_pos.extend(1.0);
        }
        return;
    }

    let entry = bank.entry(Sheet::G0);
    let cage = commands
        .spawn((
            ChildOf(map.unwrap_or(player)),
            Sprite {
                image: entry.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: entry.layout.clone(),
                    index: level,
                }),
                ..default()
            },
            Transform::from_translation(preview_pos.extend(1.0)),
            G0PreviewCore,
        ))
        .id();
    preview.entity = Some(cage);
}

#[derive(Component)]
pub(crate) struct G0PreviewCore;

pub fn update_g0_preview_spin(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<G0PreviewCore>>,
) {
    let delta = Quat::from_rotation_z(time.delta_secs() * 2.0);
    for mut transform in &mut query {
        transform.rotation *= delta;
    }
}
