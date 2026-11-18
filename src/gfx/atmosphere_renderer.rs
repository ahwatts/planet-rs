#![allow(unused)]

use std::mem;

use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BlendState, Buffer, BufferAddress, BufferUsages, ColorTargetState,
    ColorWrites, CompareFunction, DepthBiasState, DepthStencilState, Device, FragmentState,
    FrontFace, IndexFormat, MultisampleState, PipelineCompilationOptions, PipelineLayoutDescriptor,
    PolygonMode, PrimitiveState, PrimitiveTopology, Queue, RenderPass, RenderPipeline,
    RenderPipelineDescriptor, ShaderStages, StencilState, SurfaceConfiguration, VertexBufferLayout,
    VertexState, VertexStepMode, include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use crate::{
    application::SceneState,
    gfx::{self, CameraUniform, TransformUniform},
    models::icosphere,
    transform::Transform,
};

pub struct AtmosphereRenderer {
    vertices: Buffer,
    indices: Buffer,
    num_indices: u32,
    xform_uniform: TransformUniform,
    pipeline: RenderPipeline,
    camera_bind_group: BindGroup,
    xform_bind_group: BindGroup,
}

impl AtmosphereRenderer {
    pub fn new(
        device: &Device,
        surface_config: &SurfaceConfiguration,
        radius: f32,
        camera: &CameraUniform,
    ) -> Self {
        let sphere_data = icosphere(radius, 3);
        let vertex_data = sphere_data
            .positions
            .iter()
            .map(|v| [v.x, v.y, v.z])
            .collect::<Vec<_>>();
        let index_data = sphere_data
            .elements
            .iter()
            .map(|&e| e as u32)
            .collect::<Vec<_>>();

        let vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Atmosphere vertex buffer"),
            contents: bytemuck::cast_slice(&vertex_data),
            usage: BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Atmosphere index buffer"),
            contents: bytemuck::cast_slice(&index_data),
            usage: BufferUsages::INDEX,
        });

        let xform_uniform = TransformUniform::new(device, &Transform::default());

        let camera_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("Atmosphere camera bind group layout descriptor"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Atmosphere camera bind group"),
            layout: &camera_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera.buffer().as_entire_binding(),
            }],
        });

        let xform_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Atmosphere transform bind group layout descriptor"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let xform_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Atmosphere transform bind group"),
            layout: &xform_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: xform_uniform.buffer().as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(include_wgsl!("shaders/atmosphere.wgsl"));

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Atmosphere render pipeline layout"),
            bind_group_layouts: &[
                Some(&camera_bind_group_layout),
                Some(&xform_bind_group_layout),
            ],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Atmosphere render pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: mem::size_of::<[f32; 3]>() as BufferAddress,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0 => Float32x3],
                })],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: FrontFace::Ccw,
                cull_mode: None, // Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(DepthStencilState {
                format: gfx::Texture::DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::Less),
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
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        Self {
            vertices,
            indices,
            num_indices: index_data.len() as u32,
            xform_uniform,
            pipeline,
            camera_bind_group,
            xform_bind_group,
        }
    }

    pub fn update(&mut self, scene: &SceneState, queue: &Queue) {
        self.xform_uniform.update(scene.planet_xform(), queue);
    }

    pub fn render(&self, render_pass: &mut RenderPass) {
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.camera_bind_group, &[]);
        render_pass.set_bind_group(1, &self.xform_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertices.slice(..));
        render_pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        render_pass.draw_indexed(0..self.num_indices, 0, 0..1);
    }
}
