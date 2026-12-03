
use glam::{Mat4, Vec3};

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,

    aspect_ratio: f32,
    fov_y: f32,
    near: f32,
    far: f32,
}

impl Camera {
    pub fn new(aspect_ratio: f32) -> Self {
        Self {
            // Камера находится сбоку и выше куба
            position: Vec3::new(3.0, 2.0, 4.0),

            // Направление взгляда на центр сцены
            yaw: -126.87_f32.to_radians(),
            pitch: -21.8_f32.to_radians(),

            aspect_ratio: aspect_ratio.max(0.001),
            fov_y: 45.0_f32.to_radians(),

            near: 0.1,
            far: 100.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_to_rh(
            self.position,
            self.forward(),
            Vec3::Y,
        )
    }

    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(
            self.fov_y,
            self.aspect_ratio,
            self.near,
            self.far,
        )
    }

    pub fn view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.aspect_ratio = width as f32 / height as f32;
    }
}
