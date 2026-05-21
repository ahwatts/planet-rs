#![allow(dead_code)]

use std::{f32::consts::PI, iter};

use cgmath::{InnerSpace, Vector2, Zero, vec2};
use rand::{distr::{Distribution, Uniform}, seq::SliceRandom};

pub struct PerlinNoise {
    permutations: [u8; 256],
    grads: [Vector2<f32>; 256],
}

impl PerlinNoise {
    pub fn new() -> Self {
        let mut permutations = [0; 256];
        let mut grads = [Vector2::zero(); 256];
        let mut rng = rand::rng();

        for (i, v) in permutations.iter_mut().enumerate() {
            *v = i as u8;
        }
        permutations.shuffle(&mut rng);

        let theta_gen = Uniform::new(0.0, 2.0*PI).unwrap();
        let zipper = iter::zip(
            grads.iter_mut(),
            theta_gen.sample_iter(&mut rng),
        );
        for (v, theta) in zipper {
            v.x = theta.cos();
            v.y = theta.sin();
        }

        Self {
            permutations,
            grads,
        }
    }

    pub fn noise2d(&self, x: f32, y: f32) -> f32 {
        dbg!((x, y));
        // min, max coordinates for the tile (x, y) is in.
        let xa = x.floor();
        let ya = y.floor();

        let i = (xa as usize) % 256;
        let j = (ya as usize) % 256;
        dbg!((i, j));

        let u = x - xa;
        let v = y - ya;
        dbg!((u, v));

        // lower left: from (xa, ya), gradient for (i, j)
        let ll_vec = vec2(u, v);
        let ll_hash = self.hash(i, j);
        let ll_grad = self.grads[ll_hash];
        let ll = ll_vec.dot(ll_grad);
        // dbg!(ll_vec, ll_hash, ll_grad, ll);

        // lower right from (xa + 1, ya), gradient (i + 1, j)
        let lr_vec = vec2(1.0 - u, v);
        let lr_hash = self.hash(i + 1, j);
        let lr_grad = self.grads[lr_hash];
        let lr = lr_vec.dot(lr_grad);
        // dbg!(lr_vec, lr_hash, lr_grad, lr);

        // Upper left: from (xa, ya + 1), gradient for (i, j + 1)
        let ul_vec = vec2(u, 1.0 - v);
        let ul_hash = self.hash(i, j + 1);
        let ul_grad = self.grads[ul_hash];
        let ul = ul_vec.dot(ul_grad);
        // dbg!(ul_vec, ul_hash, ul_grad, ll);

        // upper right from (xa + 1, ya + 1), gradient (i + 1, j + 1)
        let ur_vec = vec2(1.0 - u, 1.0 - v);
        let ur_hash = self.hash(i + 1, j + 1);
        let ur_grad = self.grads[ur_hash];
        let ur = ur_vec.dot(ur_grad);
        // dbg!(ur_vec, ur_hash, ur_grad, ur);


        // // indices of the tile grid.
        // let i: usize = NumCast::from(xf).unwrap();
        // let j: usize = NumCast::from(yf).unwrap();

        // // Smoothed coordinates within the tile.
        // let u = fade(x - xf);
        // let v = fade(y - yf);

        // let accum = T::zero();
        // for di in (0..2) {
        //     for dj in (0..2) {
        //         let grad = self.rand_vec2[self.hash((i + di) & 255, (j + dj) & 255)];

        //     }
        // }

        ll + lr + ul + ur
    }

    #[inline]
    fn hash(&self, i: usize, j: usize) -> usize {
        let p = &self.permutations;

        // Original noise hashing
        p[p[(p[i % 256] as usize + j) % 256] as usize % 256] as usize
    }
}

// fn fade<T: BaseFloat>(t: T) -> T {
//     if t < T::zero() { return T::zero(); }
//     if t > T::one() { return T::one(); }

//     // Original smoothstep function: -2t^3 + 3t^2
//     // let two = T::from(2).unwrap();
//     // let three = T::from(3).unwrap();
//     // t * t * (three - two * t)

//     // Quintic smoothstep function: 6t^5 - 15t^4 + 10t^3
//     let six = T::from(6).unwrap();
//     let fifteen = T::from(15).unwrap();
//     let ten = T::from(10).unwrap();
//     t * t * t * (t * (t * six - fifteen) + ten)
// }
