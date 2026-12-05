
use glam::Vec3;

/// Компонент направленного источника света.
///
/// Направление обозначает направление распространения
/// световых лучей, как в текущем Phong Shader.
#[derive(Clone, Debug)]
pub struct DirectionalLight {
    /// Направление распространения света.
    pub direction: Vec3,

    /// Цвет источника света.
    pub color: Vec3,

    /// Сила фонового освещения.
    pub ambient_strength: f32,

    /// Сила зеркального блика.
    pub specular_strength: f32,

    /// Степень концентрации зеркального блика.
    pub shininess: f32,

    /// Сила рассеянного освещения.
    pub diffuse_strength: f32,
}

impl DirectionalLight {
    /// Создаёт направленный источник света
    /// с параметрами по умолчанию.
    pub fn new() -> Self {
        Self::default()
    }

    /// Создаёт источник с заданными направлением и цветом.
    pub fn with_color(
        direction: Vec3,
        color: Vec3,
    ) -> Self {
        Self {
            direction: direction.normalize_or_zero(),
            color,
            ..Self::default()
        }
    }
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            // Изменено направление света для проверки бликов.
            direction: Vec3::new(-0.5, -1.0, 0.4),

            color: Vec3::ONE,

            ambient_strength: 0.18,
            specular_strength: 0.45,
            shininess: 32.0,
            diffuse_strength: 1.0,
        }
    }
}
