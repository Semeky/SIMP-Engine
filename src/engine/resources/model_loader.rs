
use std::path::Path;

use gltf::mesh::Mode;

use crate::engine::scene::mesh::{Mesh, MeshVertex};

/// Изображение, извлечённое из glTF или GLB.
#[derive(Clone, Debug)]
pub struct LoadedTexture {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Материал, извлечённый из glTF или GLB.
#[derive(Clone, Debug)]
pub struct LoadedMaterial {
    pub name: String,
    pub base_color: [f32; 4],
    pub base_color_texture: Option<usize>,
}

/// Меш вместе с назначенным ему материалом.
#[derive(Clone, Debug)]
pub struct LoadedMesh {
    pub name: String,
    pub mesh: Mesh,
    pub material: Option<LoadedMaterial>,
}

/// Результат загрузки модели.
#[derive(Clone, Debug)]
pub struct LoadedModel {
    pub meshes: Vec<LoadedMesh>,
    pub textures: Vec<LoadedTexture>,
}

/// Загружает геометрию и материалы моделей glTF и GLB.
pub struct ModelLoader;

impl ModelLoader {
    /// Загружает модель, её меши, материалы и изображения.
    pub fn load(path: impl AsRef<Path>) -> Result<LoadedModel, String> {
        let path = path.as_ref();

        let (document, buffers, images) =
            gltf::import(path).map_err(|error| {
                format!(
                    "Failed to load model '{}': {}",
                    path.display(),
                    error
                )
            })?;

        let mut loaded_meshes = Vec::new();
        let mut loaded_textures = Vec::new();

        // Извлекаем изображения в RGBA.
        for (image_index, image) in images.iter().enumerate() {
            let pixels = match image.format {
                gltf::image::Format::R8 => {
                    let mut rgba = Vec::with_capacity(
                        (image.width * image.height * 4) as usize
                    );

                    for &value in &image.pixels {
                        rgba.extend_from_slice(&[
                            value,
                            value,
                            value,
                            255,
                        ]);
                    }

                    rgba
                }

                gltf::image::Format::R8G8 => {
                    let mut rgba = Vec::with_capacity(
                        (image.width * image.height * 4) as usize
                    );

                    for pixel in image.pixels.chunks_exact(2) {
                        rgba.extend_from_slice(&[
                            pixel[0],
                            pixel[0],
                            pixel[0],
                            pixel[1],
                        ]);
                    }

                    rgba
                }

                gltf::image::Format::R8G8B8 => {
                    let mut rgba = Vec::with_capacity(
                        (image.width * image.height * 4) as usize
                    );

                    for pixel in image.pixels.chunks_exact(3) {
                        rgba.extend_from_slice(&[
                            pixel[0],
                            pixel[1],
                            pixel[2],
                            255,
                        ]);
                    }

                    rgba
                }

                gltf::image::Format::R8G8B8A8 => {
                    image.pixels.clone()
                }

                _ => {
                    return Err(format!(
                        "Model '{}' contains an unsupported image format",
                        path.display()
                    ));
                }
            };

            loaded_textures.push(LoadedTexture {
                name: format!("Texture_{}", image_index),
                width: image.width,
                height: image.height,
                pixels,
            });
        }

        // Загружаем геометрию и материал каждого primitive.
        for gltf_mesh in document.meshes() {
            let mesh_name = gltf_mesh
                .name()
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    format!("Mesh_{}", gltf_mesh.index())
                });

            for (primitive_index, primitive) in
                gltf_mesh.primitives().enumerate()
            {
                if primitive.mode() != Mode::Triangles {
                    return Err(format!(
                        "Model '{}' contains unsupported primitive mode",
                        path.display()
                    ));
                }

                let reader = primitive.reader(|buffer| {
                    Some(&buffers[buffer.index()])
                });

                let positions: Vec<[f32; 3]> = reader
                    .read_positions()
                    .ok_or_else(|| {
                        format!(
                            "Mesh '{}' has no vertex positions",
                            mesh_name
                        )
                    })?
                    .collect();

                if positions.is_empty() {
                    continue;
                }

                let normals: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|values| values.collect())
                    .unwrap_or_default();

                let uvs: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|values| values.into_f32().collect())
                    .unwrap_or_default();

                if !normals.is_empty() && normals.len() != positions.len() {
                    return Err(format!(
                        "Mesh '{}' has an invalid number of normals",
                        mesh_name
                    ));
                }

                if !uvs.is_empty() && uvs.len() != positions.len() {
                    return Err(format!(
                        "Mesh '{}' has an invalid number of UV coordinates",
                        mesh_name
                    ));
                }

                let mut vertices = Vec::with_capacity(positions.len());

                for index in 0..positions.len() {
                    vertices.push(MeshVertex {
                        position: positions[index],
                        normal: normals
                            .get(index)
                            .copied()
                            .unwrap_or([0.0, 1.0, 0.0]),
                        uv: uvs
                            .get(index)
                            .copied()
                            .unwrap_or([0.0, 0.0]),
                    });
                }

                let indices: Vec<u32> = reader
                    .read_indices()
                    .map(|values| values.into_u32().collect())
                    .unwrap_or_else(|| {
                        (0..positions.len() as u32).collect()
                    });

                if indices.iter().any(|&index| {
                    index as usize >= positions.len()
                }) {
                    return Err(format!(
                        "Mesh '{}' contains an out-of-range index",
                        mesh_name
                    ));
                }

                if indices.len() % 3 != 0 {
                    return Err(format!(
                        "Mesh '{}' has an invalid triangle index count",
                        mesh_name
                    ));
                }

                let indices: Vec<u16> = indices
                    .into_iter()
                    .map(|index| {
                        u16::try_from(index).map_err(|_| {
                            format!(
                                "Mesh '{}' exceeds the u16 index limit (65535 vertices)",
                                mesh_name
                            )
                        })
                    })
                    .collect::<Result<_, _>>()?;

                let mesh = Mesh {
                    vertices,
                    indices,
                };

                let gltf_material = primitive.material();
                let pbr = gltf_material.pbr_metallic_roughness();

                let base_color = pbr.base_color_factor();

                let base_color_texture = pbr
                    .base_color_texture()
                    .map(|info| info.texture().source().index());

                let material = LoadedMaterial {
                    name: gltf_material
                        .name()
                        .map(str::to_owned)
                        .unwrap_or_else(|| {
                            format!(
                                "Material_{}",
                                gltf_material.index().unwrap_or(0)
                            )
                        }),
                    base_color,
                    base_color_texture,
                };

                let primitive_name = format!(
                    "{}_Primitive_{}",
                    mesh_name,
                    primitive_index
                );

                loaded_meshes.push(LoadedMesh {
                    name: primitive_name,
                    mesh,
                    material: Some(material),
                });
            }
        }

        if loaded_meshes.is_empty() {
            return Err(format!(
                "Model '{}' contains no supported mesh geometry",
                path.display()
            ));
        }

        Ok(LoadedModel {
            meshes: loaded_meshes,
            textures: loaded_textures,
        })
    }
}
