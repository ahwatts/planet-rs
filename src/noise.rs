use std::iter;

use cgmath::{
    BaseFloat, InnerSpace, Vector2, Vector3, Zero,
    num_traits::{FloatConst, Num, NumCast},
    vec2, vec3,
};
use rand::{
    distr::{Distribution, Uniform, uniform::SampleUniform},
    seq::SliceRandom,
};

pub struct PerlinNoise2d<T: BaseFloat + SampleUniform + FloatConst, const P: usize = 256> {
    perms_x: [u8; P],
    perms_y: [u8; P],
    grads: [Vector2<T>; P],
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> Default for PerlinNoise2d<T, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> PerlinNoise2d<T, P> {
    pub fn new() -> Self {
        let mut perms_x = [0; P];
        let mut perms_y = [0; P];
        let mut grads = [Vector2::zero(); P];
        let mut rng = rand::rng();

        for (i, (vx, vy)) in iter::zip(perms_x.iter_mut(), perms_y.iter_mut()).enumerate() {
            *vx = i as u8;
            *vy = i as u8;
        }
        perms_x.shuffle(&mut rng);
        perms_y.shuffle(&mut rng);

        let theta_gen = Uniform::<T>::new(T::zero(), T::from(2.0).unwrap() * T::PI()).unwrap();
        let zipper = iter::zip(grads.iter_mut(), theta_gen.sample_iter(&mut rng));
        for (v, theta) in zipper {
            v.x = theta.cos();
            v.y = theta.sin();
        }

        Self {
            perms_x,
            perms_y,
            grads,
        }
    }

    pub fn noise(&self, x: T, y: T) -> T {
        let (xf, yf) = (x.floor(), y.floor());
        let (xt, yt) = (x - xf, y - yf);

        let (x0, y0) = (
            xf.to_usize()
                .map(|v| v.rem_euclid(P - 1))
                .unwrap_or_default(),
            yf.to_usize()
                .map(|v| v.rem_euclid(P - 1))
                .unwrap_or_default(),
        );
        let (x1, y1) = ((x0 + 1).rem_euclid(P - 1), (y0 + 1).rem_euclid(P - 1));

        let one = T::one();

        // pXY: Vectors from the point to the corners of its grid square.
        let p00 = vec2(xt, yt);
        let p01 = vec2(xt, yt - one);
        let p10 = vec2(xt - one, yt);
        let p11 = vec2(xt - one, yt - one);

        // gXY: Gradient vectors at the corners of the grid square.
        let g00 = self.grads[self.hash(x0, y0)];
        let g01 = self.grads[self.hash(x0, y1)];
        let g10 = self.grads[self.hash(x1, y0)];
        let g11 = self.grads[self.hash(x1, y1)];

        // vXY: pXY dot gXY.
        let v00 = p00.dot(g00);
        let v01 = p01.dot(g01);
        let v10 = p10.dot(g10);
        let v11 = p11.dot(g11);

        // Convert the point to interpolation parameters.
        let (u, v) = (fade(xt), fade(yt));

        // vY: lerp across x.
        let v0 = lerp(v00, v10, u);
        let v1 = lerp(v01, v11, u);

        // lerp across y.
        lerp(v0, v1, v)
    }

    #[inline]
    fn hash(&self, i: usize, j: usize) -> usize {
        (self.perms_x[i] ^ self.perms_y[j]) as usize
    }
}

pub struct PerlinNoise3d<T: BaseFloat + SampleUniform + FloatConst, const P: usize = 256> {
    perms_x: [u8; P],
    perms_y: [u8; P],
    perms_z: [u8; P],
    grads: [Vector3<T>; P],
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> Default for PerlinNoise3d<T, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> PerlinNoise3d<T, P> {
    pub fn new() -> Self {
        let mut perms_x = [0; P];
        let mut perms_y = [0; P];
        let mut perms_z = [0; P];
        let mut grads = [Vector3::zero(); P];
        let mut rng = rand::rng();

        let perms_zipper = perms_x
            .iter_mut()
            .zip(perms_y.iter_mut())
            .zip(perms_z.iter_mut())
            .enumerate();
        for (i, ((vx, vy), vz)) in perms_zipper {
            *vx = i as u8;
            *vy = i as u8;
            *vz = i as u8;
        }
        perms_x.shuffle(&mut rng);
        perms_y.shuffle(&mut rng);
        perms_z.shuffle(&mut rng);

        let theta_gen = Uniform::new(T::zero(), T::from(2.0).unwrap() * T::PI()).unwrap();
        let cos_phi_gen = Uniform::new(-T::one(), T::one()).unwrap();
        let mut rng2 = rand::rng();

        let grads_zipper = grads
            .iter_mut()
            .zip(theta_gen.sample_iter(&mut rng))
            .zip(cos_phi_gen.sample_iter(&mut rng2));

        for ((v, theta), cos_phi) in grads_zipper {
            let phi = cos_phi.acos();
            v.x = phi.sin() * theta.cos();
            v.y = phi.sin() * theta.sin();
            v.z = cos_phi;
        }

        Self {
            perms_x,
            perms_y,
            perms_z,
            grads,
        }
    }

    pub fn noise(&self, x: T, y: T, z: T) -> T {
        let (xf, yf, zf) = (x.floor(), y.floor(), z.floor());
        let (xt, yt, zt) = (x - xf, y - yf, z - zf);

        let (x0, y0, z0) = (
            xf.to_usize()
                .map(|v| v.rem_euclid(P - 1))
                .unwrap_or_default(),
            yf.to_usize()
                .map(|v| v.rem_euclid(P - 1))
                .unwrap_or_default(),
            zf.to_usize()
                .map(|v| v.rem_euclid(P - 1))
                .unwrap_or_default(),
        );
        let (x1, y1, z1) = (
            (x0 + 1).rem_euclid(P - 1),
            (y0 + 1).rem_euclid(P - 1),
            (z0 + 1).rem_euclid(P - 1),
        );

        let one = T::one();

        // pXYZ: Vectors from the corners of its grid cube to the point.
        let p000 = vec3(xt, yt, zt);
        let p001 = vec3(xt, yt, zt - one);
        let p010 = vec3(xt, yt - one, zt);
        let p011 = vec3(xt, yt - one, zt - one);
        let p100 = vec3(xt - one, yt, zt);
        let p101 = vec3(xt - one, yt, zt - one);
        let p110 = vec3(xt - one, yt - one, zt);
        let p111 = vec3(xt - one, yt - one, zt - one);

        // gXYZ: Gradient vectors at the corners of the grid cube.
        let g000 = self.grads[self.hash(x0, y0, z0)];
        let g001 = self.grads[self.hash(x0, y0, z1)];
        let g010 = self.grads[self.hash(x0, y1, z0)];
        let g011 = self.grads[self.hash(x0, y1, z1)];
        let g100 = self.grads[self.hash(x1, y0, z0)];
        let g101 = self.grads[self.hash(x1, y0, z1)];
        let g110 = self.grads[self.hash(x1, y1, z0)];
        let g111 = self.grads[self.hash(x1, y1, z1)];

        // vXYZ: pXYZ dot gXYZ.
        let v000 = p000.dot(g000);
        let v001 = p001.dot(g001);
        let v010 = p010.dot(g010);
        let v011 = p011.dot(g011);
        let v100 = p100.dot(g100);
        let v101 = p101.dot(g101);
        let v110 = p110.dot(g110);
        let v111 = p111.dot(g111);

        // Convert the point to interpolation parameters.
        let (u, v, w) = (fade(xt), fade(yt), fade(zt));

        // vYZ: lerp across x.
        let v00 = lerp(v000, v100, u);
        let v01 = lerp(v001, v101, u);
        let v10 = lerp(v010, v110, u);
        let v11 = lerp(v011, v111, u);

        // vZ: lerp across y.
        let v0 = lerp(v00, v10, v);
        let v1 = lerp(v01, v11, v);

        // lerp across z.
        lerp(v0, v1, w)
    }

    #[inline]
    fn hash(&self, i: usize, j: usize, k: usize) -> usize {
        (self.perms_x[i] ^ self.perms_y[j] ^ self.perms_z[k]) as usize
    }
}

#[inline]
fn lerp<T: Num + Copy>(a: T, b: T, t: T) -> T {
    t * (b - a) + a
}

#[inline]
fn fade<T: Num + NumCast + Copy>(t: T) -> T {
    // t
    // t * t * (3.0 - 2.0 * t)

    let six = T::from(6.0).unwrap();
    let fifteen = T::from(15.0).unwrap();
    let ten = T::from(10.0).unwrap();
    t * t * t * (t * (t * six - fifteen) + ten)
}
