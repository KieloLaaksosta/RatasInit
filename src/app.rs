use crate::{
    assets::animation::SpriteAnimationPlugin,
    input::InputActionPlugin,
    maps::{ActiveMap, Map, SetMapMessage, set_map},
    objects::player::player_movement_system,
    physics::systems::PhysicsPlugin,
    rendering::RenderingPlugin,
    tracking::tracking::TrackingPlugin,
};
use bevy::prelude::*;

fn spawn_initial_map(mut writer: MessageWriter<SetMapMessage>, active_map: Res<ActiveMap>) {
    writer.write(SetMapMessage(active_map.current));
}

pub fn build() -> App {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (1280, 720).into(),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    );
    app.add_plugins(RenderingPlugin);
    app.add_plugins(SpriteAnimationPlugin);
    app.add_plugins(PhysicsPlugin);
    app.add_plugins(InputActionPlugin)
        .add_systems(Update, player_movement_system);
    app.add_plugins(TrackingPlugin);

    app.insert_resource(ActiveMap {
        current: Map::TestMap,
        entity: None,
    });

    app.add_message::<SetMapMessage>();
    app.add_systems(Startup, spawn_initial_map);
    app.add_systems(Update, set_map);

    app
}
