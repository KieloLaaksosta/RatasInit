use bevy::prelude::*;
use crate::assets::asset_paths::{asset_path, ESINEET_PATH};
use crate::assets::sprites::{SpriteAtlas};
use crate::objects::planets::{spawn_planet};
use crate::objects::player::{spawn_player};

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, setup_sprite_atlas))
            .add_systems(Startup, spawn_player.after(setup_sprite_atlas))
            .add_systems(Startup, spawn_planet.after(setup_sprite_atlas));
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_sprite_atlas(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let image: Handle<Image> = asset_server.load(asset_path(ESINEET_PATH));
    let sheet_size = UVec2::new(160, 153);
    let atlas = SpriteAtlas::new(image, sheet_size, &mut layouts);

    commands.insert_resource(atlas);
}
