use bevy::prelude::*;

use crate::{input::{Action, ActionState}, maps::{Map, SetMapMessage}, states::GameState};

pub(super)
fn main_menu_system(
    actions: Res<ActionState>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut set_map_writer: MessageWriter<SetMapMessage>,
) {
    if actions.is_just_pressed(Action::Select) {
        set_map_writer.write(SetMapMessage(Map::TestMap));
        next_game_state.set(GameState::InGame);
    }
}
