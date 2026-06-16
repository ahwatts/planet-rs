use bytemuck::NoUninit;
use wgpu::{
    Buffer, BufferUsages, Device, Queue,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::camera::Camera;

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
pub struct CameraUniformData {
    view: [[f32; 4]; 4],
    view_inv: [[f32; 4]; 4],
    proj: [[f32; 4]; 4],
}

impl CameraUniformData {
    pub fn new(camera: &Camera) -> Self {
        Self {
            view: camera.view_matrix().into(),
            view_inv: camera.inverse_view_matrix().into(),
            proj: camera.projection_matrix().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view = camera.view_matrix().into();
        self.view_inv = camera.inverse_view_matrix().into();
        self.proj = camera.projection_matrix().into();
    }
}

pub struct CameraUniform {
    data: CameraUniformData,
    buffer: Buffer,
}

impl CameraUniform {
    pub fn new(device: &Device, camera: &Camera) -> Self {
        let data = CameraUniformData::new(camera);

        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Camera uniform buffer"),
            contents: bytemuck::cast_slice(&[data]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        Self { data, buffer }
    }

    pub fn update(&mut self, camera: &Camera, queue: &Queue) {
        self.data.update_view_proj(camera);
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&[self.data]));
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }
}
