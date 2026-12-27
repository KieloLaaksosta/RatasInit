use bevy::prelude::*;

use crate::{
    input::{Action, ActionState},
    maps::MapState,
    menu::text_input::spawn_text_input,
    states::GameState,
    text_renderer::{TextBufferSettings, spawn_text},
};

const MAX_ID_LEN: usize = 8;

pub(super) fn load_mainmenu(commands: &mut Commands, root: Entity) {
    let input_root = commands
        .spawn((
            ChildOf(root),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();

    let mut settings = TextBufferSettings::centered(4);
    settings.monospace = true;

    spawn_text_input(input_root, commands, settings, MAX_ID_LEN);
}

pub(super) fn main_menu_system(
    actions: Res<ActionState>,
    mut game_state: ResMut<NextState<GameState>>,
    mut map_state: ResMut<NextState<MapState>>,
) {
    if actions.is_just_pressed(Action::Select) {
        game_state.set(GameState::InGame);
        map_state.set(MapState::TestMap);
    }
}
