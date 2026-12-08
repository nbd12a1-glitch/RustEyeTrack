use std::time::Duration;

/// Adaptive low-pass filter. No allocation; timestamps must be monotonic.
pub struct OneEuro {
    min_cutoff: f64,
    beta: f64,
    state: Option<(f64, f64, f64, Duration)>,
}
impl OneEuro {
    pub fn new(min_cutoff: f64, beta: f64) -> Option<Self> {
        if !min_cutoff.is_finite() || min_cutoff <= 0. || !beta.is_finite() || beta < 0. { return None; }
        Some(Self { min_cutoff, beta, state: None })
    }
    fn alpha(cutoff: f64, dt: f64) -> f64 {
        1. / (1. + 1. / (std::f64::consts::TAU * cutoff * dt))
    }
    pub fn update(&mut self, x: f64, at: Duration) -> Option<f64> {
        if !x.is_finite() { return None; }
        let Some((raw, filtered, velocity, prev_at)) = self.state else {
            self.state = Some((x,x,0.,at)); return Some(x);
        };
        if at <= prev_at { return Some(filtered); }
        let dt = (at-prev_at).as_secs_f64();
        let a = Self::alpha(1.,dt);
        let d = (x-raw)/dt;
        let v = a*d + (1.-a)*velocity;
        let a = Self::alpha(self.min_cutoff + self.beta*v.abs(),dt);
        let y = a*x + (1.-a)*filtered;
        if !y.is_finite() || !v.is_finite() { return None; }
        self.state = Some((x,y,v,at));
        Some(y)
    }
    pub fn reset(&mut self) { self.state = None; }
}
