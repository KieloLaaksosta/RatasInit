use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Forward,
    Backward,
    Clockwise,
    CounterClockwise,

    PrimaryFire,

    Select,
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
                (Action::Select, vec![InputBinding::Key(KeyCode::Enter)]),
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
) {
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
            InputBinding::Key(key) => keys.pressed(key),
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
