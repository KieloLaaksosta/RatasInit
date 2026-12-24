use bevy::prelude::*;

use self::mainmenu::{load_mainmenu, main_menu_system};
use crate::input::ActionState;
use crate::maps::SetMapMessage;
use crate::states::GameState;

mod mainmenu;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum MenuState {
    #[default]
    None,
    MainMenu,
}

#[derive(Component)]
pub struct MenuRoot;

#[derive(Resource, Default)]
struct ActiveMenuRoot(Option<Entity>);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .init_resource::<ActiveMenuRoot>()
            .add_systems(OnEnter(GameState::Menu), open_main_menu)
            .add_systems(OnExit(GameState::Menu), close_all_menus)
            .add_systems(OnEnter(MenuState::MainMenu), spawn_main_menu)
            .add_systems(OnExit(MenuState::MainMenu), despawn_active_menu)
            .add_systems(Update, run_active_menu.run_if(in_state(GameState::Menu)));
    }
}

fn open_main_menu(mut next_menu: ResMut<NextState<MenuState>>) {
    next_menu.set(MenuState::MainMenu);
}

fn close_all_menus(
    mut commands: Commands,
    mut active_root: ResMut<ActiveMenuRoot>,
    mut next_menu: ResMut<NextState<MenuState>>,
) {
    despawn_menu_entities(&mut commands, &mut active_root);
    next_menu.set(MenuState::None);
}

fn spawn_main_menu(mut commands: Commands, mut active_root: ResMut<ActiveMenuRoot>) {
    despawn_menu_entities(&mut commands, &mut active_root);

    let root = commands
        .spawn((
            MenuRoot,
            Name::new("MenuRoot"),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .id();

    active_root.0 = Some(root);

    load_mainmenu(commands, root);
}

fn despawn_active_menu(mut commands: Commands, mut active_root: ResMut<ActiveMenuRoot>) {
    despawn_menu_entities(&mut commands, &mut active_root);
}

fn despawn_menu_entities(commands: &mut Commands, active_root: &mut ResMut<ActiveMenuRoot>) {
    if let Some(entity) = active_root.0.take() {
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            entity_commands.despawn();
        }
    }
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
