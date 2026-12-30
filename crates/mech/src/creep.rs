//! Creep: a material that stretches at once, goes on stretching, and never wholly returns.
//!
//! A Burgers body: a spring and a dashpot in series (Maxwell) with a spring and dashpot side by
//! side (Kelvin). Times in any unit; strains in units of the elastic strain `σ/E`.

#[derive(Clone, Copy)]
pub struct Burgers {
    /// Time for steady flow to add one elastic strain: the Maxwell time `η/E`.
    pub maxwell: f64,
    /// The delayed, recoverable part, in elastic strains, and its time.
    pub delayed: f64,
    pub kelvin: f64,
}

// ANCHOR: strain
impl Burgers {
    /// Strain under a unit load put on at time 0 and held.
    pub fn held(&self, t: f64) -> f64 {
        if t < 0.0 {
            return 0.0;
        }
        let spring = 1.0;
        let flow = t / self.maxwell;
        let delayed = self.delayed * (1.0 - (-t / self.kelvin).exp());
        spring + flow + delayed
    }

    /// Strain when the load is taken off again at `off`. The material is linear, so this is the
    /// load held, less the same load begun later.
    pub fn strain(&self, t: f64, off: f64) -> f64 {
        self.held(t) - self.held(t - off)
    }
}
// ANCHOR_END: strain

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: Burgers = Burgers {
        maxwell: 8.0,
        delayed: 1.5,
        kelvin: 0.7,
    };

    #[test]
    fn matches_the_parts_stepped_in_time() {
        let (dt, off) = (1e-5, 3.0);
        let (mut flow, mut delayed) = (0.0, 0.0);
        let mut t = 0.0;
        while t < 6.0 - dt / 2.0 {
            let load = if t + dt / 2.0 < off { 1.0 } else { 0.0 };
            flow += dt * load / BODY.maxwell;
            delayed += dt * (load * BODY.delayed - delayed) / BODY.kelvin;
            t += dt;
        }
        assert!((BODY.strain(6.0, off) - (flow + delayed)).abs() < 1e-4);
    }

    #[test]
    fn what_flowed_stays() {
        assert!((BODY.strain(1e4, 4.0) - 4.0 / BODY.maxwell).abs() < 1e-9);
        assert_eq!(BODY.held(0.0), 1.0);
    }
}
