use cgmath::{Decomposed, Matrix3, Matrix4, Quaternion, Vector3, Zero};

pub struct Transform {
    pub position: Vector3<f32>,
    pub rotation: Quaternion<f32>,
    pub scale: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vector3::zero(),
            rotation: Quaternion::new(1.0, 0.0, 0.0, 0.0),
            scale: 1.0,
        }
    }
}

impl Transform {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Default::default()
    }

    pub fn model_matrix(&self) -> Matrix4<f32> {
        let dec = Decomposed {
            disp: self.position,
            rot: self.rotation,
            scale: self.scale,
        };
        dec.into()
    }

    pub fn normal_matrix(&self) -> Matrix3<f32> {
        let rot: Matrix3<f32> = self.rotation.into();
        let scale = Matrix3::from_scale(self.scale);
        rot * scale
    }
}
