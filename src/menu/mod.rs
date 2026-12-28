use bevy::prelude::*;

use self::mainmenu::load_mainmenu;
use crate::localization::Localisation;
use crate::states::GameState;

mod mainmenu;
mod text_input;

pub(crate) use text_input::TextInput;

#[derive(SubStates, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
#[source(GameState = GameState::Menu)]
pub enum MenuState {
    #[default]
    MainMenu,
}

#[derive(Resource)]
struct ActiveMenuRoot(Entity);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<MenuState>()
            .add_systems(Startup, init_menu_root)
            .add_systems(OnExit(GameState::Menu), close_menu)
            .add_systems(OnEnter(MenuState::MainMenu), spawn_main_menu)
            .add_systems(
                Update,
                mainmenu::main_menu_system.run_if(in_state(MenuState::MainMenu)),
            )
            .add_systems(
                Update,
                text_input::update_text_fields.run_if(in_state(GameState::Menu)),
            );
    }
}

fn init_menu_root(mut commands: Commands) {
    let root = commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },))
        .id();

    commands.insert_resource(ActiveMenuRoot(root));
}

fn close_menu(mut commands: Commands, active_root: Res<ActiveMenuRoot>) {
    clear_menu(&mut commands, active_root.0);
}

fn clear_menu(commands: &mut Commands, root: Entity) {
    commands.entity(root).despawn_children();
}

fn spawn_main_menu(
    mut commands: Commands,
    active_root: Res<ActiveMenuRoot>,
    localisation: Res<Localisation>,
) {
    let root = active_root.0;
    clear_menu(&mut commands, root);
    load_mainmenu(&mut commands, root, &localisation);
}
