use bytemuck::NoUninit;
use wgpu::{
    Buffer, BufferUsages, Device, Queue,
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

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.0 = camera.build_view_projection_matrix().into();
    }
}

pub struct CameraUniform {
    #[allow(unused)]
    data: CameraUniformData,
    #[allow(unused)]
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
