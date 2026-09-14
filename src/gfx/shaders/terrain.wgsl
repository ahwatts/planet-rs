struct CameraUniform {
    view: mat4x4<f32>,
    _view_inv: mat4x4<f32>,
    proj: mat4x4<f32>,
}

struct TransformUniform {
    model: mat4x4<f32>,
    // normal: mat3x3<f32>,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var<uniform> model: TransformUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) height: f32,
    @location(1) normal: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    out.position = camera.proj * camera.view * model.model * vec4<f32>(in.position, 1.0);
    out.height = length(in.position);

    let normal_matrix = mat3x3<f32>(model.model[0].xyz, model.model[1].xyz, model.model[2].xyz);
    // out.normal = in.normal;
    // out.normal = normalize(model.normal * in.normal);
    out.normal = normalize(normal_matrix * in.normal);

    return out;
}

// This is the direction *to* the light source, the opposite of the
// direction the light is traveling in.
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

// const beach_color = vec3<f32>(0.8, 0.7, 0.4);
const beach_color = vec3<f32>(0.604, 0.448, 0.133);
// const land_color = vec3<f32>(0.2, 0.6, 0.2);
const land_color = vec3<f32>(0.0331, 0.319, 0.0331);
// const mountain_color = vec3<f32>(0.5, 0.4, 0.3);
const mountain_color = vec3<f32>(0.214, 0.133, 0.0732);
// const peak_color = vec3<f32>(0.8, 0.8, 0.8);
const peak_color = vec3<f32>(0.604, 0.604, 0.604);

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var color = vec3<f32>(0.0, 0.0, 0.0);
    if (in.height < 2.00) {
        color = beach_color;
    } else if (in.height < 2.08) {
        color = land_color;
    } else if (in.height < 2.15) {
        color = mountain_color;
    } else {
        color = peak_color;
    }
    let ambient_color = color;

    // No specular highlight for the terrain. Just an ambient and a diffuse
    // term.
    // int enabled_lights = 0;
    // vec3 diffuse_colors[MAX_LIGHTS];
    // for (int i = 0; i < MAX_LIGHTS; ++i) {
    //     if (lights[i].enabled) {
    //         enabled_lights += 1;
    //         diffuse_colors[i] = color * dot(inNormal, -1 * lights[i].direction);
    //     }
    // }

    let diffuse_cos = dot(in.normal, light_dir);
    var diffuse_color = vec3<f32>(0.0, 0.0, 0.0);
    if diffuse_cos > 0.0 {
        diffuse_color = color * diffuse_cos;
    }

    // vec3 diffuse_color = vec3(0.0, 0.0, 0.0);
    // for (int i = 0; i < MAX_LIGHTS; ++i) {
    //     if (lights[i].enabled) {
    //         diffuse_color += (1.0 / enabled_lights) * diffuse_colors[i];
    //     }
    // }
    // diffuse_color = clamp(diffuse_color, 0.0, 1.0);

    return vec4<f32>(
        clamp(
            0.01*ambient_color + 0.99*diffuse_color,
            vec3<f32>(0.0, 0.0, 0.0),
            vec3<f32>(1.0, 1.0, 1.0)
        ),
        1.0
    );
}
