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

fn rounded_box_sdf(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q = abs(p) - (half_size - vec2<f32>(radius));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let centred = in.uv - vec2<f32>(0.5, 0.5);
    let dist2 = dot(centred, centred);

    let ca_strength = 0.035;
    let ca_offset = centred * (dist2 * ca_strength);

    let red_uv = clamp(in.uv + ca_offset, vec2<f32>(0.0), vec2<f32>(1.0));
    let blue_uv = clamp(in.uv - ca_offset, vec2<f32>(0.0), vec2<f32>(1.0));

    let r = textureSample(screen_texture, texture_sampler, red_uv).r;
    let g = textureSample(screen_texture, texture_sampler, in.uv).g;
    let b = textureSample(screen_texture, texture_sampler, blue_uv).b;

    let scanline = 0.85 + 0.15 * sin(in.uv.y * 240.0 * 6.2831853);

    let corner_radius = 0.02;
    let sdf = rounded_box_sdf(centred, vec2<f32>(0.5, 0.5), corner_radius);
    let vignette = smoothstep(0.0, -0.02, sdf);

    var color = sqrt(vignette + 0.01) * scanline * vec3<f32>(r, g, b);

    return vec4<f32>(color, 1.0);
}
