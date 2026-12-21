import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0)
var screen_texture: texture_2d<f32>;
@group(0) @binding(1)
var texture_sampler: sampler;

struct CrtPostProcess {
    time: vec4<f32>,
}

@group(0) @binding(2)
var<uniform> crt: CrtPostProcess;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let point = in.uv - vec2<f32>(0.5, 0.5);
    let point2 = dot(point, point);

    let ca_strength = 0.035;
    let ca_offset = point * (point2 * ca_strength);

    let red_uv = clamp(in.uv + ca_offset, vec2<f32>(0.0), vec2<f32>(1.0));
    let blue_uv = clamp(in.uv - ca_offset, vec2<f32>(0.0), vec2<f32>(1.0));

    let r = textureSample(screen_texture, texture_sampler, red_uv).r;
    let g = textureSample(screen_texture, texture_sampler, in.uv).g;
    let b = textureSample(screen_texture, texture_sampler, blue_uv).b;

    var color = vec3<f32>(r, g, b);

    return vec4<f32>(color, 1.0);
}
