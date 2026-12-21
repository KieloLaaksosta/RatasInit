use bevy::{
    core_pipeline::{
        Core2d, Core2dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::tonemapping,
    },
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

pub fn add_plugins(app: &mut App) {
    app.add_plugins(FullscreenMaterialPlugin::<CrtPostProcess>::default())
        .add_systems(Update, update_crt_time);
}

/// Parameters for the CRT shader, attached to the camera that should receive it.
#[derive(Component, Clone, Copy, Default, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct CrtPostProcess {
    /// Packed as a vec4 to keep the uniform layout aligned on all backends.
    pub time: Vec4,
}

impl FullscreenMaterial for CrtPostProcess {
    fn fragment_shader() -> ShaderRef {
        "shaders/crt.wesl".into()
    }

    fn schedule() -> impl bevy::ecs::schedule::ScheduleLabel + Clone {
        Core2d
    }

    fn schedule_configs(
        system: bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem>,
    ) -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::BoxedSystem> {
        system.in_set(Core2dSystems::PostProcess).after(tonemapping)
    }
}

fn update_crt_time(time: Res<Time>, mut cameras: Query<&mut CrtPostProcess>) {
    for mut crt in &mut cameras {
        crt.time.x = time.elapsed_secs();
    }
}
