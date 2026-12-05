
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u16>,
}

impl Mesh {
    fn add_face(
        vertices: &mut Vec<MeshVertex>,
        indices: &mut Vec<u16>,
        corners: [[f32; 3]; 4],
        normal: [f32; 3],
    ) {
        let base = vertices.len() as u16;

        let uvs = [
            [0.0, 1.0],
            [1.0, 1.0],
            [1.0, 0.0],
            [0.0, 0.0],
        ];

        for i in 0..4 {
            vertices.push(MeshVertex {
                position: corners[i],
                normal,
                uv: uvs[i],
            });
        }

        indices.extend_from_slice(&[
            base,
            base + 1,
            base + 2,
            base + 2,
            base + 3,
            base,
        ]);
    }

    pub fn cube() -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Передняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
            [0.0, 0.0, -1.0],
        );

        // Задняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
            ],
            [0.0, 0.0, 1.0],
        );

        // Левая грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, -0.5, 0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [-0.5, 0.5, 0.5],
            ],
            [-1.0, 0.0, 0.0],
        );

        // Правая грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
            ],
            [1.0, 0.0, 0.0],
        );

        // Верхняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
            [0.0, 1.0, 0.0],
        );

        // Нижняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
            ],
            [0.0, -1.0, 0.0],
        );

        Self {
            vertices,
            indices,
        }
    }

    /// Создаёт UV-сферу единичного диаметра.
    pub fn sphere() -> Self {
        Self::sphere_with_segments(32, 16)
    }

    /// Создаёт UV-сферу с заданным количеством сегментов.
    pub fn sphere_with_segments(
        longitude_segments: u32,
        latitude_segments: u32,
    ) -> Self {
        let longitude_segments = longitude_segments.max(3);
        let latitude_segments = latitude_segments.max(2);

        let vertex_count =
            (longitude_segments + 1) * (latitude_segments + 1);

        // Индексы хранятся в u16.
        assert!(
            vertex_count <= u16::MAX as u32,
            "Sphere has too many vertices for u16 indices"
        );

        let mut vertices = Vec::with_capacity(vertex_count as usize);

        let mut indices = Vec::with_capacity(
            (longitude_segments * latitude_segments * 6) as usize
        );

        let pi = std::f32::consts::PI;
        let tau = std::f32::consts::TAU;

        for latitude in 0..=latitude_segments {
            let v = latitude as f32 / latitude_segments as f32;
            let theta = v * pi;

            for longitude in 0..=longitude_segments {
                let u = longitude as f32 / longitude_segments as f32;
                let phi = u * tau;

                let x = -theta.sin() * phi.cos();
                let y = theta.cos();
                let z = theta.sin() * phi.sin();

                // Для сферы единичного диаметра радиус равен 0.5.
                let radius = 0.5;

                let normal = [x, y, z];

                let position = [
                    x * radius,
                    y * radius,
                    z * radius,
                ];

                vertices.push(MeshVertex {
                    position,
                    normal,
                    uv: [u, v],
                });
            }
        }

        for latitude in 0..latitude_segments {
            for longitude in 0..longitude_segments {
                let current =
                    latitude * (longitude_segments + 1) + longitude;

                let next = current + longitude_segments + 1;

                let a = current as u16;
                let b = next as u16;
                let c = (next + 1) as u16;
                let d = (current + 1) as u16;

                indices.extend_from_slice(&[
                    a, b, d,
                    b, c, d,
                ]);
            }
        }

        Self {
            vertices,
            indices,
        }
    }
}
