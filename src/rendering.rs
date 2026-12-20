use crate::loader::load_all;
use crate::prediction::TrackingData;
use bevy::prelude::*;

pub struct RenderingPlugin;

const PREDICTION_DOT_SIZE: f32 = 4.0;
const PREDICTION_DOT_COLOR: Color = Color::srgb(0.1, 0.9, 0.2);

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, load_all))
            .add_systems(Update, draw_predicted_points);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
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
