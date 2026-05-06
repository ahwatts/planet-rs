// struct CameraUniform {
//     view_proj: mat4x4<f32>,
// }

// @group(0) @binding(0)
// var<uniform> camera: CameraUniform;

// struct VertexInput {
//     @location(0) position: vec3<f32>,
//     @location(1) normal: vec3<f32>,
// }

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    // @location(0) height: f32,
    // @location(1) normal: vec3<f32>,
}

// @vertex
// fn vs_main(in: VertexInput) -> VertexOutput {
//     var out: VertexOutput;

//     out.position = /* projection * view * model * */ vec4<f32>(in.position, 1.0);
//     out.height = length(in.position);
//     out.normal = in.normal; // normalize(mat3x3(model) * in.normal)

//     return out;
// }

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var out: VertexOutput;
    let x = f32(1 - i32(index)) * 0.5;
    let y = f32(i32(index & 1u) * 2 - 1) * 0.5;
    out.position = vec4<f32>(x, y, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // var color = vec3<f32>(0.0, 0.0, 0.0);
    // if (in.height < 2.00) {
    //     color = vec3<f32>(0.8, 0.7, 0.4);
    // } else if (in.height < 2.08) {
    //     color = vec3<f32>(0.2, 0.6, 0.2);
    // } else if (in.height < 2.15) {
    //     color = vec3<f32>(0.5, 0.4, 0.3);
    // } else {
    //     color = vec3<f32>(0.8, 0.8, 0.8);
    // }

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

    // var ambient_color = color;

    // vec3 diffuse_color = vec3(0.0, 0.0, 0.0);
    // for (int i = 0; i < MAX_LIGHTS; ++i) {
    //     if (lights[i].enabled) {
    //         diffuse_color += (1.0 / enabled_lights) * diffuse_colors[i];
    //     }
    // }
    // diffuse_color = clamp(diffuse_color, 0.0, 1.0);

    // return vec4<f32>(0.1*ambient_color /* + 0.9*diffuse_color */, 1.0);
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
