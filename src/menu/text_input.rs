use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use bevy::prelude::*;

use crate::text_renderer::{TextBuffer, TextSettings, spawn_text};

#[derive(Component)]
pub struct TextInput {
    pub value: String,
    pub max_chars: usize,
    pub display: Entity,
    pub focused: bool,
}

impl TextInput {
    pub fn new(display: Entity, max_chars: usize) -> Self {
        Self {
            value: String::with_capacity(max_chars),
            max_chars,
            display,
            focused: true,
        }
    }

    pub fn formatted(&self) -> String {
        let len = self.value.chars().count();
        let mut out = self.value.clone();
        out.extend(std::iter::repeat_n('_', self.max_chars.saturating_sub(len)));
        out
    }

    pub fn accepts_char(ch: char) -> bool {
        println!("{}", ch);
        ch.is_ascii_alphanumeric() || matches!(ch, 'ä' | 'ö' | 'Ä' | 'Ö' | '-')
    }
}

pub fn spawn_text_input(
    parent: Entity,
    commands: &mut Commands,
    settings: TextSettings,
    max_chars: usize,
) -> Entity {
    let display = spawn_text(parent, commands, "_".repeat(max_chars), settings);
    commands
        .entity(display)
        .insert(TextInput::new(display, max_chars));
    display
}

pub fn update_text_fields(
    mut inputs: Query<&mut TextInput>,
    mut buffers: Query<&mut TextBuffer>,
    keys: Res<ButtonInput<KeyCode>>,
    mut events: MessageReader<KeyboardInput>,
) {
    let mut typed_chars = Vec::new();
    for event in events.read() {
        if event.state != ButtonState::Pressed || event.repeat {
            continue;
        }
        if let Key::Character(text) = &event.logical_key {
            typed_chars.extend(text.chars());
        }
    }

    let backspace = keys.just_pressed(KeyCode::Backspace);

    for mut input in &mut inputs {
        if !input.focused {
            continue;
        }

        let mut changed = false;

        if backspace && input.value.pop().is_some() {
            changed = true;
        }

        for &ch in &typed_chars {
            let current_len = input.value.chars().count();
            if current_len >= input.max_chars {
                break;
            }
            if TextInput::accepts_char(ch) {
                let upper: String = ch.to_uppercase().collect();
                input.value.push_str(&upper);
                changed = true;
            }
        }

        if changed {
            if let Ok(mut buffer) = buffers.get_mut(input.display) {
                buffer.set_raw(input.formatted());
            }
        }
    }
}
