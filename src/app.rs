use crate::{
    assets::animation::SpriteAnimationPlugin,
    gameplay::GameplayPlugin,
    input::InputActionPlugin,
    localization::LocalisationPlugin,
    maps::{ActiveMap, MapState, load_map, unload_map},
    menu::{MenuPlugin, MenuState},
    physics::PhysicsPlugin,
    rendering::RenderingPlugin,
    states::{GameState, add_sets},
    text_renderer::TextRenderPluging,
    tracking::TrackingPlugin,
};
use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode};

pub fn build() -> App {
    let mut app = App::new();

    configure_plugins(&mut app);
    add_sets(&mut app);
    configure_maps(&mut app);

    app.add_systems(PostStartup, finished);

    app
}

fn finished(
    mut next_game_state: ResMut<NextState<GameState>>,
    mut next_menu_state: ResMut<NextState<MenuState>>,
) {
    next_game_state.set(GameState::Menu);
    next_menu_state.set(MenuState::MainMenu);
}

fn configure_plugins(app: &mut App) {
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
        MenuPlugin,
        RenderingPlugin,
        SpriteAnimationPlugin,
        TextRenderPluging,
        LocalisationPlugin,
        PhysicsPlugin,
        InputActionPlugin,
        GameplayPlugin,
        TrackingPlugin,
    ));
}

fn configure_maps(app: &mut App) {
    app.insert_resource(ActiveMap {
        current: MapState::TestMap,
        entity: None,
    })
    .add_sub_state::<MapState>()
    .add_systems(OnEnter(MapState::TestMap), load_map)
    .add_systems(OnExit(GameState::InGame), unload_map);
}
