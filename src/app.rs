use bevy::prelude::*;

use crate::{input::InputActionPlugin, objects::player::player_movement_system, physics::systems::PhysicsPlugin, prediction::TrackingPlugin, rendering::RenderingPlugin};

pub fn build() -> App {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_plugins(RenderingPlugin);
    app.add_plugins(PhysicsPlugin);
    app.add_plugins(InputActionPlugin)
        .add_systems(Update, player_movement_system);
    app.add_plugins(TrackingPlugin);

    app
}