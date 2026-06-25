struct CameraUniform {
    view: mat4x4<f32>,
    _view_inv: mat4x4<f32>,
    proj: mat4x4<f32>,
}

struct TransformUniform {
    model: mat4x4<f32>,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> model: TransformUniform;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) radius: f32,
}

@vertex
fn vs_main(@location(0) in: vec2<f32>) -> VertexOutput {
    var out: VertexOutput;

    out.position = camera.proj * camera.view * model.model * vec4<f32>(in, 0.0, 1.0);
    out.radius = 1.0;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 1.0, 1.0);
}
