use bevy::ecs::bundle::Bundle;
use bevy::ecs::component::Component;
use bevy::math::Vec2;

#[derive(Bundle, Default)]
pub struct NewtonianPhysicsBundle {
    pub position: Position,
    pub velocity: Velocity,
    pub force: Force,
    pub grav_force: GravitationalAcceleration,
    pub mass: Mass,
}

#[derive(Bundle, Default)]
pub struct RotationBundle {
    pub position: Rotation,
    pub velocity: AngularVelocity,
    pub torque: Torque,
    pub intertia: Inertia,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Position {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Velocity {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Force {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy)]
pub struct GravitationalAcceleration {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Mass {
    inv_mass: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Rotation {
    pub radian: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct AngularVelocity {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Inertia {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Torque {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct GravitySource {
    pub mu: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct Tracked;

#[derive(Component, Default, Clone, Copy)]
pub struct CircCollider {
    pub radius: f32,
}

#[derive(Component, Default, Clone, Copy)]
pub struct RectCollider {
    pub half_size: Vec2,
}

#[derive(Component, Clone, Copy)]
pub struct ParticleLayer;

impl Mass {
    pub fn new(mass: f32) -> Self {
        let inv_mass = if mass > 0.0 && mass.is_finite() {
            1.0 / mass
        } else {
            0.0
        };
        Self { inv_mass }
    }

    #[allow(dead_code)]
    pub const fn from_inv_mass(inv_mass: f32) -> Self {
        Self { inv_mass }
    }

    pub const fn inv_mass(&self) -> f32 {
        self.inv_mass
    }

    #[allow(dead_code)]
    pub fn mass(&self) -> f32 {
        if self.inv_mass == 0.0 {
            f32::INFINITY
        } else {
            1.0 / self.inv_mass
        }
    }

    pub const fn is_infinite(&self) -> bool {
        self.inv_mass == 0.0
    }
}
