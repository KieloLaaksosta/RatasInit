use crate::{
    assets::animation::SpriteAnimationPlugin,
    gameplay::GameplayPlugin,
    input::InputActionPlugin,
    maps::{ActiveMap, Map, SetMapMessage, set_map, unload_map},
    physics::PhysicsPlugin,
    rendering::RenderingPlugin,
    states::{GameState, add_sets},
    text_renderer::TextRenderPluging,
    tracking::TrackingPlugin,
    ui::MenuPlugin,
};
use bevy::prelude::*;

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

    add_sets(&mut app);

    app.add_plugins(MenuPlugin);
    app.add_plugins(RenderingPlugin);
    app.add_plugins(SpriteAnimationPlugin);
    app.add_plugins(TextRenderPluging);

    app.add_plugins(PhysicsPlugin);
    app.add_plugins(InputActionPlugin);
    app.add_plugins(GameplayPlugin);
    app.add_plugins(TrackingPlugin);

    app.insert_resource(ActiveMap {
        current: Map::TestMap,
        entity: None,
    });

    app.add_message::<SetMapMessage>();
    app.add_systems(Update, set_map);
    app.add_systems(OnExit(GameState::InGame), unload_map);

    app
}
