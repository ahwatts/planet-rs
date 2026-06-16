use cgmath::BaseFloat;

#[derive(Clone, Debug, Default)]
pub struct CubicSpline<T: BaseFloat> {
    control_points: Vec<(T, T)>,
    coeffs: Vec<T>,
}

impl<T: BaseFloat + Default> CubicSpline<T> {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn control_points(&self) -> impl Iterator<Item = &(T, T)> {
        self.control_points.iter()
    }

    pub fn add_control_point(mut self, x: T, y: T) -> Self {
        let eps = T::epsilon();

        let index = self.control_points.partition_point(|v| v.0 < x);

        // If its x-coordinate is basically equal to either the x-coordinate of
        // the previous point or the x-coordinate of the next point, don't add
        // the new point.
        if !self.control_points.is_empty() && index > 0 {
            let equal_prev = self
                .control_points
                .get(index - 1)
                .map(|v| (x - v.0).abs() < eps)
                .unwrap_or(false);
            let equal_next = self
                .control_points
                .get(index)
                .map(|v| (x - v.0).abs() < eps)
                .unwrap_or(false);
            if equal_prev || equal_next {
                return self;
            }
        }

        self.control_points.insert(index, (x, y));
        if self.control_points.len() >= 2 {
            self.generate_coeffs();
        }

        self
    }

    pub fn evaluate(&self, x: T) -> T {
        if self.control_points.is_empty() {
            return T::zero();
        }

        if x < self.control_points.first().unwrap().0 {
            return self.control_points.first().unwrap().1;
        }

        if x > self.control_points.last().unwrap().0 {
            return self.control_points.last().unwrap().1;
        }

        let two = T::from(2.0).unwrap();
        let six = T::from(6.0).unwrap();

        let i = self
            .control_points
            .windows(2)
            .position(|cps| {
                let cp0 = cps.first().unwrap();
                let cp1 = cps.last().unwrap();
                x >= cp0.0 && x <= cp1.0
            })
            .unwrap();

        let cp0 = &self.control_points[i];
        let cp1 = &self.control_points[i + 1];
        let coeff0 = self.coeffs[i];
        let coeff1 = self.coeffs[i + 1];
        let alpha = x - cp0.0;
        let h = cp1.0 - cp0.0;
        let mut rv = coeff0 / two + alpha * (coeff1 - coeff0) / (six * h);
        rv = -(h / six) * (coeff1 + two * coeff0) + (cp1.1 - cp0.1) / h + alpha * rv;
        cp0.1 + alpha * rv
    }

    fn generate_coeffs(&mut self) {
        let two = T::from(2.0).unwrap();
        let six = T::from(6.0).unwrap();

        let n = self.control_points.len() - 1;
        self.coeffs.clear();
        self.coeffs.resize(n + 1, T::zero());

        // h is the x-distance between successive control points.
        let mut h = vec![T::zero(); n];

        // b is the unit y-distance between successive control points.
        let mut b = vec![T::zero(); n];

        for (i, v) in self.control_points.windows(2).enumerate() {
            let p = v.first().unwrap();
            let np = v.get(1).unwrap();
            let hh = np.0 - p.0;
            h[i] = hh;
            b[i] = (np.1 - p.1) / hh;
        }

        let mut u = vec![T::zero(); n];
        let mut v = vec![T::zero(); n];

        if n > 1 {
            u[1] = two * (h[0] + h[1]);
            v[1] = six * (b[1] - b[0]);

            for i in 2..n {
                u[i] = two * (h[i] + h[i - 1]) - h[i - 1] * h[i - 1] / u[i - 1];
                v[i] = six * (b[i] - b[i - 1]) - h[i - 1] * v[i - 1] / u[i - 1];
            }
        }

        self.coeffs[n] = T::zero();

        if n > 1 {
            for i in (1..=(n - 1)).rev() {
                self.coeffs[i] = (v[i] - h[i] * self.coeffs[i + 1]) / u[i];
            }
        }

        self.coeffs[0] = T::zero();
    }
}
