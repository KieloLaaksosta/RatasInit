use bevy::prelude::*;

use self::mainmenu::main_menu_system;
use crate::input::ActionState;
use crate::maps::SetMapMessage;
use crate::states::GameState;

mod mainmenu;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum MenuState {
    #[default]
    MainMenu,
    None,
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .add_systems(OnEnter(GameState::Menu), enter_main_menu)
            .add_systems(OnEnter(GameState::InGame), exit_menu)
            .add_systems(Update, run_active_menu.run_if(in_state(GameState::Menu)));
    }
}

fn enter_main_menu(mut next_menu: ResMut<NextState<MenuState>>) {
    next_menu.set(MenuState::MainMenu);
}

fn exit_menu(mut next_menu: ResMut<NextState<MenuState>>) {
    next_menu.set(MenuState::None);
}

fn run_active_menu(
    menu_state: Res<State<MenuState>>,
    actions: Res<ActionState>,
    next_game_state: ResMut<NextState<GameState>>,
    set_map_writer: MessageWriter<SetMapMessage>,
) {
    match menu_state.get() {
        MenuState::MainMenu => main_menu_system(actions, next_game_state, set_map_writer),
        MenuState::None => {}
    }
}
