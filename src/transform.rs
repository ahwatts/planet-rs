use cgmath::{Basis3, Decomposed, Matrix3, Matrix4, Quaternion, Vector3, Zero};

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
        let basis = Basis3::from_quaternion(&self.rotation);
        basis.into()
    }
}

#[cfg(test)]
mod tests {
    use cgmath::{Deg, Matrix3, Quaternion, Rotation3, SquareMatrix};

    use crate::transform::Transform;

    #[test]
    fn test_inverse_transpose() {
        let mut xform = Transform::new();
        xform.rotation = Quaternion::from_angle_x(Deg(30.0));
        let mut inv_transp: Matrix3<f32> = xform.normal_matrix().invert().unwrap();
        inv_transp.transpose_self();
        assert_eq!(xform.normal_matrix(), inv_transp);
    }
}
