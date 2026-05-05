use bytemuck::NoUninit;
use cgmath::{Matrix4, SquareMatrix};

use crate::camera::Camera;

#[repr(C)]
#[derive(Clone, Copy, Debug, NoUninit)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        Self {
            view_proj: Matrix4::identity().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.build_view_projection_matrix().into();
    }
}
