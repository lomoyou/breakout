#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(2) @binding(0) var<uniform> material_color: vec4<f32>;
@group(2) @binding(1) var<uniform> material_radius: f32;
@group(2) @binding(2) var<uniform> material_feather: f32;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv - vec2(0.5);
    let dist = length(uv);
    let r = material_radius * 0.5;
    let edge = smoothstep(r - material_feather, r + material_feather, dist);
    let alpha = 1.0 - edge;
    if alpha < 0.001 {
        discard;
    }
    return vec4(material_color.rgb, material_color.a * alpha);
}
