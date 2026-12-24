use crate::loader::load_all;
use crate::objects::player::PlayerController;
use crate::postprocess;
use crate::states::GameState;
use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

pub struct RenderingPlugin;

pub const VIEWPORT_WIDTH: f32 = 320.0;
pub const VIEWPORT_HEIGHT: f32 = 180.0;
pub const DEFAULT_CAMERA_POS: Vec2 = Vec2::ZERO;

pub const WORLD_LAYER: RenderLayers = RenderLayers::layer(0);

#[derive(Component)]
pub struct MainCamera;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        postprocess::add_plugins(app);
        crate::maps::add_boundary_overlay_plugin(app);

        app.add_systems(Startup, (setup_camera, load_all).chain())
            .add_systems(OnEnter(GameState::Menu), reset_camera_for_menu)
            .add_systems(
                PostUpdate,
                camera_follow_player
                    .before(TransformSystems::Propagate)
                    .run_if(in_state(GameState::InGame)),
            );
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
        postprocess::CrtPostProcess::default(),
        crate::maps::MapBoundaryOverlay::default(),
        WORLD_LAYER,
        MainCamera,
    ));
}

fn camera_follow_player(
    mut camera_query: Query<&mut Transform, With<MainCamera>>,
    player_query: Query<&Transform, (With<PlayerController>, Without<MainCamera>)>,
) {
    let Ok(mut camera_transform) = camera_query.single_mut() else {
        return;
    };

    let target = player_query
        .single()
        .map(|t| t.translation.truncate())
        .unwrap_or(DEFAULT_CAMERA_POS);

    camera_transform.translation.x = target.x;
    camera_transform.translation.y = target.y;
}

fn reset_camera_for_menu(mut camera: Single<&mut Transform, With<MainCamera>>) {
    camera.translation.x = 0.0;
    camera.translation.y = 0.0;
}
