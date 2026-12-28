use bevy::{
    core_pipeline::{
        Core2d,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        upscaling::upscaling,
    },
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
    ui_render::ui_pass,
};

pub fn add_plugins(app: &mut App) {
    app.add_plugins(FullscreenMaterialPlugin::<CrtPostProcess>::default())
        .add_systems(Update, update_crt_time);
}

#[derive(Component, Clone, Copy, Default, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct CrtPostProcess {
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
        system
            .after(ui_pass)
            .before(upscaling)
    }
}

fn update_crt_time(time: Res<Time>, mut cameras: Query<&mut CrtPostProcess>) {
    for mut crt in &mut cameras {
        crt.time.x = time.elapsed_secs();
    }
}
