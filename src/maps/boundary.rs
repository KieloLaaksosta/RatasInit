use bevy::{
    core_pipeline::{
        Core2d, Core2dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    },
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use super::{ActiveMap, MAP_RADIUS, UsesMapBoundary};
use crate::rendering::MainCamera;

pub fn add_boundary_overlay(app: &mut App) {
    app.add_plugins(FullscreenMaterialPlugin::<MapBoundaryOverlay>::default())
        .add_systems(Update, (sync_boundary_overlay, update_boundary_overlay).chain());
}

fn sync_boundary_overlay(
    mut commands: Commands,
    active_map: Res<ActiveMap>,
    maps: Query<(), With<UsesMapBoundary>>,
    cameras: Query<(Entity, Option<&MapBoundaryOverlay>), With<MainCamera>>,
) {
    let should_have_overlay = active_map
        .entity
        .is_some_and(|entity| maps.contains(entity));

    for (camera, overlay) in &cameras {
        match (should_have_overlay, overlay.is_some()) {
            (true, false) => {
                commands.entity(camera).insert(MapBoundaryOverlay::default());
            }
            (false, true) => {
                commands.entity(camera).remove::<MapBoundaryOverlay>();
            }
            _ => {}
        }
    }
}

#[derive(Component, Clone, Copy, Default, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct MapBoundaryOverlay {
    pub map_bounds: Vec4,
    pub view: Vec4,
}

impl FullscreenMaterial for MapBoundaryOverlay {
    fn fragment_shader() -> ShaderRef {
        "shaders/map_boundary.wesl".into()
    }

    fn schedule() -> impl bevy::ecs::schedule::ScheduleLabel + Clone {
        Core2d
    }

    fn schedule_configs(
        system: bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem>,
    ) -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem> {
        system
            .in_set(Core2dSystems::EarlyPostProcess)
            .after(Core2dSystems::MainPass)
    }
}

fn update_boundary_overlay(
    mut cameras: Query<(&mut MapBoundaryOverlay, &Transform, &Projection), With<MainCamera>>,
) {
    for (mut overlay, transform, projection) in &mut cameras {
        overlay.map_bounds = Vec4::new(0.0, 0.0, MAP_RADIUS, 0.0);

        if let Projection::Orthographic(projection) = projection {
            let size = projection.area.size();
            overlay.view = Vec4::new(
                transform.translation.x,
                transform.translation.y,
                size.x,
                size.y,
            );
        }
    }
}
