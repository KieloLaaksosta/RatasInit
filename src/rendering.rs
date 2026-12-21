use crate::loader::load_all;
use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

pub struct RenderingPlugin;

pub const VIEWPORT_WIDTH: f32 = 320.0;
pub const VIEWPORT_HEIGHT: f32 = 180.0;

pub const WORLD_LAYER: RenderLayers = RenderLayers::layer(0);

#[derive(Component)]
pub struct MainCamera;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, load_all).chain());
    }
}

fn setup_camera(mut commands: Commands) {
    let mut projection = OrthographicProjection::default_2d();
    projection.scaling_mode = ScalingMode::AutoMin {
        min_width: VIEWPORT_WIDTH,
        min_height: VIEWPORT_HEIGHT,
    };

    commands.spawn((
        Camera2d,
        Tonemapping::AgX,
        Projection::Orthographic(projection),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        WORLD_LAYER,
        MainCamera,
    ));
}
