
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

        Ok(Self {
            path: path.to_path_buf(),
            width,
            height,
            pixels: rgba.into_raw(),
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
