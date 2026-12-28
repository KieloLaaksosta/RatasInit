use crate::assets::sprites::{Sheet, SpriteBank};
use crate::gameplay::despawning::DestroyOnCollision;
use crate::physics::components::{
    CircCollider, GravitySource, Mass, NewtonianPhysicsBundle, Position, Velocity,
};
use bevy::prelude::*;

const G0_MU_PER_LEVEL: f32 = 0.1;
const G0_MASS: f32 = 10.0;
const G0_RADIUS: f32 = 0.1;
const G0_GRAVITY_DELAY: f32 = 0.6;
const G0_DECAY_TIME: f32 = 3.0;
const G0_FIRST_LEVEL_DURATION: f32 = 2.0;

pub(super) fn spawn_g0(
    map: Entity,
    commands: &mut Commands,
    bank: &SpriteBank,
    position: Vec2,
    velocity: Vec2,
    level: usize,
) {
    let entry = bank.entry(Sheet::G0);
    commands.spawn((
        ChildOf(map),
        Sprite {
            image: entry.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: entry.layout.clone(),
                index: level,
            }),
            ..default()
        },
        CircCollider { radius: G0_RADIUS },
        GravitySource {
            mu: G0_MU_PER_LEVEL * (level + 1) as f32,
        },
        G0Projectile {
            initial_mu: G0_MU_PER_LEVEL * (level + 1) as f32,
            age: 0.0,
            initial_level: level,
        },
        NewtonianPhysicsBundle {
            position: Position { value: position },
            velocity: Velocity { value: velocity },
            mass: Mass::new(G0_MASS),
            ..default()
        },
        Transform::default(),
    ));
}

#[derive(Component)]
pub struct G0Projectile {
    initial_mu: f32,
    age: f32,
    initial_level: usize,
}

pub fn update_g0_projectiles(
    time: Res<Time>,
    mut projectiles: Query<(
        Entity,
        &mut G0Projectile,
        &mut GravitySource,
        &mut Sprite,
        &mut Transform,
    )>,
    mut commands: Commands,
) {
    for (entity, mut projectile, mut gravity, mut sprite, mut transform) in &mut projectiles {
        projectile.age += time.delta_secs();
        let active_age = (projectile.age - G0_GRAVITY_DELAY).max(0.0);
        let strength = if projectile.age < G0_GRAVITY_DELAY {
            0.0
        } else {
            (1.0 - active_age / (G0_DECAY_TIME - G0_GRAVITY_DELAY).max(f32::EPSILON))
                .clamp(0.0, 1.0)
        };
        let level_decay_time = (G0_DECAY_TIME - G0_FIRST_LEVEL_DURATION).max(f32::EPSILON);
        let decay_progress =
            ((projectile.age - G0_FIRST_LEVEL_DURATION) / level_decay_time).clamp(0.0, 1.0);
        let levels_to_drop = (decay_progress * (projectile.initial_level + 1) as f32)
            .floor()
            .min(projectile.initial_level as f32) as usize;
        let level = projectile.initial_level.saturating_sub(levels_to_drop);
        sprite.texture_atlas.as_mut().unwrap().index = level;
        transform.rotation *= Quat::from_rotation_z(time.delta_secs() * 2.0);
        if projectile.age >= G0_DECAY_TIME {
            commands.entity(entity).despawn();
        }
        gravity.mu = projectile.initial_mu * strength;
    }
}

pub fn destroy_g0_on_collision(
    mut collisions: MessageReader<crate::physics::collisions::CollisionPair>,
    projectiles: Query<(), With<G0Projectile>>,
    protected: Query<(), With<DestroyOnCollision>>,
    mut commands: Commands,
) {
    for collision in collisions.read() {
        for (candidate, other) in [(collision.a, collision.b), (collision.b, collision.a)] {
            if projectiles.get(candidate).is_ok() && protected.get(other).is_err() {
                commands.entity(candidate).despawn();
            }
        }
    }
}
