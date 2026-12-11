use crate::assets::asset_paths::{ESINEET_PATH, asset_path};
use crate::assets::sprites::SpriteAtlas;
use crate::objects::planets::spawn_planet;
use crate::objects::player::spawn_player;
use crate::prediction::TrackingData;
use bevy::prelude::*;

pub struct RenderingPlugin;

const PREDICTION_DOT_SIZE: f32 = 4.0;
const PREDICTION_DOT_COLOR: Color = Color::srgb(0.1, 0.9, 0.2);

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, setup_sprite_atlas))
            .add_systems(Startup, spawn_player.after(setup_sprite_atlas))
            .add_systems(Startup, spawn_planet.after(setup_sprite_atlas))
            .add_systems(Update, draw_predicted_points);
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

fn draw_predicted_points(data: Res<TrackingData>, mut gizmos: Gizmos) {
    let dot_size = Vec2::splat(PREDICTION_DOT_SIZE);

    for (_entity, points) in &data.predicted_paths {
        for &point in points {
            gizmos.rect_2d(
                Isometry2d::from_translation(point),
                dot_size,
                PREDICTION_DOT_COLOR,
            );
        }
    }
}
