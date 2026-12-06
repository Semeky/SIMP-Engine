
use std::sync::Arc;

use super::Mesh;

/// Компонент, отвечающий за отображение геометрии объекта.
#[derive(Clone, Debug)]
pub struct MeshRenderer {
    mesh: Arc<Mesh>,
}

impl MeshRenderer {
    /// Создаёт компонент с собственной геометрией.
    pub fn new(mesh: Mesh) -> Self {
        Self {
            mesh: Arc::new(mesh),
        }
    }

    /// Создаёт компонент с общим ресурсом из MeshManager.
    pub fn from_shared(mesh: Arc<Mesh>) -> Self {
        Self { mesh }
    }

    /// Возвращает геометрию для Renderer.
    pub fn mesh(&self) -> &Mesh {
        self.mesh.as_ref()
    }

    /// Возвращает общий ресурс геометрии.
    pub fn shared_mesh(&self) -> Arc<Mesh> {
        Arc::clone(&self.mesh)
    }

    /// Проверяет, используют ли два компонента один ресурс.
    pub fn shares_mesh_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.mesh, &other.mesh)
    }
}
