use bytemuck::NoUninit;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, Buffer, BufferUsages, Device, ShaderStages,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::camera::Camera;

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
pub struct CameraUniformData([[f32; 4]; 4]);

impl CameraUniformData {
    pub fn new(camera: &Camera) -> Self {
        Self(camera.build_view_projection_matrix().into())
    }

    // pub fn update_view_proj(&mut self, camera: &Camera) {
    //     self.0 = camera.build_view_projection_matrix().into();
    // }
}

pub struct CameraUniform {
    #[allow(unused)]
    data: CameraUniformData,
    #[allow(unused)]
    buffer: Buffer,
    bind_group: BindGroup,
    bind_group_layout: BindGroupLayout,
}

impl CameraUniform {
    pub fn new(device: &Device, camera: &Camera) -> Self {
        let data = CameraUniformData::new(camera);

        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Camera uniform buffer"),
            contents: bytemuck::cast_slice(&[data]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Camera bind group layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                ty: BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Camera bind group"),
            layout: &bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            data,
            buffer,
            bind_group,
            bind_group_layout,
        }
    }

    pub fn bind_group(&self) -> &BindGroup {
        &self.bind_group
    }

    pub fn bind_group_layout(&self) -> &BindGroupLayout {
        &self.bind_group_layout
    }
}
