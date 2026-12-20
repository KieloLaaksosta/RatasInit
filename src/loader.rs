use crate::assets::animation::{AnimClip, SheetGrid, register_grid_sheet};
use crate::assets::asset_paths::{ESINEET_PATH, PLAYER_PATH, asset_path};
use crate::assets::sprites::{EsineetSprite, Sheet, SpriteBank, register_sheet};
use bevy::prelude::*;

pub struct PlayerSheet;

impl PlayerSheet {
    pub const SHEET: Sheet = Sheet::PlayerShip;
    pub const PATH: &[&str] = PLAYER_PATH;
    pub const GRID: SheetGrid = SheetGrid {
        tile_size: UVec2::new(16, 23),
        columns: 4,
        rows: 3,
    };

    pub const ANCHOR: Vec2 = Vec2::new(0.0, -3.5 / 23.0);

    pub const IDLE: AnimClip = Self::GRID.clip_from_row(0, 0, 1);
    pub const ACCELERATE_START: AnimClip = Self::GRID.clip_from_row(0, 0, 4);
    pub const ACCELERATE: AnimClip = Self::GRID.clip_from_row(1, 0, 4);
    pub const ACCELERATE_END: AnimClip = Self::GRID.clip_from_row(2, 0, 4);
}

pub fn load_all(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut bank = SpriteBank::default();

    register_sheet::<EsineetSprite>(
        &mut bank,
        &asset_server,
        &mut layouts,
        asset_path(ESINEET_PATH).to_string_lossy(),
        UVec2::new(160, 153),
    );

    register_grid_sheet(
        &mut bank,
        PlayerSheet::SHEET,
        &asset_server,
        &mut layouts,
        asset_path(PlayerSheet::PATH).to_string_lossy(),
        PlayerSheet::GRID,
    );

    commands.insert_resource(bank);
}
