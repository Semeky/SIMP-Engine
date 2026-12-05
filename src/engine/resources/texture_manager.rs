
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::texture::Texture;

/// Хранилище загруженных текстур.
#[derive(Default)]
pub struct TextureManager {
    textures: HashMap<PathBuf, Texture>,
}

impl TextureManager {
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

        Ok(self.textures.get(&path).unwrap())
    }

    /// Получает ранее загруженную текстуру.
    pub fn get(
        &self,
        path: impl AsRef<Path>,
    ) -> Option<&Texture> {
        self.textures.get(path.as_ref())
    }

    /// Количество загруженных текстур.
    pub fn count(&self) -> usize {
        self.textures.len()
    }

    /// Очищает хранилище текстур.
    pub fn clear(&mut self) {
        self.textures.clear();
    }
}
