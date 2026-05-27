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

    // normal: [[f32; 3]; 3],

    // normal_col1: [f32; 3],
    // padding1: [u8; 4],
    // normal_col2: [f32; 3],
    // padding2: [u8; 4],
    // normal_col3: [f32; 3],
    // padding3: [u8; 4],
 }

impl TransformUniformData {
    pub fn new(xform: &Transform) -> Self {
        // let normal_matrix = xform.normal_matrix();
        Self {
            model: xform.model_matrix().into(),

            // normal: xform.normal_matrix().into(),

            // normal_col1: normal_matrix[0].into(),
            // padding1: [0; 4],
            // normal_col2: normal_matrix[1].into(),
            // padding2: [0; 4],
            // normal_col3: normal_matrix[2].into(),
            // padding3: [0; 4],
        }
    }

    pub fn update(&mut self, xform: &Transform) {
        self.model = xform.model_matrix().into();
        // self.normal = xform.normal_matrix().into();

        // let normal_matrix = xform.normal_matrix();
        // self.normal_col1 = normal_matrix[0].into();
        // self.normal_col2 = normal_matrix[1].into();
        // self.normal_col3 = normal_matrix[2].into();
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
            label: Some("Transform uniform buffer"),
            contents: bytemuck::cast_slice(&[data]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        Self { data, buffer }
    }

    #[allow(unused)]
    pub fn update(&mut self, xform: &Transform, queue: &Queue) {
        self.data.update(xform);
        queue.write_buffer(
            &self.buffer,
            0,
            &bytemuck::cast_slice(&[self.data]),
        );
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }
}
