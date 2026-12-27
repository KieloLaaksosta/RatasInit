use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameplayUpdateSet;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameplayFixedSet;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    None,
    Menu,
    InGame,
}

pub fn add_sets(app: &mut App) {
    app.init_state::<GameState>()
        .configure_sets(
            Update,
            GameplayUpdateSet.run_if(in_state(GameState::InGame)),
        )
        .configure_sets(
            FixedUpdate,
            GameplayFixedSet.run_if(in_state(GameState::InGame)),
        );
}
