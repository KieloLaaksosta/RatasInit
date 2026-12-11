use bevy::prelude::*;

use crate::{physics::systems::PhysicsPlugin, rendering::RenderingPlugin};

pub fn build() -> App {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_plugins(RenderingPlugin);
    app.add_plugins(PhysicsPlugin);

    app
}