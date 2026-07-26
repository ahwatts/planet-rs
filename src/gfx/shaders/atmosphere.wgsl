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
    // Calculate the vertex and the eye's position in world (scene) coordinates.
    let wld_vert_pos4 = model.model * vec4<f32>(in, 1.0);
    let wld_vert_pos = wld_vert_pos4.xyz / wld_vert_pos4.w;
    let wld_eye_pos4 = camera.view_inv * vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let wld_eye_pos = wld_eye_pos4.xyz / wld_eye_pos4.w;

    // Build the matrix to transform the vertex normal. Ordinarly this would be
    // the inverse transpose of the (upper 3x3 of the) model matrix, but in the
    // abscence of nonuniform scaling, the inverse and transpose operations
    // cancel one another out.
    let normal_matrix = mat3x3<f32>(
        model.model[0].xyz,
        model.model[1].xyz,
        model.model[2].xyz
    );

    // Compute our outputs.
    var out: VertexOutput;
    out.position = camera.proj * camera.view * wld_vert_pos4;
    out.normal = normalize(normal_matrix * in);
    out.eye_dir = normalize(wld_eye_pos - wld_vert_pos);
    return out;
}

// This is the direction *to* the light source (in world / scene coordinates),
// the opposite of the direction the light is traveling in.
const light_dir = normalize(vec3<f32>(1.0, 1.0, 1.0));

// The color of the atmosphere, a light gray.
const atmos_color = vec3<f32>(0.7, 0.7, 0.7);

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let eye_dot = clamp(abs(dot(in.normal, in.eye_dir)), 0.0, 1.0);
    let diffuse_coeff = clamp(dot(in.normal, light_dir), 0.025, 1.0);
    return vec4<f32>(
        atmos_color * diffuse_coeff,
        pow(1.0 - eye_dot, 6.0)
    );
}
