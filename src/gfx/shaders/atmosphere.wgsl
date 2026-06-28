struct CameraUniform {
    view: mat4x4<f32>,
    view_inv: mat4x4<f32>,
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
    @location(0) normal: vec3<f32>,
    @location(1) eye_dir: vec3<f32>,
}

@vertex
fn vs_main(@location(0) in: vec3<f32>) -> VertexOutput {
    var out: VertexOutput;

    let wld_vert_pos4 = camera.view * model.model * vec4<f32>(in, 1.0);
    let wld_vert_pos = wld_vert_pos4.xyz / wld_vert_pos4.w;
    let wld_eye_pos4 = camera.view_inv * vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let wld_eye_pos = wld_eye_pos4.xyz / wld_eye_pos4.w;

    var normal_matrix = mat3x3<f32>(
        model.model[0].xyz,
        model.model[1].xyz,
        model.model[2].xyz
    );
    normal_matrix = mat3x3<f32>(
        camera.view[0].xyz,
        camera.view[1].xyz,
        camera.view[2].xyz,
    ) * normal_matrix;

    out.position = camera.proj * wld_vert_pos4;
    out.normal = normalize(normal_matrix * in);
    out.eye_dir = normalize(wld_eye_pos - wld_vert_pos);

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let dot = abs(dot(in.normal, in.eye_dir));
    // return vec4<f32>(0.0, 0.0, 1.0, dot);
    return vec4<f32>(abs(in.normal.x), abs(in.normal.y), abs(in.normal.z), dot);
    // return vec4<f32>(abs(in.eye_dir.x), abs(in.eye_dir.y), abs(in.eye_dir.z), 1.0);
}
