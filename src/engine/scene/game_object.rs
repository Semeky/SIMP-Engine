
use std::sync::atomic::{AtomicU64, Ordering};

use glam::Vec3;

use crate::engine::resources::mesh_manager::MeshManager;

use super::{
    Component,
    ComponentStorage,
    Material,
    Mesh,
    MeshRenderer,
    Transform,
};

static NEXT_OBJECT_ID: AtomicU64 = AtomicU64::new(1);

fn generate_object_id() -> u64 {
    NEXT_OBJECT_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone)]
pub struct GameObject {
    pub id: u64,
    pub name: String,
    pub transform: Transform,
    components: ComponentStorage,
}

impl GameObject {
    /// Создаёт объект с MeshRenderer и стандартным материалом.
    pub fn new(
        name: impl Into<String>,
        mesh: Mesh,
        transform: Transform,
    ) -> Self {
        let mut object = Self::new_empty(name, transform);

        object.add_component(MeshRenderer::new(mesh));
        object.add_component(Material::default());

        object
    }

    /// Создаёт объект с мешем из MeshManager.
    pub fn from_mesh_manager(
        name: impl Into<String>,
        mesh_manager: &MeshManager,
        mesh_name: &str,
        transform: Transform,
    ) -> Result<Self, String> {
        let mesh = mesh_manager
            .get(mesh_name)
            .ok_or_else(|| {
                format!("Mesh '{}' not found in MeshManager", mesh_name)
            })?;

        let mesh_renderer = MeshRenderer::from_shared(mesh);

        Ok(Self::with_mesh_renderer(
            name,
            mesh_renderer,
            transform,
        ))
    }

    /// Создаёт пустой объект без компонентов.
    pub fn new_empty(
        name: impl Into<String>,
        transform: Transform,
    ) -> Self {
        Self {
            id: generate_object_id(),
            name: name.into(),
            transform,
            components: ComponentStorage::new(),
        }
    }

    /// Создаёт объект с заданным MeshRenderer.
    pub fn with_mesh_renderer(
        name: impl Into<String>,
        mesh_renderer: MeshRenderer,
        transform: Transform,
    ) -> Self {
        let mut object = Self::new_empty(name, transform);

        object.add_component(mesh_renderer);
        object.add_component(Material::default());

        object
    }

    /// Добавляет компонент или заменяет существующий компонент того же типа.
    pub fn add_component<T: Component>(&mut self, component: T) {
        self.components.add(component);
    }

    /// Получает компонент по типу.
    pub fn get_component<T: Component>(&self) -> Option<&T> {
        self.components.get::<T>()
    }

    /// Получает изменяемую ссылку на компонент.
    pub fn get_component_mut<T: Component>(&mut self) -> Option<&mut T> {
        self.components.get_mut::<T>()
    }

    /// Удаляет компонент.
    pub fn remove_component<T: Component>(&mut self) -> bool {
        self.components.remove::<T>()
    }

    /// Проверяет наличие компонента.
    pub fn has_component<T: Component>(&self) -> bool {
        self.components.has::<T>()
    }

    /// Возвращает количество компонентов.
    pub fn component_count(&self) -> usize {
        self.components.count()
    }

    /// Назначает объекту новый материал.
    pub fn set_material(&mut self, material: Material) {
        self.add_component(material);
    }

    /// Создаёт куб со стандартным материалом.
    pub fn cube(
        name: impl Into<String>,
        position: Vec3,
    ) -> Self {
        Self::new(
            name,
            Mesh::cube(),
            Transform::new(position),
        )
    }

    /// Возвращает уникальный ID объекта.
    pub fn id(&self) -> u64 {
        self.id
    }
}
