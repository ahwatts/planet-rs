use cgmath::{InnerSpace, Vector3};

use crate::models::icosphere;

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
    pub fn new(radius: f32, refinements: u32) -> Self {
        let pne = icosphere(radius, refinements);
        let rv = Self {
            vertices: pne
                .positions
                .into_iter()
                .map(|position| TerrainVertex {
                    position,
                    normal: position.normalize(),
                })
                .collect(),
            indices: pne.elements.iter().map(|&e| e as u32).collect(),
        };
        rv
    }

    pub fn vertices(&self) -> &Vec<TerrainVertex> {
        &self.vertices
    }

    pub fn indices(&self) -> &Vec<u32> {
        &self.indices
    }
}
