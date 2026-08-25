// wgsl-analyzer doesn't support (all) extensions yet, so the primitive_index gives a false-positive error.
// enable primitive_index;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) miter: f32,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) miter: f32,
}

struct ThicknessUniform {
    thickness: f32,
    p1: f32,
    p2: f32,
    p3: f32,
}

@group(0) @binding(0)
var<uniform> projection: mat4x4<f32>;

@group(1) @binding(0)
var<uniform> thickness: ThicknessUniform;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let pos = in.position.xy + vec2<f32>(in.normal * thickness.thickness / 2.0 * in.miter);
    out.position = projection * vec4<f32>(pos, 0.0, 1.0);
    out.miter = in.miter;
    return out;
}

@fragment
fn fs_main(in: VertexOutput /*, @builtin(primitive_index) primitive_index: u32 */) -> @location(0) vec4<f32> {
    // if (primitive_index % 2 == 0) {
    //     return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    // } else {
    //     return vec4<f32>(0.0, 0.0, 1.0, 1.0);
    // }
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
