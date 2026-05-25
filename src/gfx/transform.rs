use bytemuck::NoUninit;
use wgpu::{
    Buffer, BufferUsages, Device, Queue,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::transform::Transform;

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
pub struct TransformUniformData {
    model: [[f32; 4]; 4],
    normal: [[f32; 3]; 3],
    padding: [u8; 12],
}

impl TransformUniformData {
    pub fn new(xform: &Transform) -> Self {
        Self {
            model: xform.model_matrix().into(),
            normal: xform.normal_matrix().into(),
            padding: [0; 12],
        }
    }

    pub fn update(&mut self, xform: &Transform) {
        self.model = xform.model_matrix().into();
        self.normal = xform.normal_matrix().into();
    }
}

pub struct TransformUniform {
    #[allow(unused)]
    data: TransformUniformData,
    #[allow(unused)]
    buffer: Buffer,
}

impl TransformUniform {
    pub fn new(device: &Device, xform: &Transform) -> Self {
        let data = TransformUniformData::new(xform);

        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Camera uniform buffer"),
            contents: bytemuck::cast_slice(&[data]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        Self { data, buffer }
    }

    #[allow(unused)]
    pub fn update(&mut self, xform: &Transform, queue: &Queue) {
        self.data.update(xform);
        queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&[self.data]));
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }
}
