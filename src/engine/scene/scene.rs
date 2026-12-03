
use glam::Vec3;

use super::{GameObject, Mesh, Transform};

#[derive(Default)]
pub struct Scene {
    pub objects: Vec<GameObject>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn add(&mut self, object: GameObject) {
        self.objects.push(object);
    }

    pub fn demo_scene() -> Self {
        let mut scene = Self::new();

        // Все кубы стоят на одной линии,
        // перпендикулярной направлению взгляда камеры.

        let mut left = Transform::new(
            Vec3::new(-1.6, 0.0, 1.2),
        );

        let mut center = Transform::new(
            Vec3::ZERO,
        );

        let mut right = Transform::new(
            Vec3::new(1.6, 0.0, -1.2),
        );

        // Одинаковый размер
        left.scale = Vec3::splat(0.75);
        center.scale = Vec3::splat(0.75);
        right.scale = Vec3::splat(0.75);

        // Одинаковый поворот
        left.rotation = Vec3::ZERO;
        center.rotation = Vec3::ZERO;
        right.rotation = Vec3::ZERO;

        scene.add(GameObject::new("Left Cube", Mesh::cube(), left));
        scene.add(GameObject::new("Center Cube", Mesh::cube(), center));
        scene.add(GameObject::new("Right Cube", Mesh::cube(), right));

        scene
    }
}
