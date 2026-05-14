use std::mem;

use bytemuck::NoUninit;
use wgpu::{
    BindGroupLayout, BlendState, Buffer, BufferAddress, BufferUsages, ColorTargetState,
    ColorWrites, DepthBiasState, DepthStencilState, Device, FragmentState, FrontFace,
    MultisampleState, PipelineCompilationOptions, PipelineLayoutDescriptor, PolygonMode,
    PrimitiveState, PrimitiveTopology, RenderPipeline, RenderPipelineDescriptor, ShaderModule,
    ShaderModuleDescriptor, ShaderSource, StencilState, SurfaceConfiguration, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexState, VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::{gfx, terrain::Terrain};

pub struct TerrainRenderer {
    #[allow(unused)]
    pub shader: ShaderModule,
    pub vertices: Buffer,
    pub indices: Buffer,
    pub num_indices: u32,
    pub pipeline: RenderPipeline,
}

impl TerrainRenderer {
    pub fn new(
        device: &Device,
        surface_config: &SurfaceConfiguration,
        camera_bind_group_layout: &BindGroupLayout,
        geometry: &Terrain,
    ) -> Self {
        let vertices_data: Vec<TerrainBufferVertex> = geometry
            .vertices()
            .iter()
            .map(|v| TerrainBufferVertex {
                position: [v.position.x, v.position.y, v.position.z],
                normal: [v.normal.x, v.normal.y, v.normal.z],
            })
            .collect();

        let vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Terrain vertex buffer"),
            contents: bytemuck::cast_slice(vertices_data.as_slice()),
            usage: BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Terrain index buffer"),
            contents: bytemuck::cast_slice(geometry.indices().as_slice()),
            usage: BufferUsages::INDEX,
        });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Terrain shader"),
            source: ShaderSource::Wgsl(include_str!("shaders/terrain.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Terrain render pipeline layout"),
            bind_group_layouts: &[Some(camera_bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Terrain render pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[TerrainBufferVertex::desc()],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: gfx::Texture::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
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
            shader,
            vertices,
            indices,
            num_indices: geometry.indices().len() as u32,
            pipeline,
        }
    }

    // pub fn render(&self, render_pass: &mut RenderPass) {
    //     render_pass.set_pipeline(&self.pipeline);
    //     render_pass.set_vertex_buffer(0, self.vertices.slice(..));
    //     render_pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint16);
    //     render_pass.draw_indexed(0..self.num_indices, 0, 0..1);
    // }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, NoUninit)]
struct TerrainBufferVertex {
    position: [f32; 3],
    normal: [f32; 3],
}

impl TerrainBufferVertex {
    pub fn desc() -> VertexBufferLayout<'static> {
        VertexBufferLayout {
            array_stride: mem::size_of::<Self>() as BufferAddress,
            step_mode: VertexStepMode::Vertex,
            attributes: &[
                // position
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: mem::offset_of!(Self, position) as u64,
                    shader_location: 0,
                },
                // normal
                VertexAttribute {
                    format: VertexFormat::Float32x3,
                    offset: mem::offset_of!(Self, normal) as u64,
                    shader_location: 1,
                },
            ],
        }
    }
}
