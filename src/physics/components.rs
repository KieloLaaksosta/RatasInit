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

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Velocity {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Force {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct GravitationalAcceleration {
    pub value: Vec2,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Mass {
    inv_mass: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    pub radian: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct AngularVelocity {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Inertia {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Torque {
    pub value: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct GravitySource {
    pub mu: f32,
}

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct Tracked;

#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
pub struct CircCollider {
    pub radius: f32
}

impl Mass {
    pub fn new(mass: f32) -> Self {
        let inv_mass = if mass > 0.0 && mass.is_finite() {
            1.0 / mass
        } else {
            0.0
        };
        Self { inv_mass }
    }

    pub const fn from_inv_mass(inv_mass: f32) -> Self {
        Self { inv_mass }
    }

    pub const fn inv_mass(&self) -> f32 {
        self.inv_mass
    }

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