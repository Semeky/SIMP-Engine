
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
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

        for position in corners {
            vertices.push(MeshVertex {
                position,
                normal,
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
                [ 0.5, -0.5, -0.5],
                [ 0.5,  0.5, -0.5],
                [-0.5,  0.5, -0.5],
            ],
            [0.0, 0.0, -1.0],
        );

        // Задняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [ 0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
                [-0.5,  0.5, 0.5],
                [ 0.5,  0.5, 0.5],
            ],
            [0.0, 0.0, 1.0],
        );

        // Левая грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, -0.5,  0.5],
                [-0.5, -0.5, -0.5],
                [-0.5,  0.5, -0.5],
                [-0.5,  0.5,  0.5],
            ],
            [-1.0, 0.0, 0.0],
        );

        // Правая грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [0.5, -0.5, -0.5],
                [0.5, -0.5,  0.5],
                [0.5,  0.5,  0.5],
                [0.5,  0.5, -0.5],
            ],
            [1.0, 0.0, 0.0],
        );

        // Верхняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, 0.5, -0.5],
                [ 0.5, 0.5, -0.5],
                [ 0.5, 0.5,  0.5],
                [-0.5, 0.5,  0.5],
            ],
            [0.0, 1.0, 0.0],
        );

        // Нижняя грань
        Self::add_face(
            &mut vertices,
            &mut indices,
            [
                [-0.5, -0.5,  0.5],
                [ 0.5, -0.5,  0.5],
                [ 0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
            ],
            [0.0, -1.0, 0.0],
        );

        Self {
            vertices,
            indices,
        }
    }
}
