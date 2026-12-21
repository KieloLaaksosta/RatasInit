use super::prediction::{PREDICTION_SAVED_STEPS, PathHistory, PredictionHistory};
use super::tracking::TrackingData;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh2d, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::sprite_render::MeshMaterial2d;

#[derive(Resource, Clone, Copy, Debug)]
pub struct OrbitPathRenderConfig {
    pub z: f32,
    pub pixel_size: f32,
    pub base_color: Color,
    pub fade_tail_fraction: f32,
}

impl Default for OrbitPathRenderConfig {
    fn default() -> Self {
        Self {
            z: 10.0,
            pixel_size: 1.0,
            base_color: Color::srgba(0.4, 0.9, 1.0, 1.0),
            fade_tail_fraction: 0.75,
        }
    }
}

#[derive(Resource)]
pub struct OrbitPathMesh(Handle<Mesh>);

#[derive(Component)]
pub struct OrbitPathMeshEntity;

pub fn setup_orbit_path_mesh(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    config: Res<OrbitPathRenderConfig>,
) {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new());
    mesh.insert_indices(Indices::U32(Vec::new()));

    let handle = meshes.add(mesh);
    let material = materials.add(ColorMaterial::default());

    commands.insert_resource(OrbitPathMesh(handle.clone()));
    commands.spawn((
        Mesh2d(handle),
        MeshMaterial2d(material),
        Transform::from_xyz(0.0, 0.0, config.z),
        OrbitPathMeshEntity,
    ));
}

fn build_averaged_path(
    history: Option<&PathHistory>,
    fallback_path: &[Vec2; PREDICTION_SAVED_STEPS],
) -> [Vec2; PREDICTION_SAVED_STEPS] {
    let Some(path_history) = history else {
        return *fallback_path;
    };
    if path_history.count == 0 {
        return *fallback_path;
    }

    std::array::from_fn(|i| path_history.averaged_point(i))
}

pub fn render_orbit_paths(
    data: Res<TrackingData>,
    history: Res<PredictionHistory>,
    config: Res<OrbitPathRenderConfig>,
    path_mesh: Res<OrbitPathMesh>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut transforms: Query<&mut Transform, With<OrbitPathMeshEntity>>,
) {
    for mut transform in &mut transforms {
        transform.translation.z = config.z;
    }

    let Some(mut mesh) = meshes.get_mut(&path_mesh.0) else {
        return;
    };

    let total_points = data.predicted_paths.len() * PREDICTION_SAVED_STEPS;
    let half = config.pixel_size * 0.5;
    let rgba = config.base_color.to_srgba();

    let mut positions = Vec::with_capacity(total_points * 4);
    let mut colors = Vec::with_capacity(total_points * 4);
    let mut indices = Vec::with_capacity(total_points * 6);

    let denom = (PREDICTION_SAVED_STEPS.saturating_sub(1)).max(1) as f32;
    let fade_span = config.fade_tail_fraction.clamp(0.0001, 1.0);

    let mut vertex_base: u32 = 0;

    for (entity, fallback_path) in &data.predicted_paths {
        let averaged_path = build_averaged_path(history.by_entity.get(entity), fallback_path);

        for (i, &pt) in averaged_path.iter().enumerate() {
            let t = i as f32 / denom;
            let fade_start = 1.0 - fade_span;
            let alpha = if t <= fade_start {
                rgba.alpha
            } else {
                let k = ((t - fade_start) / fade_span).clamp(0.0, 1.0);
                rgba.alpha * (1.0 - k)
            };

            let x0 = pt.x - half;
            let x1 = pt.x + half;
            let y0 = pt.y - half;
            let y1 = pt.y + half;

            positions.extend_from_slice(&[
                [x0, y0, 0.0],
                [x1, y0, 0.0],
                [x1, y1, 0.0],
                [x0, y1, 0.0],
            ]);

            let c = [rgba.red, rgba.green, rgba.blue, alpha];
            colors.extend_from_slice(&[c, c, c, c]);

            indices.extend_from_slice(&[
                vertex_base,
                vertex_base + 1,
                vertex_base + 2,
                vertex_base,
                vertex_base + 2,
                vertex_base + 3,
            ]);
            vertex_base += 4;
        }
    }

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        VertexAttributeValues::Float32x3(positions),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        VertexAttributeValues::Float32x4(colors),
    );
    mesh.insert_indices(Indices::U32(indices));
}
