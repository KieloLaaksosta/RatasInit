use super::items::spawn_shrapnell;
use crate::input::{Action, ActionState};
use crate::maps::ActiveMap;
use crate::physics::components::{Position, Rotation, Velocity};
use bevy::prelude::*;

#[derive(Component)]
pub struct Spewer {
    pub owner: Entity,
    pub fire_rate: f32,
    pub fire_wait: f32,
    pub speed: f32,
    pub shrapnel_mass: f32,
}

impl Spewer {
    fn with_owner(owner: Entity) -> Self {
        Self {
            owner: owner,
            fire_rate: 32.0,
            fire_wait: 0.0,
            speed: 90.0,
            shrapnel_mass: 0.005,
        }
    }
}

pub fn spawn_spewer(player: Entity, commands: &mut Commands) -> Entity {
    commands
        .spawn((ChildOf(player), Spewer::with_owner(player)))
        .id()
}

pub fn update_spewer(
    time: Res<Time>,
    actions: Res<ActionState>,
    active_map: ResMut<ActiveMap>,
    mut spewers: Query<(&mut Spewer)>,
    parents: Query<(&Position, &Rotation, Option<&Velocity>)>,
    mut commands: Commands,
) {
    let Some(map) = active_map.entity else {
        return;
    };

    let dt = time.delta_secs();
    let firing = actions.is_pressed(Action::PrimaryFire);

    for (mut spewer) in &mut spewers {
        spewer.fire_wait = (spewer.fire_wait - dt).max(0.0);

        if !firing || spewer.fire_wait > 0.0 {
            continue;
        }

        let Ok((parent_pos, parent_rot, parent_vel)) = parents.get(spewer.owner) else {
            continue;
        };

        spewer.fire_wait = if spewer.fire_rate > 0.0 {
            1.0 / spewer.fire_rate
        } else {
            0.5
        };

        let forward = Vec2::from_angle(parent_rot.radian);
        let spawn_pos = parent_pos.value + forward * 12.0;

        let inherited_vel = parent_vel.map(|v| v.value).unwrap_or(Vec2::ZERO);
        let velocity = inherited_vel + forward * spewer.speed;

        spawn_shrapnell(
            map,
            &mut commands,
            spawn_pos,
            velocity,
            spewer.shrapnel_mass,
        );
    }
}
