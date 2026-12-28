use bevy::prelude::*;

use crate::{
    input::{Action, ActionState},
    localization::Localisation,
    maps::MapState,
    menu::text_input::{TextInput, spawn_text_input},
    save::{self, Save},
    states::GameState,
    text_renderer::{TextBuffer, TextHorizontalAlign, TextSettings, TextVerticalAlign, spawn_text},
};

#[derive(Component)]
pub(super) struct MainMenu {
    selected: usize,
    page: usize,
    input: Entity,
    saves: Vec<SaveEntry>,
    status: Entity,
    save_items: Vec<Entity>,
    page_indicators: Vec<Entity>,
}

#[derive(Clone)]
struct SaveEntry {
    save: Save,
    timestamp: String,
    modified: std::time::SystemTime,
}

const MAX_ID_LEN: usize = 8;
const SAVE_SLOTS: usize = 4;
const HIGHLIGHT: [u8; 4] = [255, 255, 0, 255];

pub(super) fn load_mainmenu(commands: &mut Commands, root: Entity, localisation: &Localisation) {
    let layout = spawn_layout(commands, root);
    spawn_placeholder(commands, layout, localisation);
    let saves = list_saves();
    let input = spawn_id_input(commands, layout, localisation);
    let (save_items, page_indicators) = spawn_save_slots(commands, layout, &saves);
    let status = spawn_status(commands, layout);
    commands.entity(layout).insert(MainMenu {
        selected: 0,
        page: 0,
        input,
        saves,
        status,
        save_items,
        page_indicators,
    });
}

fn menu_text_settings() -> TextSettings {
    TextSettings {
        scale_doubles: 2,
        monospace: false,
        default_color: None,
        vertical_align: TextVerticalAlign::Centre,
        horizontal_align: TextHorizontalAlign::Left,
        max_line_width: None,
    }
}

fn spawn_layout(commands: &mut Commands, root: Entity) -> Entity {
    commands
        .spawn((
            ChildOf(root),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                padding: UiRect {
                    left: Val::Percent(4.0),
                    right: Val::Percent(4.0),
                    top: Val::Px(24.0),
                    bottom: Val::Percent(6.0),
                },
                row_gap: Val::Px(18.0),
                ..default()
            },
        ))
        .id()
}

fn spawn_placeholder(commands: &mut Commands, parent: Entity, localisation: &Localisation) {
    let text = spawn_text(
        parent,
        commands,
        localisation.get("mainmenu", "update_placeholder"),
        TextSettings::centered(2),
    );
    commands.entity(text).insert(Node {
        margin: UiRect::bottom(Val::Px(28.0)),
        ..default()
    });
}

fn spawn_save_slots(
    commands: &mut Commands,
    parent: Entity,
    saves: &[SaveEntry],
) -> (Vec<Entity>, Vec<Entity>) {
    let grid = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: Val::Percent(92.0),
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                grid_template_rows: RepeatedGridTrack::px(2, 52.0),
                height: Val::Px(118.0),
                column_gap: Val::Px(32.0),
                row_gap: Val::Px(14.0),
                ..default()
            },
        ))
        .id();

    let mut items = Vec::with_capacity(SAVE_SLOTS);
    for slot in 0..SAVE_SLOTS {
        let Some(save) = saves.get(slot) else {
            continue;
        };
        let label = save_slot_label(save);
        let mut settings = menu_text_settings();
        settings.scale_doubles += 1;
        if slot % 2 == 1 {
            settings.horizontal_align = TextHorizontalAlign::Right;
        }
        let text = spawn_text(grid, commands, label, settings);
        commands.entity(text).insert(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        });
        items.push(text);
    }
    let pages = spawn_page_indicators(commands, parent, saves.len().div_ceil(SAVE_SLOTS));
    (items, pages)
}

fn save_slot_label(save: &SaveEntry) -> String {
    format!("{} * {}", save.save.chosen_id, save.timestamp)
}

fn spawn_id_input(commands: &mut Commands, parent: Entity, localisation: &Localisation) -> Entity {
    let input_group = commands
        .spawn((
            ChildOf(parent),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                padding: UiRect::bottom(Val::Px(48.0)),
                ..default()
            },
        ))
        .id();

    spawn_text(
        input_group,
        commands,
        localisation.get("mainmenu", "enter_id"),
        TextSettings::centered(4),
    );

    let mut settings = TextSettings::centered(4);
    settings.monospace = true;
    settings.default_color = Some(HIGHLIGHT);
    let input = spawn_text_input(input_group, commands, settings, MAX_ID_LEN);
    input
}

fn spawn_page_indicators(
    commands: &mut Commands,
    parent: Entity,
    page_count: usize,
) -> Vec<Entity> {
    if page_count == 0 {
        return Vec::new();
    }
    let row = commands
        .spawn((
            ChildOf(parent),
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                ..default()
            },
        ))
        .id();
    (0..page_count)
        .map(|page| {
            let mut settings = menu_text_settings();
            if page == 0 {
                settings.default_color = Some(HIGHLIGHT);
            }
            spawn_text(
                row,
                commands,
                if page == 0 { "[X]" } else { "[ ]" },
                settings,
            )
        })
        .collect()
}

fn spawn_status(commands: &mut Commands, parent: Entity) -> Entity {
    spawn_text(parent, commands, "", menu_text_settings())
}

fn list_saves() -> Vec<SaveEntry> {
    let Ok(dir) = save::save_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut saves: Vec<_> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                return None;
            }
            let save = Save::load_path(&path).ok()?;
            let timestamp = entry
                .metadata()
                .ok()?
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_secs();
            Some(SaveEntry {
                save,
                timestamp: format_timestamp(timestamp),
                modified: entry.metadata().ok()?.modified().ok()?,
            })
        })
        .collect();
    saves.sort_by(|a, b| b.modified.cmp(&a.modified));
    saves
}

fn format_timestamp(timestamp: u64) -> String {
    let days = timestamp / 86_400;
    let year = 1970 + days / 365;
    let day_of_year = days % 365;
    let month = day_of_year / 30 + 1;
    let day = day_of_year % 30 + 1;
    let seconds = timestamp % 86_400;
    format!(
        "{:02}.{:02}.{:02} {:02}:{:02}",
        day,
        month,
        year % 100,
        seconds / 3600,
        seconds / 60 % 60
    )
}

pub(super) fn main_menu_system(
    mut commands: Commands,
    actions: Res<ActionState>,
    mut menus: Query<&mut MainMenu>,
    mut inputs: Query<&mut TextInput>,
    mut buffers: Query<&mut TextBuffer>,
    mut visibility: Query<&mut Visibility>,
    mut game_state: ResMut<NextState<GameState>>,
    mut map_state: ResMut<NextState<MapState>>,
    localisation: Res<Localisation>,
) {
    let Ok(mut menu) = menus.single_mut() else {
        return;
    };

    update_menu_selection(
        &mut menu,
        &actions,
        &mut inputs,
        &mut buffers,
        &mut visibility,
    );

    if !actions.is_just_pressed(Action::Select) {
        return;
    }

    if let Some(save) = choose_save(&menu, &inputs, &mut buffers, &localisation) {
        commands.insert_resource(save);
        game_state.set(GameState::InGame);
        map_state.set(MapState::TestMap);
    }
}

fn update_menu_selection(
    menu: &mut MainMenu,
    actions: &ActionState,
    inputs: &mut Query<&mut TextInput>,
    buffers: &mut Query<&mut TextBuffer>,
    visibility: &mut Query<&mut Visibility>,
) {
    let previous_selection = menu.selected;
    let previous_page = menu.page;
    navigate(menu, actions);
    if menu.selected != previous_selection {
        update_input_focus(menu, inputs);
        update_selection_colors(menu, buffers);
    }
    if menu.page != previous_page {
        update_save_slot_labels(menu, buffers);
        update_save_slot_visibility(menu, visibility);
        update_page_indicators(menu, buffers);
        update_selection_colors(menu, buffers);
    }
}

fn update_save_slot_visibility(menu: &MainMenu, visibility: &mut Query<&mut Visibility>) {
    let visible_count = visible_save_count(menu);
    for (slot, entity) in menu.save_items.iter().enumerate() {
        if let Ok(mut visibility) = visibility.get_mut(*entity) {
            *visibility = if slot < visible_count {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

fn navigate(menu: &mut MainMenu, actions: &ActionState) {
    let up = actions.is_just_pressed(Action::MenuUp);
    let down = actions.is_just_pressed(Action::MenuDown);
    let left = actions.is_just_pressed(Action::MenuLeft);
    let right = actions.is_just_pressed(Action::MenuRight);

    if menu.selected == 0 {
        if down && !menu.saves.is_empty() {
            menu.selected = 1;
        }
        return;
    }

    let slot = menu.selected - 1;
    let visible = visible_save_count(menu);
    if visible == 0 {
        menu.selected = 0;
        return;
    }

    if up && slot < 2 {
        menu.selected = 0;
    } else if up {
        menu.selected -= 2;
    } else if down && slot < 2 && slot + 2 < visible {
        menu.selected += 2;
    } else if down && slot + 2 >= visible {
        menu.selected = 0;
    } else if left && slot % 2 == 1 {
        menu.selected -= 1;
    } else if right && slot % 2 == 0 && slot + 1 < visible {
        menu.selected += 1;
    } else if right && slot % 2 == 1 && menu.page + 1 < page_count(menu) {
        change_page(menu, menu.page + 1, slot);
    } else if left && slot % 2 == 0 && menu.page > 0 {
        change_page(menu, menu.page - 1, slot);
    }
}

fn page_count(menu: &MainMenu) -> usize {
    menu.saves.len().div_ceil(SAVE_SLOTS)
}

fn visible_save_count(menu: &MainMenu) -> usize {
    menu.saves
        .len()
        .saturating_sub(menu.page * SAVE_SLOTS)
        .min(SAVE_SLOTS)
}

fn change_page(menu: &mut MainMenu, page: usize, preferred_slot: usize) {
    menu.page = page;
    let slot = preferred_slot.min(visible_save_count(menu).saturating_sub(1));
    menu.selected = slot + 1;
}

fn update_input_focus(menu: &MainMenu, inputs: &mut Query<&mut TextInput>) {
    if let Ok(mut input) = inputs.get_mut(menu.input) {
        input.focused = menu.selected == 0;
    }
}

fn update_save_slot_labels(menu: &MainMenu, buffers: &mut Query<&mut TextBuffer>) {
    for slot in 0..menu.save_items.len() {
        let absolute = menu.page * SAVE_SLOTS + slot;
        let Some(save) = menu.saves.get(absolute) else {
            continue;
        };
        if let Ok(mut buffer) = buffers.get_mut(menu.save_items[slot]) {
            buffer.set_raw(save_slot_label(save));
        }
    }
}

fn update_selection_colors(menu: &MainMenu, buffers: &mut Query<&mut TextBuffer>) {
    for (slot, entity) in menu.save_items.iter().enumerate() {
        if let Ok(mut buffer) = buffers.get_mut(*entity) {
            let visible = menu.page * SAVE_SLOTS + slot < menu.saves.len();
            buffer.settings.default_color =
                (visible && menu.selected == slot + 1).then_some(HIGHLIGHT);
            buffer.dirty = true;
        }
    }
    if let Ok(mut buffer) = buffers.get_mut(menu.input) {
        buffer.settings.default_color = (menu.selected == 0).then_some(HIGHLIGHT);
        buffer.dirty = true;
    }
}

fn update_page_indicators(menu: &MainMenu, buffers: &mut Query<&mut TextBuffer>) {
    for (page, entity) in menu.page_indicators.iter().enumerate() {
        if let Ok(mut buffer) = buffers.get_mut(*entity) {
            buffer.set_raw(if page == menu.page { "[X]" } else { "[ ]" });
            buffer.settings.default_color = (page == menu.page).then_some(HIGHLIGHT);
            buffer.dirty = true;
        }
    }
}

fn choose_save(
    menu: &MainMenu,
    inputs: &Query<&mut TextInput>,
    buffers: &mut Query<&mut TextBuffer>,
    localisation: &Localisation,
) -> Option<Save> {
    if menu.selected > 0 {
        let save = menu
            .saves
            .get(menu.page * SAVE_SLOTS + menu.selected - 1)
            .map(|entry| entry.save.clone());
        if save.is_none() {
            set_status(
                buffers,
                menu.status,
                localisation.get("mainmenu", "empty_save_slot"),
            );
        }
        return save;
    }

    let id = inputs.get(menu.input).ok()?.value.trim().to_string();
    if id.is_empty() {
        return None;
    }
    match Save::load_id(&id) {
        Ok(save) => Some(save),
        Err(save::SaveError::NotFound(_)) => create_save(&id, buffers, menu.status, localisation),
        Err(_) => {
            set_status(
                buffers,
                menu.status,
                localisation.get("mainmenu", "save_error"),
            );
            None
        }
    }
}

fn create_save(
    id: &str,
    buffers: &mut Query<&mut TextBuffer>,
    status: Entity,
    localisation: &Localisation,
) -> Option<Save> {
    let file_name = match save::unique_file_name(id) {
        Ok(file_name) => file_name,
        Err(_) => {
            set_status(buffers, status, localisation.get("mainmenu", "save_error"));
            return None;
        }
    };
    let save = Save {
        file_name,
        chosen_id: id.to_string(),
    };
    if save.clone().save().is_err() {
        set_status(buffers, status, localisation.get("mainmenu", "save_error"));
        return None;
    }
    Some(save)
}

fn set_status(buffers: &mut Query<&mut TextBuffer>, entity: Entity, text: impl Into<String>) {
    if let Ok(mut buffer) = buffers.get_mut(entity) {
        buffer.set_raw(text);
    }
}
