use std::{mem, sync::Arc};

use bytemuck::NoUninit;
use wgpu::{
    Buffer, BufferAddress, BufferUsages, Device, VertexAttribute, VertexBufferLayout, VertexFormat,
    VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::terrain::Terrain;

pub struct TerrainRenderer {
    device: Arc<Device>,
    vertices: Option<Buffer>,
    indices: Option<Buffer>,
    num_indices: u32,
    // pipeline: RenderPipeline,
}

impl TerrainRenderer {
    pub fn new(device: Arc<Device>, terrain: &Terrain) -> Self {
        Self {
            device,
            vertices: None,
            indices: None,
            num_indices: terrain.indices().len() as u32,
        }
    }

    pub fn set_geometry(&mut self, geometry: &Terrain) {
        let vertices: Vec<TerrainBufferVertex> = geometry
            .vertices()
            .iter()
            .map(|v| TerrainBufferVertex {
                position: [v.position.x, v.position.y, v.position.z],
                normal: [v.normal.x, v.normal.y, v.normal.z],
            })
            .collect();

        self.vertices = Some(self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Vertex buffer"),
            contents: bytemuck::cast_slice(vertices.as_slice()),
            usage: BufferUsages::VERTEX,
        }));
        self.indices = Some(self.device.create_buffer_init(&BufferInitDescriptor {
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
