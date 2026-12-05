
use glam::Vec3;

/// Материал поверхности 3D-объекта.
#[derive(Clone, Debug)]
pub struct Material {
    /// Основной цвет материала.
    pub albedo: Vec3,

    /// Сила зеркального блика.
    pub specular_strength: f32,

    /// Концентрация зеркального блика.
    pub shininess: f32,

    /// Путь к файлу текстуры PNG или JPG.
    pub texture_path: Option<String>,
}

impl Material {
    /// Создаёт материал с заданным цветом.
    pub fn new(albedo: Vec3) -> Self {
        Self {
            albedo,
            ..Self::default()
        }
    }

    /// Создаёт материал с заданным цветом
    /// и параметрами зеркального отражения.
    pub fn with_properties(
        albedo: Vec3,
        specular_strength: f32,
        shininess: f32,
    ) -> Self {
        Self {
            albedo,
            specular_strength: specular_strength.max(0.0),
            shininess: shininess.max(1.0),
            texture_path: None,
        }
    }

    /// Назначает материалу текстуру PNG или JPG.
    pub fn with_texture(mut self, path: impl Into<String>) -> Self {
        self.texture_path = Some(path.into());
        self
    }

    /// Убирает текстуру материала.
    pub fn without_texture(mut self) -> Self {
        self.texture_path = None;
        self
    }
}

impl Default for Material {
    fn default() -> Self {
        Self {
            albedo: Vec3::new(0.2, 0.7, 1.0),
            specular_strength: 0.45,
            shininess: 32.0,
            texture_path: None,
        }
    }
}
