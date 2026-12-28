use crate::assets::animation::{AnimClip, SheetGrid, register_grid_sheet};
use crate::assets::asset_paths::{ESINEET_PATH, FONT_PATH, G0_PATH, PLAYER_PATH};
use crate::assets::sprites::{EsineetSprite, Sheet, SpriteBank, register_sheet};
use crate::text_renderer::GlyphAtlas;
use bevy::prelude::*;

pub struct PlayerSheet;

impl PlayerSheet {
    pub const SHEET: Sheet = Sheet::PlayerShip;
    pub const PATH: &str = PLAYER_PATH;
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

pub struct G0Sheet;

impl G0Sheet {
    pub const SHEET: Sheet = Sheet::G0;
    pub const PATH: &str = G0_PATH;
    pub const GRID: SheetGrid = SheetGrid {
        tile_size: UVec2::new(12, 12),
        columns: 3,
        rows: 2,
    };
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
        ESINEET_PATH,
        UVec2::new(160, 153),
    );

    register_grid_sheet(
        &mut bank,
        PlayerSheet::SHEET,
        &asset_server,
        &mut layouts,
        PlayerSheet::PATH,
        PlayerSheet::GRID,
    );

    register_grid_sheet(
        &mut bank,
        G0Sheet::SHEET,
        &asset_server,
        &mut layouts,
        G0Sheet::PATH,
        G0Sheet::GRID,
    );

    let font_texture = asset_server.load(FONT_PATH);
    let glyph_atlas = GlyphAtlas::setup(font_texture, &mut layouts);

    commands.insert_resource(bank);
    commands.insert_resource(glyph_atlas);
}
