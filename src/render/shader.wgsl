struct Uniforms {
    mvp: mat4x4<f32>,
    tint_colors: array<vec4<f32>, 16>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(0) @binding(1)
var t_diffuse: texture_2d<f32>;

@group(0) @binding(2)
var s_diffuse: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) tint_index: i32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tint_index: i32,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.mvp * vec4<f32>(in.position, 1.0);
    out.tex_coords = in.tex_coords;
    out.normal = in.normal;
    out.tint_index = in.tint_index;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(t_diffuse, s_diffuse, in.tex_coords);

    if tex_color.a < 0.1 {
        discard;
    }

    var tint = vec4<f32>(1.0, 1.0, 1.0, 1.0);
    if in.tint_index >= 0 && in.tint_index < 16 {
        tint = uniforms.tint_colors[in.tint_index];
    }

    let tinted_color = vec4<f32>(tex_color.rgb * tint.rgb, tex_color.a);

    let light_dir = normalize(vec3<f32>(0.2, 1.0, 0.7));
    let normal = normalize(in.normal);
    let diffuse = max(dot(normal, light_dir), 0.0);
    let ambient = 0.6;
    let lighting = ambient + diffuse * 0.4;

    let lit_color = vec3<f32>(tinted_color.rgb * lighting);

    return vec4<f32>(lit_color, tinted_color.a);
}
