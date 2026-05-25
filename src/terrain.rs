use cgmath::Vector3;

use crate::{models::icosphere, noise::PerlinNoise3d};

#[derive(Clone, Debug)]
pub struct TerrainVertex {
    pub position: Vector3<f32>,
    pub normal: Vector3<f32>,
}

#[derive(Clone)]
pub struct Terrain {
    vertices: Vec<TerrainVertex>,
    indices: Vec<u32>,
}

impl Terrain {
    pub fn new(radius: f32, refinements: u32, noise: &PerlinNoise3d<f32>) -> Self {
        let mut pne = icosphere(radius, refinements);

        for pos in pne.positions.iter_mut() {
            let n = noise.noise(pos.x, pos.y, pos.z);
            *pos *= n / 8.0 + 1.0;
        }
        let normals = pne.compute_normals();

        Self {
            vertices: pne
                .positions.into_iter()
                .zip(normals.into_iter())
                .map(|(position, normal)| TerrainVertex {
                    position,
                    normal,
                })
                .collect(),
            indices: pne.elements.iter().map(|&e| e as u32).collect(),
        }
    }

    pub fn vertices(&self) -> &Vec<TerrainVertex> {
        &self.vertices
    }

    pub fn indices(&self) -> &Vec<u32> {
        &self.indices
    }
}
