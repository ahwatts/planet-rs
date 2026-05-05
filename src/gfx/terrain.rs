use std::mem;

use bytemuck::NoUninit;
use wgpu::{
    BlendState, Buffer, BufferAddress, BufferUsages, ColorTargetState, ColorWrites, Device, Face,
    FragmentState, FrontFace, MultisampleState, PipelineCompilationOptions,
    PipelineLayoutDescriptor, PolygonMode, PrimitiveState, PrimitiveTopology, RenderPass,
    RenderPipeline, RenderPipelineDescriptor, ShaderModule, ShaderModuleDescriptor, ShaderSource,
    SurfaceConfiguration, VertexAttribute, VertexBufferLayout, VertexFormat, VertexState,
    VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::terrain::Terrain;

pub struct TerrainRenderer {
    shader: ShaderModule,
    vertices: Option<Buffer>,
    indices: Option<Buffer>,
    num_indices: u32,
    pipeline: RenderPipeline,
}

impl TerrainRenderer {
    pub fn new(device: &Device, surface_config: &SurfaceConfiguration) -> Self {
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("shader"),
            source: ShaderSource::Wgsl(include_str!("shaders/terrain.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Terrain render pipeline layout"),
            bind_group_layouts: &[],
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
                cull_mode: Some(Face::Back),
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
            shader,
            vertices: None,
            indices: None,
            num_indices: 0,
            pipeline,
        }
    }

    pub fn render(&self, render_pass: &mut RenderPass) -> anyhow::Result<()> {
        Ok(())
    }

    pub fn set_geometry(&mut self, device: &Device, geometry: &Terrain) {
        let vertices: Vec<TerrainBufferVertex> = geometry
            .vertices()
            .iter()
            .map(|v| TerrainBufferVertex {
                position: [v.position.x, v.position.y, v.position.z],
                normal: [v.normal.x, v.normal.y, v.normal.z],
            })
            .collect();

        self.vertices = Some(device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Vertex buffer"),
            contents: bytemuck::cast_slice(vertices.as_slice()),
            usage: BufferUsages::VERTEX,
        }));
        self.indices = Some(device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Index buffer"),
            contents: bytemuck::cast_slice(geometry.indices().as_slice()),
            usage: BufferUsages::INDEX,
        }));
    }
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
