
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use glam::Vec3;

use crate::engine::resources::model_loader::{
    LoadedMaterial,
    ModelLoader,
};
use crate::engine::resources::texture_manager::TextureManager;
use crate::engine::scene::mesh::Mesh;
use crate::engine::scene::Material;

/// Хранилище общих ресурсов мешей движка.
#[derive(Default)]
pub struct MeshManager {
    meshes: HashMap<String, Arc<Mesh>>,
    materials: HashMap<String, LoadedMaterial>,
}

impl MeshManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Добавляет меш в хранилище.
    pub fn add(&mut self, name: impl Into<String>, mesh: Mesh) {
        self.meshes.insert(name.into(), Arc::new(mesh));
    }

    /// Возвращает общий меш по имени.
    pub fn get(&self, name: &str) -> Option<Arc<Mesh>> {
        self.meshes.get(name).cloned()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.meshes.contains_key(name)
    }

    /// Удаляет меш и связанный с ним материал.
    pub fn remove(&mut self, name: &str) -> bool {
        self.materials.remove(name);
        self.meshes.remove(name).is_some()
    }

    pub fn count(&self) -> usize {
        self.meshes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    pub fn clear(&mut self) {
        self.meshes.clear();
        self.materials.clear();
    }

    /// Создаёт и регистрирует куб.
    pub fn create_cube(&mut self, name: impl Into<String>) {
        self.add(name, Mesh::cube());
    }

    /// Создаёт и регистрирует сферу.
    pub fn create_sphere(&mut self, name: impl Into<String>) {
        self.add(name, Mesh::sphere());
    }

    /// Возвращает исходный материал, загруженный из модели.
    pub fn get_material(&self, name: &str) -> Option<&LoadedMaterial> {
        self.materials.get(name)
    }

    /// Создаёт матовый Material из материала импортированной модели.
    pub fn create_material_for_mesh(
        &self,
        mesh_name: &str,
    ) -> Option<Material> {
        let loaded_material = self.materials.get(mesh_name)?;

        let color = loaded_material.base_color;

        // Создаём материал без зеркального блика.
        let mut material = Material::with_properties(
            Vec3::new(
                color[0],
                color[1],
                color[2],
            ),
            0.0,
            1.0,
        );

        // Подключаем текстуру из GLB.
        if let Some(texture_index) = loaded_material.base_color_texture {
            let model_name = mesh_name.split("::").next()?;

            let texture_id = format!(
                "{}::Texture_{}",
                model_name,
                texture_index
            );

            material = material.with_texture(texture_id);
        }

        Some(material)
    }

    /// Загружает модель GLTF/GLB и регистрирует её ресурсы.
    pub fn load_model(
        &mut self,
        name: impl Into<String>,
        path: impl AsRef<Path>,
        texture_manager: &mut TextureManager,
    ) -> Result<Vec<String>, String> {
        let name = name.into();

        let loaded_model = ModelLoader::load(path)?;

        // Регистрируем текстуры модели.
        for texture in loaded_model.textures {
            let texture_id = format!(
                "{}::{}",
                name,
                texture.name
            );

            texture_manager.add_from_rgba(
                texture_id,
                texture.width,
                texture.height,
                texture.pixels,
            )?;
        }

        let mut registered_names = Vec::new();

        // Регистрируем меши и их материалы.
        for loaded_mesh in loaded_model.meshes {
            let resource_name = format!(
                "{}::{}",
                name,
                loaded_mesh.name
            );

            self.add(
                resource_name.clone(),
                loaded_mesh.mesh,
            );

            if let Some(material) = loaded_mesh.material {
                self.materials.insert(
                    resource_name.clone(),
                    material,
                );
            }

            registered_names.push(resource_name);
        }

        Ok(registered_names)
    }
}
