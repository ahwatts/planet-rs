use std::{cmp, collections::HashMap};

use cgmath::{BaseFloat, InnerSpace, Vector3, Zero, num_traits::NumCast};

#[derive(Clone)]
pub struct PositionsAndElements<F: BaseFloat> {
    pub positions: Vec<Vector3<F>>,
    pub elements: Vec<usize>,
}

impl<F: BaseFloat> PositionsAndElements<F> {
    fn refine(&self) -> Self {
        let mut rv = PositionsAndElements {
            positions: self.positions.clone(),
            elements: Vec::new(),
        };

        // We're subdividing the triangle with elements e1 - e2 - e3 by creating
        // new positions with element indices e12, e23, and e13. This looks like:
        //
        //        e1
        //      /    \
        //     e13 - e12
        //    /   \  /   \
        //   e3 - e23 -  e2
        //
        // So the new trianges are then:
        //    e1 - e12 - e13
        //    e12 - e2 - e23
        //    e13 - e12 - e23
        //    e13 - e23 - e3

        // So that we don't wind up creating e12, e23, and e13 more than once,
        // we store them in edge_map, indexed to the vertex indices that they
        // split.
        let mut edge_map = HashMap::new();

        let (triangles, _) = self.elements.as_slice().as_chunks::<3>();
        for [el1, el2, el3] in triangles {
            let p1 = &self.positions[*el1];
            let p2 = &self.positions[*el2];
            let p3 = &self.positions[*el3];

            let edk12 = edge_key(*el1, *el2);
            let el12: usize = *edge_map.entry(edk12).or_insert_with(|| {
                rv.positions.push((p1 + p2) * F::from(0.5).unwrap());
                rv.positions.len() - 1
            });

            let edk23 = edge_key(*el2, *el3);
            let el23: usize = *edge_map.entry(edk23).or_insert_with(|| {
                rv.positions.push((p2 + p3) * F::from(0.5).unwrap());
                rv.positions.len() - 1
            });

            let edk13 = edge_key(*el1, *el3);
            let el13: usize = *edge_map.entry(edk13).or_insert_with(|| {
                rv.positions.push((p1 + p3) * F::from(0.5).unwrap());
                rv.positions.len() - 1
            });

            rv.elements.push(*el1);
            rv.elements.push(el12);
            rv.elements.push(el13);

            rv.elements.push(el12);
            rv.elements.push(*el2);
            rv.elements.push(el23);

            rv.elements.push(el13);
            rv.elements.push(el12);
            rv.elements.push(el23);

            rv.elements.push(el13);
            rv.elements.push(el23);
            rv.elements.push(*el3);
        }

        rv
    }

    pub fn compute_normals(&self) -> Vec<Vector3<F>> {
        // Build up an adjacency map
        let mut adj_map = HashMap::new();
        for (tid, es) in self.elements.as_slice().chunks_exact(3).enumerate() {
            let base_elem = 3 * tid;
            adj_map
                .entry(es[0])
                .or_insert_with(Vec::new)
                .push(base_elem);
            adj_map
                .entry(es[1])
                .or_insert_with(Vec::new)
                .push(base_elem);
            adj_map
                .entry(es[2])
                .or_insert_with(Vec::new)
                .push(base_elem);
        }

        let mut normals = vec![Vector3::zero(); self.positions.len()];
        for (vid, n) in normals.iter_mut().enumerate() {
            for tid in adj_map.get(&vid).unwrap() {
                let vid1 = self.elements[*tid];
                let vid2 = self.elements[tid + 1];
                let vid3 = self.elements[tid + 2];
                let v1 = &self.positions[vid1];
                let v2 = &self.positions[vid2];
                let v3 = &self.positions[vid3];

                let cross = (v2 - v1).cross(v3 - v1);
                let face_normal = cross.normalize();
                let area = cross.magnitude();

                let mut s1 = Vector3::zero();
                let mut s2 = Vector3::zero();
                if vid == vid1 {
                    s1 = v1 - v2;
                    s2 = v1 - v3;
                } else if vid == vid2 {
                    s1 = v2 - v1;
                    s2 = v2 - v3;
                } else if vid == vid3 {
                    s1 = v3 - v1;
                    s2 = v3 - v2;
                }
                let angle = (s1.dot(s2) / s1.magnitude() / s2.magnitude()).acos();

                *n += face_normal * area * angle;
            }

            *n = n.normalize();
        }

        normals
    }
}

pub fn icosahedron<F: BaseFloat>() -> PositionsAndElements<F> {
    PositionsAndElements {
        positions: Vec::from_iter(
            ICOSAHEDRON_VERTICES
                .iter()
                .map(|v| v.map(|n| NumCast::from(n).unwrap_or(F::zero()))),
        ),
        elements: Vec::from(ICOSAHEDRON_ELEMS),
    }
}

pub fn icosphere<F: BaseFloat>(radius: F, refinements: u32) -> PositionsAndElements<F> {
    let mut rv = icosahedron();

    for _ in 0..refinements {
        rv = rv.refine();
    }

    for pos in rv.positions.iter_mut() {
        *pos = pos.normalize() * radius;
    }

    rv
}

const PHI: f64 = std::f64::consts::GOLDEN_RATIO;

#[rustfmt::skip]
pub const ICOSAHEDRON_VERTICES: &[Vector3<f64>] = &[
    Vector3::new( 1.0,  PHI, 0.0), // 0
    Vector3::new(-1.0,  PHI, 0.0), // 1
    Vector3::new( 1.0, -PHI, 0.0), // 2
    Vector3::new(-1.0, -PHI, 0.0), // 3

    Vector3::new( PHI, 0.0,  1.0), // 4
    Vector3::new( PHI, 0.0, -1.0), // 5
    Vector3::new(-PHI, 0.0,  1.0), // 6
    Vector3::new(-PHI, 0.0, -1.0), // 7

    Vector3::new( 0.0,  1.0,  PHI), // 8
    Vector3::new( 0.0, -1.0,  PHI), // 9
    Vector3::new( 0.0,  1.0, -PHI), // 10
    Vector3::new( 0.0, -1.0, -PHI), // 11
];

#[rustfmt::skip]
pub const ICOSAHEDRON_ELEMS: &[usize] = &[
    1, 7, 6,
    1, 6, 8,
    1, 8, 0,
    1, 0, 10,
    1, 10, 7,
    7, 3, 6,
    6, 3, 9,
    6, 9, 8,
    8, 9, 4,
    8, 4, 0,
    0, 4, 5,
    0, 5, 10,
    10, 5, 11,
    10, 11, 7,
    7, 11, 3,
    3, 2, 9,
    9, 2, 4,
    4, 2, 5,
    5, 2, 11,
    11, 2, 3,
];

fn edge_key(el1: usize, el2: usize) -> (usize, usize) {
    (cmp::min(el1, el2), cmp::max(el1, el2))
}
