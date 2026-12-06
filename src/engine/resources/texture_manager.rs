
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::texture::Texture;

/// Хранилище загруженных текстур.
#[derive(Default)]
pub struct TextureManager {
    textures: HashMap<PathBuf, Texture>,
}

impl TextureManager {
    /// Создаёт новый менеджер текстур.
    pub fn new() -> Self {
        Self::default()
    }

    /// Загружает текстуру или возвращает уже загруженную.
    pub fn load(
        &mut self,
        path: impl AsRef<Path>,
    ) -> Result<&Texture, String> {
        let path = path.as_ref().to_path_buf();

        if !self.textures.contains_key(&path) {
            let texture = Texture::load(&path)?;
            self.textures.insert(path.clone(), texture);
        }

        self.textures.get(&path).ok_or_else(|| {
            format!(
                "Texture '{}' was not found after loading",
                path.display()
            )
        })
    }

    /// Создаёт и регистрирует текстуру из RGBA-пикселей.
    ///
    /// Если текстура с таким идентификатором уже существует,
    /// возвращает ранее зарегистрированную текстуру.
    pub fn add_from_rgba(
        &mut self,
        id: impl Into<PathBuf>,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<&Texture, String> {
        let id = id.into();

        if !self.textures.contains_key(&id) {
            let texture = Texture::from_rgba(
                id.clone(),
                width,
                height,
                pixels,
            )?;

            self.textures.insert(id.clone(), texture);
        }

        self.textures.get(&id).ok_or_else(|| {
            format!(
                "Texture '{}' was not found after registration",
                id.display()
            )
        })
    }

    /// Получает ранее загруженную текстуру.
    pub fn get(&self, path: impl AsRef<Path>) -> Option<&Texture> {
        self.textures.get(path.as_ref())
    }

    /// Проверяет, загружена ли текстура.
    pub fn contains(&self, path: impl AsRef<Path>) -> bool {
        self.textures.contains_key(path.as_ref())
    }

    /// Удаляет текстуру из хранилища.
    pub fn remove(&mut self, path: impl AsRef<Path>) -> bool {
        self.textures.remove(path.as_ref()).is_some()
    }

    /// Возвращает количество загруженных текстур.
    pub fn count(&self) -> usize {
        self.textures.len()
    }

    /// Проверяет, пусто ли хранилище.
    pub fn is_empty(&self) -> bool {
        self.textures.is_empty()
    }

    /// Очищает хранилище текстур.
    pub fn clear(&mut self) {
        self.textures.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn create_test_texture() -> PathBuf {
        let unique_id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let path = std::env::temp_dir().join(format!(
            "simp_engine_test_texture_{}_{}.png",
            std::process::id(),
            unique_id
        ));

        let image = image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([255, 0, 0, 255]),
        );

        image.save(&path).expect("Failed to create test texture");

        path
    }

    #[test]
    fn manager_starts_empty() {
        let manager = TextureManager::new();

        assert!(manager.is_empty());
        assert_eq!(manager.count(), 0);
    }

    #[test]
    fn loads_texture_successfully() {
        let path = create_test_texture();
        let mut manager = TextureManager::new();

        let texture = manager.load(&path).expect("Texture should load");

        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 2);
        assert_eq!(manager.count(), 1);
        assert!(manager.contains(&path));

        manager.clear();
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn does_not_load_duplicate_texture() {
        let path = create_test_texture();
        let mut manager = TextureManager::new();

        let first = manager.load(&path).unwrap() as *const Texture;
        let second = manager.load(&path).unwrap() as *const Texture;

        assert_eq!(first, second);
        assert_eq!(manager.count(), 1);

        manager.clear();
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn gets_loaded_texture() {
        let path = create_test_texture();
        let mut manager = TextureManager::new();

        manager.load(&path).unwrap();

        let texture = manager.get(&path);

        assert!(texture.is_some());
        assert_eq!(texture.unwrap().width(), 2);

        manager.clear();
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn removes_texture() {
        let path = create_test_texture();
        let mut manager = TextureManager::new();

        manager.load(&path).unwrap();

        assert!(manager.remove(&path));
        assert!(!manager.contains(&path));
        assert_eq!(manager.count(), 0);
        assert!(!manager.remove(&path));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn clears_all_textures() {
        let first_path = create_test_texture();
        let second_path = create_test_texture();

        let mut manager = TextureManager::new();

        manager.load(&first_path).unwrap();
        manager.load(&second_path).unwrap();

        assert_eq!(manager.count(), 2);

        manager.clear();

        assert!(manager.is_empty());
        assert_eq!(manager.count(), 0);

        let _ = std::fs::remove_file(first_path);
        let _ = std::fs::remove_file(second_path);
    }

    #[test]
    fn returns_error_for_missing_texture() {
        let path = std::env::temp_dir().join(
            "simp_engine_texture_that_does_not_exist.png"
        );

        let mut manager = TextureManager::new();

        assert!(manager.load(&path).is_err());
        assert!(manager.is_empty());
    }

    #[test]
    fn adds_texture_from_rgba() {
        let mut manager = TextureManager::new();

        let pixels = [255, 0, 0, 255].repeat(4);

        let texture = manager
            .add_from_rgba(
                "glb::base_color",
                2,
                2,
                pixels,
            )
            .expect("In-memory texture should be registered");

        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 2);
        assert_eq!(manager.count(), 1);
        assert!(manager.contains("glb::base_color"));
    }
}
