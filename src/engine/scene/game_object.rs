use glam::Vec3;

use super::{Mesh, Transform};

#[derive(Clone, Debug)]
pub struct GameObject {
    pub name: String,
    pub mesh: Mesh,
    pub transform: Transform,
}

impl GameObject {
    pub fn new(
        name: impl Into<String>,
        mesh: Mesh,
        transform: Transform,
    ) -> Self {
        Self {
            name: name.into(),
            mesh,
            transform,
        }
    }

    pub fn cube(name: impl Into<String>, position: Vec3) -> Self {
        Self::new(
            name,
            Mesh::cube(),
            Transform::new(position),
        )
    }
}