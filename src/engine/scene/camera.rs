
use glam::{EulerRot, Mat4, Quat, Vec3};

use super::Transform;

/// Компонент камеры.
///
/// Положение и направление взгляда берутся из Transform объекта.
/// Камера сохраняет мировую вертикальную ось, чтобы избежать крена.
#[derive(Clone, Debug)]
pub struct Camera {
    fov_y: f32,
    near: f32,
    far: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            fov_y: 45.0_f32.to_radians(),
            near: 0.1,
            far: 100.0,
        }
    }

    pub fn with_perspective(
        fov_y_degrees: f32,
        near: f32,
        far: f32,
    ) -> Self {
        let near = near.max(0.001);

        Self {
            fov_y: fov_y_degrees
                .clamp(1.0, 179.0)
                .to_radians(),
            near,
            far: far.max(near + 0.001),
        }
    }

    /// Направление взгляда камеры.
    pub fn forward(&self, transform: &Transform) -> Vec3 {
        let rotation = Quat::from_euler(
            EulerRot::XYZ,
            transform.rotation.x,
            transform.rotation.y,
            transform.rotation.z,
        );

        (rotation * Vec3::NEG_Z).normalize()
    }

    /// Матрица вида с фиксированной мировой вертикалью.
    pub fn view_matrix(&self, transform: &Transform) -> Mat4 {
        let forward = self.forward(transform);

        Mat4::look_to_rh(
            transform.position,
            forward,
            Vec3::Y,
        )
    }

    /// Матрица перспективной проекции.
    pub fn projection_matrix(&self, aspect_ratio: f32) -> Mat4 {
        Mat4::perspective_rh(
            self.fov_y,
            aspect_ratio.max(0.001),
            self.near,
            self.far,
        )
    }

    /// Итоговая матрица камеры.
    pub fn view_projection_matrix(
        &self,
        transform: &Transform,
        aspect_ratio: f32,
    ) -> Mat4 {
        self.projection_matrix(aspect_ratio)
            * self.view_matrix(transform)
    }

    pub fn fov_y(&self) -> f32 {
        self.fov_y
    }

    pub fn near(&self) -> f32 {
        self.near
    }

    pub fn far(&self) -> f32 {
        self.far
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}
