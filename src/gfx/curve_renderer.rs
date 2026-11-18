#![allow(dead_code)]

use std::mem;

use bytemuck::NoUninit;
use cgmath::{InnerSpace, ortho, vec2};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferAddress, BufferBindingType,
    BufferUsages, ColorTargetState, ColorWrites, Device, FragmentState, FrontFace,
    MultisampleState, PipelineCompilationOptions, PipelineLayoutDescriptor, PolygonMode,
    PrimitiveState, PrimitiveTopology, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    ShaderStages, SurfaceConfiguration, VertexAttribute, VertexBufferLayout, VertexState,
    VertexStepMode, include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use crate::{camera::OPENGL_TO_WGPU_MATRIX, curves::CubicSpline};

pub struct CurveDisplayParams {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub num_points: u32,
    pub thickness: f32,
}

pub struct CurveRenderer {
    pub vertices: Buffer,
    pub num_vertices: u32,
    pub projection: Buffer,
    projection_bind_group_layout: BindGroupLayout,
    projection_bind_group: BindGroup,
    pub thickness: Buffer,
    thickness_bind_group_layout: BindGroupLayout,
    thickness_bind_group: BindGroup,
    pipeline: RenderPipeline,
}

impl CurveRenderer {
    pub fn new(
        device: &Device,
        surface_config: &SurfaceConfiguration,
        curve: &CubicSpline<f32>,
        params: &CurveDisplayParams,
    ) -> Self {
        let raw_vertices = Self::create_geometry(params, curve);
        let num_vertices = raw_vertices.len() as u32;
        let raw_projection = ortho(
            params.min_x,
            params.max_x,
            params.min_y,
            params.max_y,
            -1.0,
            1.0,
        );
        let raw_projection: [[f32; 4]; 4] = (OPENGL_TO_WGPU_MATRIX * raw_projection).into();

        let vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Curve vertex buffer"),
            contents: bytemuck::cast_slice(raw_vertices.as_slice()),
            usage: BufferUsages::VERTEX,
        });

        let projection = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Curve projection uniform buffer"),
            contents: bytemuck::cast_slice(&raw_projection),
            usage: BufferUsages::UNIFORM,
        });

        let thickness = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Curve thickness uniform buffer"),
            contents: bytemuck::cast_slice(&[params.thickness, 0.0, 0.0, 0.0]),
            usage: BufferUsages::UNIFORM,
        });

        let shader = device.create_shader_module(include_wgsl!("shaders/curve.wgsl"));

        let projection_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Curve projection bind group layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let projection_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Curve projection bind group"),
            layout: &projection_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: projection.as_entire_binding(),
            }],
        });

        let thickness_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Curve thickness bind group layout"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let thickness_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Curve thickness bind group"),
            layout: &thickness_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: thickness.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Curve display pipeline layout"),
            bind_group_layouts: &[
                Some(&projection_bind_group_layout),
                Some(&thickness_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Curve display render pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[Some(CurveBufferVertex::desc())],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: surface_config.format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        Self {
            vertices,
            num_vertices,
            projection,
            projection_bind_group_layout,
            projection_bind_group,
            thickness,
            thickness_bind_group_layout,
            thickness_bind_group,
            pipeline,
        }
    }

    pub fn render(&self, render_pass: &mut RenderPass) {
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.projection_bind_group, &[]);
        render_pass.set_bind_group(1, &self.thickness_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertices.slice(..));
        render_pass.draw(0..self.num_vertices, 0..1);
    }

    fn create_geometry(
        params: &CurveDisplayParams,
        curve: &CubicSpline<f32>,
    ) -> Vec<CurveBufferVertex> {
        let domain = params.max_x - params.min_x;
        let range = params.max_y - params.min_y;
        let h = domain / ((params.num_points as f32) - 1.0);

        (0..params.num_points)
            .flat_map(|i| {
                let x = params.min_x + (i as f32) * h;
                let y = curve.evaluate(x);
                let nx = params.min_x + ((i + 1) as f32) * h;
                let ny = curve.evaluate(nx);

                let clip_x = 1.8 * (x - params.min_x) / domain - 0.9;
                let clip_y = 0.9 * (y - params.min_y) / range - 0.9;

                let clip_nx = 1.8 * (nx - params.min_x) / domain - 0.9;
                let clip_ny = 0.9 * (ny - params.min_y) / range - 0.9;

                let pi = vec2(clip_x, clip_y);
                let ni = vec2(clip_nx, clip_ny);
                let dir = (ni - pi).normalize();
                [
                    CurveBufferVertex {
                        position: [clip_x, clip_y],
                        normal: [-dir.y, dir.x],
                        miter: 1.0,
                    },
                    CurveBufferVertex {
                        position: [clip_x, clip_y],
                        normal: [-dir.y, dir.x],
                        miter: -1.0,
                    },
                ]
            })
            .collect()
    }
}

// pub struct CurveControlPointRenderer {
//     pub vertices: Buffer,
//     pub num_vertices: u32,
//     pub projection: Buffer,
//     pub projection_bind_group_layout: BindGroupLayout,
//     pub projection_bind_group: BindGroup,
//     pub pipeline: RenderPipeline,
// }

// impl CurveControlPointRenderer {
//     pub fn new(
//         device: &Device,
//         surface_config: &SurfaceConfiguration,
//         curve: &CubicSpline<f32>,
//         params: &CurveDisplayParams,
//     ) -> Self {
//         let raw_vertices = Self::create_geometry(curve);
//         let num_vertices = raw_vertices.len() as u32;
//         let raw_projection = ortho(
//             params.min_x,
//             params.max_x,
//             params.min_y,
//             params.max_y,
//             -1.0,
//             1.0,
//         );
//         debug!("raw_projection = {:?}", raw_projection);
//         let raw_projection: [[f32; 4]; 4] = (OPENGL_TO_WGPU_MATRIX * raw_projection).into();

//         let vertices = device.create_buffer_init(&BufferInitDescriptor {
//             label: Some("Curve vertex buffer"),
//             contents: bytemuck::cast_slice(raw_vertices.as_slice()),
//             usage: BufferUsages::VERTEX,
//         });

//         let projection = device.create_buffer_init(&BufferInitDescriptor {
//             label: Some("Curve projection uniform buffer"),
//             contents: bytemuck::cast_slice(&raw_projection),
//             usage: BufferUsages::UNIFORM,
//         });

//         let shader = device.create_shader_module(include_wgsl!("shaders/control_point.wgsl"));

//         let projection_bind_group_layout =
//             device.create_bind_group_layout(&BindGroupLayoutDescriptor {
//                 label: Some("Curve projection bind group layout"),
//                 entries: &[BindGroupLayoutEntry {
//                     binding: 0,
//                     visibility: ShaderStages::VERTEX,
//                     ty: BindingType::Buffer {
//                         ty: BufferBindingType::Uniform,
//                         has_dynamic_offset: false,
//                         min_binding_size: None,
//                     },
//                     count: None,
//                 }],
//             });

//         let projection_bind_group = device.create_bind_group(&BindGroupDescriptor {
//             label: Some("Curve projection bind group"),
//             layout: &projection_bind_group_layout,
//             entries: &[BindGroupEntry {
//                 binding: 0,
//                 resource: projection.as_entire_binding(),
//             }],
//         });

//         let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
//             label: Some("Curve display pipeline layout"),
//             bind_group_layouts: &[Some(&projection_bind_group_layout)],
//             immediate_size: 0,
//         });

//         let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
//             label: Some("Curve display render pipeline"),
//             layout: Some(&pipeline_layout),
//             vertex: VertexState {
//                 module: &shader,
//                 entry_point: Some("vs_main"),
//                 compilation_options: PipelineCompilationOptions::default(),
//                 buffers: &[CurveBufferVertex::desc()],
//             },
//             primitive: PrimitiveState {
//                 topology: PrimitiveTopology::PointList,
//                 strip_index_format: None,
//                 front_face: FrontFace::Ccw,
//                 cull_mode: None,
//                 unclipped_depth: false,
//                 polygon_mode: PolygonMode::Fill,
//                 conservative: false,
//             },
//             depth_stencil: None,
//             multisample: MultisampleState {
//                 count: 1,
//                 mask: !0,
//                 alpha_to_coverage_enabled: false,
//             },
//             fragment: Some(FragmentState {
//                 module: &shader,
//                 entry_point: Some("fs_main"),
//                 compilation_options: PipelineCompilationOptions::default(),
//                 targets: &[Some(ColorTargetState {
//                     format: surface_config.format,
//                     blend: Some(BlendState::REPLACE),
//                     write_mask: ColorWrites::ALL,
//                 })],
//             }),
//             multiview_mask: None,
//             cache: None,
//         });

//         Self {
//             vertices,
//             num_vertices,
//             projection,
//             projection_bind_group_layout,
//             projection_bind_group,
//             pipeline,
//         }
//     }

//     pub fn render(&self, render_pass: &mut RenderPass) {
//         render_pass.set_pipeline(&self.pipeline);
//         render_pass.set_bind_group(0, &self.projection_bind_group, &[]);
//         render_pass.set_vertex_buffer(0, self.vertices.slice(..));
//         render_pass.draw(0..self.num_vertices, 0..1);
//     }

//     fn create_geometry(curve: &CubicSpline<f32>) -> Vec<CurveBufferVertex> {
//         curve
//             .control_points()
//             .map(|(x, y)| CurveBufferVertex {
//                 position: [*x, *y],
//                 normal: [*x, *y],
//                 miter: 1.0,
//             })
//             .collect()
//     }
// }

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
struct CurveBufferVertex {
    position: [f32; 2],
    normal: [f32; 2],
    miter: f32,
}

const CBV_ATTRIBUTES: [VertexAttribute; 3] = vertex_attr_array![
    0 => Float32x2,
    1 => Float32x2,
    2 => Float32,
];

impl CurveBufferVertex {
    fn desc() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: mem::size_of::<Self>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &CBV_ATTRIBUTES,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
struct CurveProjectionUniform {
    projection: [[f32; 4]; 4],
}
