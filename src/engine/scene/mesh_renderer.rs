
use super::Mesh;

/// Компонент, отвечающий за отображение геометрии объекта.
#[derive(Clone, Debug)]
pub struct MeshRenderer {
    mesh: Mesh,
}

impl MeshRenderer {
    /// Создаёт компонент отображения с указанной геометрией.
    pub fn new(mesh: Mesh) -> Self {
        Self { mesh }
    }

    /// Возвращает геометрию для Renderer.
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    /// Возвращает изменяемую геометрию.
    pub fn mesh_mut(&mut self) -> &mut Mesh {
        &mut self.mesh
    }
}
