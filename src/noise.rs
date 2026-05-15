#![allow(unused)]

use cgmath::num_traits::{Float, NumCast};

pub trait NoiseFunction<T: Float> {
    fn generate1d<X: Into<T>>(x: X) -> T;
    fn generate2d<X: Into<T>>(x: X, y: X) -> T;
    fn generate3d<X: Into<T>>(x: X, y: X, z: X) -> T;
}

pub struct PerlinNoise {
    permutations: PermutationTable,
}

impl PerlinNoise {
    fn fade<T: Float, X: Into<T>>(t: X) -> T {
        let tt = t.into();

        // // -2t^3 + 3t^2
        // let two = T::from(2).unwrap();
        // let three = T::from(3).unwrap();
        // tt * tt * (three - two * tt)

        // The quintic fade function has a zero derivative at the endpoints (t =
        // 0 and t = 1), makng continuity better.
        //
        // 6t^5 - 15t^4 + 10t^3
        let six = T::from(6).unwrap();
        let fifteen = T::from(15).unwrap();
        let ten = T::from(10).unwrap();
        tt * tt * tt * (tt * (tt * six - fifteen) + ten)
    }
}

pub type PermutationTable = [u8; 512];
