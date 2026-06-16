use cgmath::Vector3;
use rand::distr::{Distribution, Uniform};

use crate::models::icosphere;

#[derive(Clone, Debug)]
pub struct OceanVertex {
    pub position: Vector3<f32>,
    pub normal: Vector3<f32>,
}

pub struct Ocean {
    vertices: Vec<OceanVertex>,
    indices: Vec<u32>,
}

impl Ocean {
    pub fn new(radius: f32, refinements: u32) -> Self {
        let mut rng = rand::rng();
        let distr = Uniform::new(0.995, 1.005).unwrap();
        let mut pne = icosphere(radius, refinements);
        for pos in pne.positions.iter_mut() {
            *pos *= distr.sample(&mut rng);
        }
        let normals = pne.compute_normals();

        Self {
            vertices: pne
                .positions
                .into_iter()
                .zip(normals)
                .map(|(position, normal)| OceanVertex { position, normal })
                .collect(),
            indices: pne.elements.iter().map(|&e| e as u32).collect(),
        }
    }

    pub fn vertices(&self) -> &Vec<OceanVertex> {
        &self.vertices
    }

    pub fn indices(&self) -> &Vec<u32> {
        &self.indices
    }
}
