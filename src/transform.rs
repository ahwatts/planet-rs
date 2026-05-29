use cgmath::{Matrix3, Matrix4, Quaternion, Vector3, Zero};

pub struct Transform {
    pub position: Vector3<f32>,
    pub orientation: Quaternion<f32>,
    pub scale: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self::new()
    }
}

impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vector3::zero(),
            orientation: Quaternion::new(1.0, 0.0, 0.0, 0.0),
            scale: 1.0,
        }
    }

    pub fn model_matrix(&self) -> Matrix4<f32> {
        let mut xform = Matrix4::from_scale(self.scale);
        xform = Matrix4::from(self.orientation) * xform;
        xform = Matrix4::from_translation(self.position) * xform;
        xform
    }

    pub fn normal_matrix(&self) -> Matrix3<f32> {
        // Ignoring the scale, since normals are, well, normalized, and the
        // inverse transpose of just the rotation is a no-op, so we're left with
        // just this.
        Matrix3::from(self.orientation)
    }
}
