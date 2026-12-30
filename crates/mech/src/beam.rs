//! A thin plate, in cross-section, resting on a foundation: `D w'''' + k w = q`.
//!
//! `w` is the deflection, positive downward. Everything is per metre into the page. Both ends of
//! the plate are free: no bending moment and no shear there.

/// Points along the plate.
pub const NODES: usize = 801;

/// What the plate and its foundation are made of.
#[derive(Clone, Copy)]
pub struct Plate {
    /// Young's modulus, Pa.
    pub modulus: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Thickness, m.
    pub thickness: f64,
    /// Foundation stiffness: pressure per metre of sag, Pa/m.
    pub foundation: f64,
}

impl Plate {
    /// Flexural rigidity `D`, N·m.
    pub fn rigidity(&self) -> f64 {
        self.modulus * self.thickness.powi(3) / (12.0 * (1.0 - self.poisson * self.poisson))
    }

    /// Flexural length `α = (4D/k)^¼`, m.
    pub fn flexural_length(&self) -> f64 {
        (4.0 * self.rigidity() / self.foundation).powf(0.25)
    }
}

/// A uniform pressure on a strip of the plate. Lengths are in flexural lengths, so that the same
/// numbers describe the same picture at any size.
#[derive(Clone, Copy)]
pub struct Load {
    /// Pressure, Pa.
    pub pressure: f64,
    /// Length of the plate.
    pub length: f64,
    /// Middle of the loaded strip, from the left end.
    pub centre: f64,
    /// Half the width of the loaded strip.
    pub half_width: f64,
}

/// The answer at each node.
pub struct Response {
    /// Deflection, m, positive downward.
    pub deflection: Vec<f64>,
    /// Bending moment, N·m per metre, positive when the bottom face is in tension.
    pub moment: Vec<f64>,
    /// Shear force, N per metre: the slope of the moment.
    pub shear: Vec<f64>,
}

/// Round-off grows as the node spacing shrinks: keep `load.length` at 0.3 or more.
pub fn solve(plate: Plate, load: Load) -> Response {
    let alpha = plate.flexural_length();
    let step = load.length / (NODES - 1) as f64;
    let (from, to) = (load.centre - load.half_width, load.centre + load.half_width);
    // ANCHOR: assemble
    // Measure x in flexural lengths and w in units of q/k. All the materials drop out:
    //     w'''' + 4 w = 4 (1 where loaded, 0 elsewhere)
    // The deflection makes the energy of bending plus foundation, less the work of the load, as
    // small as it can be. Free ends then need no extra equations.
    let mut bands = [[0.0; NODES]; 3]; // diagonal, and the two below it
    let mut rhs = [0.0; NODES];
    let curvature = [1.0, -2.0, 1.0];
    for middle in 1..NODES - 1 {
        for (i, a) in curvature.iter().enumerate() {
            for (j, b) in curvature.iter().enumerate().take(i + 1) {
                bands[i - j][middle - 1 + i] += a * b / step.powi(3);
            }
        }
    }
    for node in 0..NODES {
        // The stretch of plate this node stands for, and how much of it is loaded.
        let x = node as f64 * step;
        let (left, right) = ((x - step / 2.0).max(0.0), (x + step / 2.0).min(load.length));
        bands[0][node] += 4.0 * (right - left);
        rhs[node] = 4.0 * (right.min(to) - left.max(from)).max(0.0);
    }
    // ANCHOR_END: assemble
    let w = solve_banded(bands, rhs);

    let unit = load.pressure / plate.foundation;
    let mut moment = vec![0.0; NODES];
    for i in 1..NODES - 1 {
        let bend = (w[i - 1] - 2.0 * w[i] + w[i + 1]) / (step * step);
        moment[i] = -load.pressure * alpha * alpha * bend / 4.0;
    }
    let mut shear = vec![0.0; NODES];
    for i in 1..NODES - 1 {
        shear[i] = (moment[i + 1] - moment[i - 1]) / (2.0 * step * alpha);
    }
    Response {
        deflection: w.iter().map(|v| v * unit).collect(),
        moment,
        shear,
    }
}

/// Cholesky factorisation of a symmetric positive-definite matrix with two bands each side.
/// `bands[d][i]` is the entry in row `i`, column `i - d`.
fn solve_banded(mut bands: [[f64; NODES]; 3], mut x: [f64; NODES]) -> [f64; NODES] {
    for i in 0..NODES {
        for d in (0..=i.min(2)).rev() {
            let j = i - d;
            let mut sum = bands[d][i];
            for k in i.saturating_sub(2)..j {
                sum -= bands[i - k][i] * bands[j - k][j];
            }
            bands[d][i] = if d == 0 {
                sum.sqrt()
            } else {
                sum / bands[0][j]
            };
        }
    }
    for i in 0..NODES {
        for d in 1..=i.min(2) {
            x[i] -= bands[d][i] * x[i - d];
        }
        x[i] /= bands[0][i];
    }
    for i in (0..NODES).rev() {
        for d in 1..=(NODES - 1 - i).min(2) {
            x[i] -= bands[d][i + d] * x[i + d];
        }
        x[i] /= bands[0][i];
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLAB: Plate = Plate {
        modulus: 30e9,
        poisson: 0.2,
        thickness: 0.5,
        foundation: 40e6,
    };
    const OCEAN: Plate = Plate {
        modulus: 70e9,
        poisson: 0.25,
        thickness: 30e3,
        foundation: 600.0 * 9.81,
    };

    fn load(length: f64, centre: f64, half_width: f64) -> Load {
        Load {
            pressure: 1e5,
            length,
            centre,
            half_width,
        }
    }

    fn near(got: f64, want: f64, within: f64) {
        assert!((got - want).abs() <= within, "got {got}, want {want}");
    }

    #[test]
    fn flexural_lengths() {
        near(SLAB.flexural_length(), 2.39, 0.01);
        near(OCEAN.flexural_length(), 103e3, 1e3);
    }

    /// Hetényi's infinite beam under a uniform strip load.
    #[test]
    fn long_plate_matches_the_exact_solution() {
        let a = 0.4;
        let out = solve(SLAB, load(16.0, 8.0, a));
        let unit = 1e5 / SLAB.foundation;
        let alpha = SLAB.flexural_length();
        for node in (0..NODES).step_by(10) {
            let x = node as f64 * 16.0 / (NODES - 1) as f64 - 8.0;
            if x.abs() > 4.0 {
                continue;
            }
            let part = |s: f64| (-s).exp() * s.cos();
            let want = if x.abs() <= a {
                1.0 - (part(a + x) + part(a - x)) / 2.0
            } else {
                (part(x.abs() - a) - part(x.abs() + a)) / 2.0
            };
            near(out.deflection[node] / unit, want, 3e-4);
        }
        let middle = (-a).exp() * a.sin() / 2.0;
        near(out.moment[NODES / 2] / (1e5 * alpha * alpha), middle, 3e-4);
    }

    /// Hetényi's semi-infinite beam with a force at its free end: the broken plate.
    #[test]
    fn end_load_matches_the_exact_solution() {
        let a = 0.02;
        let out = solve(OCEAN, load(10.0, a, a));
        // Force 2aαq at the end: w = (2P/αk) e^(-x/α) cos(x/α).
        let unit = 1e5 / OCEAN.foundation * 4.0 * a;
        for x in [1.0_f64, 2.0, 2.356, 3.0] {
            let node = (x / 10.0 * (NODES - 1) as f64).round() as usize;
            let x = node as f64 * 10.0 / (NODES - 1) as f64;
            // The strip's own width shifts the force by about `a`.
            let want = (-x).exp() * x.cos();
            near(out.deflection[node] / unit, want, 0.02);
        }
        assert!(out.deflection[NODES / 4] < 0.0, "no outer bulge");
    }

    #[test]
    fn foundation_carries_the_whole_load() {
        for case in [
            load(1.0, 0.3, 0.1),
            load(6.0, 1.0, 0.7),
            load(14.0, 13.6, 0.4),
        ] {
            let out = solve(SLAB, case);
            let step = case.length / (NODES - 1) as f64;
            let ends = (out.deflection[0] + out.deflection[NODES - 1]) / 2.0;
            let area = (out.deflection.iter().sum::<f64>() - ends) * step;
            near(
                area * SLAB.foundation / case.pressure,
                2.0 * case.half_width,
                1e-6,
            );
        }
    }

    /// A plate much shorter than `α` does not bend: it sinks by the average pressure over `k`.
    #[test]
    fn short_plate_is_rigid() {
        let out = solve(SLAB, load(0.3, 0.15, 0.05));
        let want = 1e5 / SLAB.foundation / 3.0;
        for w in out.deflection {
            near(w, want, 0.003 * want);
        }
    }

    #[test]
    fn same_picture_at_both_scales() {
        let case = load(8.0, 3.0, 0.4);
        let (small, large) = (solve(SLAB, case), solve(OCEAN, case));
        let ratio = SLAB.foundation / OCEAN.foundation;
        for (s, l) in small.deflection.iter().zip(&large.deflection) {
            near(*l, s * ratio, 1e-9);
        }
    }
}
