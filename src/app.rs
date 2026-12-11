use bevy::prelude::*;

use crate::rendering::RenderingPlugin;

pub fn build() -> App {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()));
    app.add_plugins(RenderingPlugin);

    app
}