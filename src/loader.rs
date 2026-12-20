use crate::assets::animation::{SheetGrid, register_grid_sheet};
use crate::assets::asset_paths::{ESINEET_PATH, PLAYER_PATH, asset_path};
use crate::assets::sprites::{EsineetSprite, Sheet, SpriteBank, register_sheet};
use bevy::prelude::*;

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

    commands.insert_resource(bank);
}
