use std::marker::PhantomData;

use cgmath::{
    BaseFloat, InnerSpace,
    num_traits::{FloatConst, Num, NumCast},
    vec2, vec3,
};
use rand::{
    distr::{Distribution, Uniform, uniform::SampleUniform},
    seq::SliceRandom,
};

use crate::curves::CubicSpline;

pub trait NoiseFunction<T: BaseFloat> {
    fn noise2d(&self, x: T, y: T) -> T;
    fn noise3d(&self, x: T, y: T, z: T) -> T;
}

pub struct CurvedNoise<T: BaseFloat, F: NoiseFunction<T>> {
    base: F,
    curve: CubicSpline<T>,
}

impl<T: BaseFloat, F: NoiseFunction<T>> CurvedNoise<T, F> {
    pub fn new(base: F, curve: CubicSpline<T>) -> Self {
        Self { base, curve }
    }
}

impl<T: BaseFloat + Default, F: NoiseFunction<T>> NoiseFunction<T> for CurvedNoise<T, F> {
    fn noise2d(&self, x: T, y: T) -> T {
        self.curve.evaluate(self.base.noise2d(x, y))
    }

    fn noise3d(&self, x: T, y: T, z: T) -> T {
        self.curve.evaluate(self.base.noise3d(x, y, z))
    }
}

pub struct Turbulence<T: BaseFloat, F: NoiseFunction<T>> {
    base: F,
    pub depth: i32,
    _t: PhantomData<T>,
}

impl<T: BaseFloat, F: NoiseFunction<T>> Turbulence<T, F> {
    pub fn new(base: F, depth: i32) -> Self {
        Self {
            base,
            depth,
            _t: PhantomData,
        }
    }
}

impl<T: BaseFloat, F: NoiseFunction<T>> NoiseFunction<T> for Turbulence<T, F> {
    fn noise2d(&self, mut x: T, mut y: T) -> T {
        let mut accum = T::zero();
        let mut weight = T::one();
        for _ in 0..self.depth {
            accum += weight * self.base.noise2d(x, y);
            weight *= T::from(0.5).unwrap();
            x *= T::from(2.0).unwrap();
            y *= T::from(2.0).unwrap();
        }
        accum
    }

    fn noise3d(&self, mut x: T, mut y: T, mut z: T) -> T {
        let mut accum = T::zero();
        let mut weight = T::one();
        let two = T::from(2.0).unwrap();
        for _ in 0..self.depth {
            accum += weight * self.base.noise3d(x, y, z);
            weight /= two;
            x *= two;
            y *= two;
            z *= two;
        }
        accum
    }
}

pub struct PerlinNoise<T: BaseFloat + SampleUniform + FloatConst, const P: usize = 256> {
    perms_x: [u8; P],
    perms_y: [u8; P],
    perms_z: [u8; P],
    thetas: [(T, T); P],
    phis: [(T, T); P],
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> Default for PerlinNoise<T, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> PerlinNoise<T, P> {
    pub fn new() -> Self {
        let mut perms_x = [0; P];
        let mut perms_y = [0; P];
        let mut perms_z = [0; P];
        let mut thetas = [(T::zero(), T::zero()); P];
        let mut phis = [(T::zero(), T::zero()); P];
        // let mut grads = [Vector3::zero(); P];
        let mut rng = rand::rng();
        // let mut rng2 = rand::rng();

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

        for (theta, phi) in thetas.iter_mut().zip(phis.iter_mut()) {
            let theta_ = theta_gen.sample(&mut rng);
            theta.0 = theta_.cos();
            theta.1 = theta_.sin();
            phi.0 = cos_phi_gen.sample(&mut rng);
            phi.1 = phi.0.acos().sin();
        }

        Self {
            perms_x,
            perms_y,
            perms_z,
            thetas,
            phis,
        }
    }

    pub fn noise2d(&self, x: T, y: T) -> T {
        let (xf, yf) = (x.floor(), y.floor());
        let (xt, yt) = (x - xf, y - yf);

        let (x0, y0) = (
            xf.to_isize()
                .map(|v| v.rem_euclid(P as isize - 1) as usize)
                .unwrap_or_default(),
            yf.to_isize()
                .map(|v| v.rem_euclid(P as isize - 1) as usize)
                .unwrap_or_default(),
        );
        let (x1, y1) = ((x0 + 1).rem_euclid(P - 1), (y0 + 1).rem_euclid(P - 1));

        let one = T::one();

        // pXY: Vectors from the point to the corners of its grid square.
        let p00 = vec2(xt, yt);
        let p01 = vec2(xt, yt - one);
        let p10 = vec2(xt - one, yt);
        let p11 = vec2(xt - one, yt - one);

        // thetaXY: (cos sin) of the azimuthal angle for the gradient vector at
        // the corners of the grid square.
        let theta00 = self.thetas[self.hash2d(x0, y0)];
        let theta01 = self.thetas[self.hash2d(x0, y1)];
        let theta10 = self.thetas[self.hash2d(x1, y0)];
        let theta11 = self.thetas[self.hash2d(x1, y1)];

        // gXY: Gradient vectors at the corners of the grid square.
        let g00 = vec2(theta00.0, theta00.1);
        let g01 = vec2(theta01.0, theta01.1);
        let g10 = vec2(theta10.0, theta10.1);
        let g11 = vec2(theta11.0, theta11.1);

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

    pub fn noise3d(&self, x: T, y: T, z: T) -> T {
        let (xf, yf, zf) = (x.floor(), y.floor(), z.floor());
        let (xt, yt, zt) = (x - xf, y - yf, z - zf);

        let (x0, y0, z0) = (
            xf.to_isize()
                .map(|v| v.rem_euclid(P as isize - 1) as usize)
                .unwrap_or_default(),
            yf.to_isize()
                .map(|v| v.rem_euclid(P as isize - 1) as usize)
                .unwrap_or_default(),
            zf.to_isize()
                .map(|v| v.rem_euclid(P as isize - 1) as usize)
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

        // thetaXYZ: (cos, sin) of the azimuthal angle for the gradient vector
        // at the corners of the grid cube.
        let theta000 = self.thetas[self.hash3d(x0, y0, z0)];
        let theta001 = self.thetas[self.hash3d(x0, y0, z1)];
        let theta010 = self.thetas[self.hash3d(x0, y1, z0)];
        let theta011 = self.thetas[self.hash3d(x0, y1, z1)];
        let theta100 = self.thetas[self.hash3d(x1, y0, z0)];
        let theta101 = self.thetas[self.hash3d(x1, y0, z1)];
        let theta110 = self.thetas[self.hash3d(x1, y1, z0)];
        let theta111 = self.thetas[self.hash3d(x1, y1, z1)];

        // phiXYZ: (cos, sin) of the latitudinal angle for the gradient vector
        // at the corners of the grid cube.
        let phi000 = self.phis[self.hash3d(x0, y0, z0)];
        let phi001 = self.phis[self.hash3d(x0, y0, z1)];
        let phi010 = self.phis[self.hash3d(x0, y1, z0)];
        let phi011 = self.phis[self.hash3d(x0, y1, z1)];
        let phi100 = self.phis[self.hash3d(x1, y0, z0)];
        let phi101 = self.phis[self.hash3d(x1, y0, z1)];
        let phi110 = self.phis[self.hash3d(x1, y1, z0)];
        let phi111 = self.phis[self.hash3d(x1, y1, z1)];

        // gXYZ: Gradient vectors at the corners of the grid cube.
        let g000 = vec3(phi000.1 * theta000.0, phi000.1 * theta000.1, phi000.0);
        let g001 = vec3(phi001.1 * theta001.0, phi001.1 * theta001.1, phi001.0);
        let g010 = vec3(phi010.1 * theta010.0, phi010.1 * theta010.1, phi010.0);
        let g011 = vec3(phi011.1 * theta011.0, phi011.1 * theta011.1, phi011.0);
        let g100 = vec3(phi100.1 * theta100.0, phi100.1 * theta100.1, phi100.0);
        let g101 = vec3(phi101.1 * theta101.0, phi101.1 * theta101.1, phi101.0);
        let g110 = vec3(phi110.1 * theta110.0, phi110.1 * theta110.1, phi110.0);
        let g111 = vec3(phi111.1 * theta111.0, phi111.1 * theta111.1, phi111.0);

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
    fn hash2d(&self, i: usize, j: usize) -> usize {
        (self.perms_x[i] ^ self.perms_y[j]) as usize
    }

    #[inline]
    fn hash3d(&self, i: usize, j: usize, k: usize) -> usize {
        (self.perms_x[i] ^ self.perms_y[j] ^ self.perms_z[k]) as usize
    }
}

impl<T: BaseFloat + SampleUniform + FloatConst, const P: usize> NoiseFunction<T>
    for PerlinNoise<T, P>
{
    fn noise2d(&self, x: T, y: T) -> T {
        PerlinNoise::noise2d(self, x, y)
    }

    fn noise3d(&self, x: T, y: T, z: T) -> T {
        PerlinNoise::noise3d(self, x, y, z)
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
