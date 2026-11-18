struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) eye_dir: vec3<f32>,
}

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

// This is the direction in scene ("world") coordinates *to* the light source,
// the opposite of the direction the light is traveling in.
const light_dir = normalize(vec3<f32>(1.0, 1.0, 1.0));

// I probably don't understand linear color and sRGB. What I do know is that
// the colors here appear washed out and too bright when we see them on the
// screen. So here I pretend the colors I'm specifying (commented) are sRGB,
// and convert them to "linear" (uncommented) based on the function from
// Wikipedia:
//
// ((x + 0.055)/1.055)^2.44
//
// For completeness, the inverse function is:
//
// 1.055*x^(1.0/2.4) - 0.055

// const ocean_color = vec3<f32>(0.2, 0.3, 0.6);
// const base_specular_color = vec3<f32>(0.5, 0.5, 1.0);

const ocean_color = vec3<f32>(0.0331, 0.0732, 0.319);
const base_specular_color = vec3<f32>(0.214, 0.214, 1.0);

const specular_pow = 40.0;

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let wld_vert_pos4 = model.model * vec4<f32>(in.position, 1.0);
    let wld_vert_pos = wld_vert_pos4.xyz / wld_vert_pos4.w;
    let wld_eye_pos4 = camera.view_inv * vec4<f32>(0.0, 0.0, 0.0, 1.0);
    let wld_eye_pos = wld_eye_pos4.xyz / wld_eye_pos4.w;

    let normal_matrix = mat3x3<f32>(model.model[0].xyz, model.model[1].xyz, model.model[2].xyz);

    out.position = camera.proj * camera.view * wld_vert_pos4;
    out.normal = normalize(normal_matrix * in.normal);
    out.eye_dir = normalize(wld_eye_pos - wld_vert_pos);

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let ambient_color = ocean_color;
    var diffuse_color = vec3<f32>(0.0, 0.0, 0.0);
    var specular_color = vec3<f32>(0.0, 0.0, 0.0);

    let diffuse_cos = dot(in.normal, light_dir);
    if diffuse_cos > 0.0 {
        diffuse_color = ocean_color * diffuse_cos;
    }

    let reflected = reflect(-light_dir, in.normal);
    let specular_cos = clamp(dot(reflected, in.eye_dir), 0.0, 1.0);
    if specular_cos > 0 {
        specular_color = pow(specular_cos, specular_pow) * base_specular_color;
    }

    return vec4<f32>(
        clamp(
            0.01*ambient_color + 0.99*diffuse_color + 0.5*specular_color,
            vec3<f32>(0.0, 0.0, 0.0),
            vec3<f32>(1.0, 1.0, 1.0)
        ),
        1.0
    );
}
