#![allow(dead_code)]

use std::mem;

use bytemuck::NoUninit;
use wgpu::{
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, Buffer, BufferAddress,
    BufferBindingType, BufferUsages, Device, RenderPipeline, ShaderModule, ShaderModuleDescriptor,
    ShaderSource, ShaderStages, SurfaceConfiguration, VertexBufferLayout, VertexStepMode,
    include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use crate::curves::CubicSpline;

pub struct CurveDisplayParams {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub num_points: u32,
}

pub struct CurveRenderer {
    pub shader: ShaderModule,
    pub vertices: Buffer,
    pub pipeline: RenderPipeline,
}

impl CurveRenderer {
    pub fn new(
        device: &Device,
        surface_config: &SurfaceConfiguration,
        curve: &CubicSpline<f32>,
        params: &CurveDisplayParams,
    ) -> Self {
        let raw_vertices = Self::create_geometry(params, curve);

        let vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Curve vertex buffer"),
            contents: bytemuck::cast_slice(raw_vertices.as_slice()),
            usage: BufferUsages::VERTEX,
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

        // let camera_bind_group = device.create_bind_group(&BindGroupDescriptor {
        //     label: Some("Terrain camera bind group"),
        //     layout: &camera_bind_group_layout,
        //     entries: &[BindGroupEntry {
        //         binding: 0,
        //         resource: camera.buffer().as_entire_binding(),
        //     }],
        // });

        // let xform_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        //     label: Some("Terrain transform bind group layout descriptor"),
        //     entries: &[BindGroupLayoutEntry {
        //         binding: 0,
        //         visibility: ShaderStages::VERTEX,
        //         ty: wgpu::BindingType::Buffer {
        //             ty: wgpu::BufferBindingType::Uniform,
        //             has_dynamic_offset: false,
        //             min_binding_size: None,
        //         },
        //         count: None,
        //     }],
        // });

        // let xform_bind_group = device.create_bind_group(&BindGroupDescriptor {
        //     label: Some("Terrain transform bind group"),
        //     layout: &xform_bind_group_layout,
        //     entries: &[BindGroupEntry {
        //         binding: 0,
        //         resource: xform_uniform.buffer().as_entire_binding(),
        //     }],
        // });

        // let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        //     label: Some("Terrain render pipeline layout"),
        //     bind_group_layouts: &[
        //         Some(&camera_bind_group_layout),
        //         Some(&xform_bind_group_layout),
        //     ],
        //     immediate_size: 0,
        // });

        // let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        //     label: Some("Terrain render pipeline"),
        //     layout: Some(&pipeline_layout),
        //     vertex: VertexState {
        //         module: &shader,
        //         entry_point: Some("vs_main"),
        //         compilation_options: PipelineCompilationOptions::default(),
        //         buffers: &[TerrainBufferVertex::desc()],
        //     },
        //     primitive: PrimitiveState {
        //         topology: PrimitiveTopology::TriangleList,
        //         strip_index_format: None,
        //         front_face: FrontFace::Ccw,
        //         cull_mode: None,
        //         unclipped_depth: false,
        //         polygon_mode: PolygonMode::Fill,
        //         conservative: false,
        //     },
        //     depth_stencil: Some(DepthStencilState {
        //         format: gfx::Texture::DEPTH_FORMAT,
        //         depth_write_enabled: Some(true),
        //         depth_compare: Some(wgpu::CompareFunction::Less),
        //         stencil: StencilState::default(),
        //         bias: DepthBiasState::default(),
        //     }),
        //     multisample: MultisampleState {
        //         count: 1,
        //         mask: !0,
        //         alpha_to_coverage_enabled: false,
        //     },
        //     fragment: Some(FragmentState {
        //         module: &shader,
        //         entry_point: Some("fs_main"),
        //         compilation_options: PipelineCompilationOptions::default(),
        //         targets: &[Some(ColorTargetState {
        //             format: surface_config.format,
        //             blend: Some(BlendState::REPLACE),
        //             write_mask: ColorWrites::ALL,
        //         })],
        //     }),
        //     multiview_mask: None,
        //     cache: None,
        // });

        // Self {
        //     shader,
        //     vertices,
        //     indices,
        //     num_indices: geometry.indices().len() as u32,
        //     pipeline,
        //     camera_bind_group,
        //     xform_uniform,
        //     xform_bind_group,
        // }
        todo!()
    }

    fn create_geometry(
        params: &CurveDisplayParams,
        curve: &CubicSpline<f32>,
    ) -> Vec<CurveBufferVertex> {
        todo!()
    }
}

// pub struct CurveControlPointRenderer {
//     pub shader: ShaderModule,
//     pub vertices: Buffer,
//     pub pipeline: RenderPipeline,
// }

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
struct CurveBufferVertex {
    position: [f32; 2],
}

impl CurveBufferVertex {
    fn desc() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: mem::size_of::<Self>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![
                0 => Float32x2
            ],
        }
    }
}
