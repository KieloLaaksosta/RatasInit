import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0)
var screen_texture: texture_2d<f32>;
@group(0) @binding(1)
var texture_sampler: sampler;

struct MapBoundaryOverlay {
    map_bounds: vec4<f32>,
    view: vec4<f32>,
    time: f32,
}

@group(0) @binding(2)
var<uniform> overlay: MapBoundaryOverlay;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let screen_color = textureSample(screen_texture, texture_sampler, in.uv);

    let screen_offset = in.uv - vec2<f32>(0.5);
    let world_position = overlay.view.xy
        + vec2<f32>(screen_offset.x, -screen_offset.y) * overlay.view.zw;
    let outside_distance = distance(world_position, overlay.map_bounds.xy) - overlay.map_bounds.z;

    let aa = max(fwidth(outside_distance), 0.0001);
    let ring_half_width = aa * 1.5;

    let ring_mask = 1.0 - smoothstep(0.0, ring_half_width, abs(outside_distance));
    let stripe_mask = smoothstep(ring_half_width, ring_half_width + aa * 2.0, outside_distance);

    let red = vec3<f32>(1.0, 0.0, 0.0);
    let orange = vec3<f32>(1.0, 0.5, 0.0);

    var out_rgb = screen_color.rgb;

    if stripe_mask > 0.001 {
        let stripe = floor((world_position.x + world_position.y) / 4.0 + 2.0 * overlay.time);
        let is_orange = fract(stripe * 0.5) >= 0.5;
        let stripe_color = select(red, orange, is_orange);
        out_rgb = mix(out_rgb, stripe_color, 0.2 * stripe_mask);
    }

    if ring_mask > 0.001 {
        out_rgb = mix(out_rgb, red, ring_mask);
    }

    return vec4<f32>(out_rgb, screen_color.a);
}
