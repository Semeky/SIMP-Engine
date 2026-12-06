
use std::path::{Path, PathBuf};

/// Загруженное изображение текстуры.
#[derive(Clone, Debug)]
pub struct Texture {
    path: PathBuf,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Texture {
    /// Загружает PNG или JPEG с диска.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();

        let image = image::open(path)
            .map_err(|error| {
                format!(
                    "Failed to load texture '{}': {}",
                    path.display(),
                    error
                )
            })?;

        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();

        Self::from_rgba(
            path.to_path_buf(),
            width,
            height,
            rgba.into_raw(),
        )
    }

    /// Создаёт текстуру из RGBA-пикселей в памяти.
    ///
    /// `path` — идентификатор ресурса, который может быть
    /// обычным путём или логическим именем текстуры.
    pub fn from_rgba(
        path: impl Into<PathBuf>,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err(
                "Texture dimensions must be greater than zero".to_string()
            );
        }

        let expected_size = (width as usize)
            .checked_mul(height as usize)
            .and_then(|size| size.checked_mul(4))
            .ok_or_else(|| {
                "Texture dimensions are too large".to_string()
            })?;

        if pixels.len() != expected_size {
            return Err(format!(
                "Invalid RGBA pixel data: expected {} bytes, got {}",
                expected_size,
                pixels.len()
            ));
        }

        Ok(Self {
            path: path.into(),
            width,
            height,
            pixels,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}
