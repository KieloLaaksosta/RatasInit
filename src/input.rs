use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

use crate::menu::TextInput;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Forward,
    Backward,
    Clockwise,
    CounterClockwise,

    PrimaryFire,
    SecondaryFire,

    Select,
    MenuUp,
    MenuDown,
    MenuLeft,
    MenuRight,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum AxisDirection {
    #[allow(dead_code)]
    Positive,
    #[allow(dead_code)]
    Negative,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScrollDir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputBinding {
    Key(KeyCode),
    #[allow(dead_code)]
    MouseButton(MouseButton),
    #[allow(dead_code)]
    Scroll(ScrollDir),
    #[allow(dead_code)]
    GamepadButton(GamepadButton),
    #[allow(dead_code)]
    GamepadAxisThreshold {
        axis: GamepadAxis,
        dir: AxisDirection,
    },
}

#[derive(Resource)]
pub struct KeyBindings {
    pub map: HashMap<Action, Vec<InputBinding>>,
    pub stick_threshold: f32,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            map: HashMap::from([
                (Action::Forward, vec![InputBinding::Key(KeyCode::KeyW)]),
                (Action::Backward, vec![InputBinding::Key(KeyCode::KeyS)]),
                (Action::Clockwise, vec![InputBinding::Key(KeyCode::KeyD)]),
                (
                    Action::CounterClockwise,
                    vec![InputBinding::Key(KeyCode::KeyA)],
                ),
                (
                    Action::PrimaryFire,
                    vec![InputBinding::Key(KeyCode::ShiftLeft)],
                ),
                (
                    Action::SecondaryFire,
                    vec![InputBinding::Key(KeyCode::Space)],
                ),
                (Action::Select, vec![InputBinding::Key(KeyCode::Enter)]),
                (
                    Action::MenuUp,
                    vec![
                        InputBinding::Key(KeyCode::ArrowUp),
                        InputBinding::Key(KeyCode::KeyW),
                    ],
                ),
                (
                    Action::MenuDown,
                    vec![
                        InputBinding::Key(KeyCode::ArrowDown),
                        InputBinding::Key(KeyCode::KeyS),
                    ],
                ),
                (
                    Action::MenuLeft,
                    vec![
                        InputBinding::Key(KeyCode::ArrowLeft),
                        InputBinding::Key(KeyCode::KeyA),
                    ],
                ),
                (
                    Action::MenuRight,
                    vec![
                        InputBinding::Key(KeyCode::ArrowRight),
                        InputBinding::Key(KeyCode::KeyD),
                    ],
                ),
            ]),
            stick_threshold: 0.3,
        }
    }
}

#[derive(Resource, Default)]
pub struct ActionState {
    pub pressed: HashSet<Action>,
    pub just_pressed: HashSet<Action>,
    pub just_released: HashSet<Action>,
}

impl ActionState {
    pub fn is_pressed(&self, action: Action) -> bool {
        self.pressed.contains(&action)
    }

    pub fn is_just_pressed(&self, action: Action) -> bool {
        self.just_pressed.contains(&action)
    }

    #[allow(dead_code)]
    pub fn is_just_released(&self, action: Action) -> bool {
        self.just_released.contains(&action)
    }
}

pub struct InputActionPlugin;

impl Plugin for InputActionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyBindings>()
            .init_resource::<ActionState>()
            .add_systems(PreUpdate, update_action_state);
    }
}

fn update_action_state(
    bindings: Res<KeyBindings>,
    mut state: ResMut<ActionState>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut scroll_events: MessageReader<MouseWheel>,
    gamepads: Query<&Gamepad>,
    text_inputs: Query<&TextInput>,
) {
    let text_input_focused = text_inputs.iter().any(|input| input.focused);
    let mut active_scroll = HashSet::new();
    for event in scroll_events.read() {
        let _unit: MouseScrollUnit = event.unit;
        if event.y > 0.0 {
            active_scroll.insert(ScrollDir::Up);
        } else if event.y < 0.0 {
            active_scroll.insert(ScrollDir::Down);
        }
        if event.x > 0.0 {
            active_scroll.insert(ScrollDir::Right);
        } else if event.x < 0.0 {
            active_scroll.insert(ScrollDir::Left);
        }
    }

    let mut next_pressed = HashSet::new();

    for (&action, action_bindings) in &bindings.map {
        let is_active = action_bindings.iter().any(|binding| match *binding {
            InputBinding::Key(key) => {
                (!(text_input_focused && is_menu_action(action) && is_text_entry_key(key)))
                    && keys.pressed(key)
            }
            InputBinding::MouseButton(btn) => mouse_buttons.pressed(btn),
            InputBinding::Scroll(dir) => active_scroll.contains(&dir),
            InputBinding::GamepadButton(btn) => gamepads.iter().any(|gp| gp.pressed(btn)),
            InputBinding::GamepadAxisThreshold { axis, dir } => gamepads.iter().any(|gp| {
                let Some(val) = gp.get(axis) else {
                    return false;
                };
                match dir {
                    AxisDirection::Positive => val >= bindings.stick_threshold,
                    AxisDirection::Negative => val <= -bindings.stick_threshold,
                }
            }),
        });

        if is_active {
            next_pressed.insert(action);
        }
    }

    state.just_pressed = next_pressed.difference(&state.pressed).copied().collect();
    state.just_released = state.pressed.difference(&next_pressed).copied().collect();
    state.pressed = next_pressed;
}

fn is_menu_action(action: Action) -> bool {
    matches!(
        action,
        Action::MenuUp | Action::MenuDown | Action::MenuLeft | Action::MenuRight
    )
}

fn is_text_entry_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::KeyA
            | KeyCode::KeyB
            | KeyCode::KeyC
            | KeyCode::KeyD
            | KeyCode::KeyE
            | KeyCode::KeyF
            | KeyCode::KeyG
            | KeyCode::KeyH
            | KeyCode::KeyI
            | KeyCode::KeyJ
            | KeyCode::KeyK
            | KeyCode::KeyL
            | KeyCode::KeyM
            | KeyCode::KeyN
            | KeyCode::KeyO
            | KeyCode::KeyP
            | KeyCode::KeyQ
            | KeyCode::KeyR
            | KeyCode::KeyS
            | KeyCode::KeyT
            | KeyCode::KeyU
            | KeyCode::KeyV
            | KeyCode::KeyW
            | KeyCode::KeyX
            | KeyCode::KeyY
            | KeyCode::KeyZ
            | KeyCode::Digit0
            | KeyCode::Digit1
            | KeyCode::Digit2
            | KeyCode::Digit3
            | KeyCode::Digit4
            | KeyCode::Digit5
            | KeyCode::Digit6
            | KeyCode::Digit7
            | KeyCode::Digit8
            | KeyCode::Digit9
            | KeyCode::Minus
            | KeyCode::Semicolon
            | KeyCode::Quote
    )
}
