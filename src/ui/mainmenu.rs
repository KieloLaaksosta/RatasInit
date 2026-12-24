use bevy::prelude::*;

use crate::{
    input::{Action, ActionState},
    maps::{Map, SetMapMessage},
    states::GameState,
    text_renderer::{spawn_text, TextBufferSettings},
};

#[derive(Component)]
struct MainMenuRoot;

pub(super) fn load_mainmenu(mut commands: Commands, root: Entity) {
    let root = commands
        .spawn((
            MainMenuRoot,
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

    spawn_text(
        root,
        &mut commands,
        "{c=#FFD166}HELLOWORLD!{/}\nPRESS ENTER",
        TextBufferSettings::centered(2),
    );
}

pub(super) fn main_menu_system(
    actions: Res<ActionState>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut set_map_writer: MessageWriter<SetMapMessage>,
) {
    if actions.is_just_pressed(Action::Select) {
        set_map_writer.write(SetMapMessage(Map::TestMap));
        next_game_state.set(GameState::InGame);
    }
}
