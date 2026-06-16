use cgmath::{
    Deg, InnerSpace, Matrix4, Point3, Quaternion, Rad, Rotation3, Transform, Vector3, Vector4,
};

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: Matrix4<f32> = Matrix4::from_cols(
    Vector4::new(1.0, 0.0, 0.0, 0.0),
    Vector4::new(0.0, 1.0, 0.0, 0.0),
    Vector4::new(0.0, 0.0, 0.5, 0.0),
    Vector4::new(0.0, 0.0, 0.5, 1.0),
);

pub struct Camera {
    pub eye: Point3<f32>,
    pub target: Point3<f32>,
    pub up: Vector3<f32>,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    pub fn view_matrix(&self) -> Matrix4<f32> {
        Matrix4::look_at_rh(self.eye, self.target, self.up)
    }

    pub fn inverse_view_matrix(&self) -> Matrix4<f32> {
        self.view_matrix().inverse_transform().unwrap()
    }

    pub fn projection_matrix(&self) -> Matrix4<f32> {
        OPENGL_TO_WGPU_MATRIX
            * cgmath::perspective(Deg(self.fovy), self.aspect, self.znear, self.zfar)
    }

    pub fn rotate<T: Into<Rad<f32>> + Copy>(&mut self, dtheta: T, dphi: T) {
        let unit_y = Vector3::unit_y();
        let mut cam_dir = self.eye - self.target;
        let radius = cam_dir.magnitude();
        cam_dir = cam_dir.normalize();

        cam_dir = Quaternion::from_angle_y(dtheta.into()) * cam_dir;

        let horizontal = unit_y.cross(cam_dir).normalize();
        cam_dir = Quaternion::from_axis_angle(horizontal, dphi.into()) * cam_dir;

        let angle = cam_dir.dot(unit_y);
        if !(-0.99863..=0.99863).contains(&angle) {
            cam_dir = Quaternion::from_axis_angle(horizontal, -(dphi.into())) * cam_dir;
        }

        self.eye = self.target + cam_dir * radius;
    }
}
