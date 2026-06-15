struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) miter: f32,
}

@group(0) @binding(0)
var<uniform> projection: mat4x4<f32>;

@group(1) @binding(0)
var<uniform> thickness: f32;

@vertex
fn vs_main(in: VertexInput) -> @builtin(position) vec4<f32> {
    let pos = in.position.xy + vec2<f32>(in.normal * thickness / 2.0 * in.miter);
    return projection * vec4<f32>(pos, 0.0, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
