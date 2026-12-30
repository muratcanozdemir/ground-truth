//! A rupture with inertia: elastic waves in plane strain on a staggered grid, and a straight
//! fault that weakens as it slips. Only one side is computed; the other mirrors it.
//!
//! What decides whether a rupture outruns its own shear waves is the strength excess ratio
//! `S = (peak − stress) / (stress − sliding)` (Burridge, 1973; Andrews, 1976).

/// Shear stiffness, MPa, and the two wave speeds, m/s, of a rock with Poisson's ratio 0.25.
pub const MODULUS: f64 = 32e3;
pub const SHEAR: f64 = 3400.0;
pub const PRESSURE: f64 = SHEAR * 1.732_050_807_568_877_2;

/// Cell size, m, and cells along and away from the fault.
pub const CELL: f64 = 100.0;
pub const ALONG: usize = 500;
const AWAY: usize = 110;
/// Cells at the edges that soak up waves.
const SPONGE: usize = 25;

/// Stress drop, MPa, and the slip over which the fault weakens, m.
const DROP: f64 = 4.0;
const WEAKENING: f64 = 0.5;

pub struct Run {
    /// Time between rows of `rate`, s.
    pub every: f64,
    /// Slip rate on the fault, m/s: `ALONG` places for each time, one row after another.
    pub rate: Vec<f64>,
    /// When each place on the fault first slipped, s, or NaN if it never did.
    pub arrival: Vec<f64>,
    /// Slip at the end, m.
    pub slip: Vec<f64>,
}

/// Start a rupture in the middle of the fault and follow it for `seconds`. `excess` is `S`.
pub fn rupture(excess: f64, seconds: f64) -> Run {
    let (h, rho) = (CELL, MODULUS / (SHEAR * SHEAR));
    let (mu, lambda) = (MODULUS, MODULUS);
    let dt = 0.55 * h / PRESSURE;
    let steps = (seconds / dt).ceil() as usize;
    let skip = (steps / 200).max(1);
    let n = ALONG * AWAY;
    // Velocities and stresses, staggered; row 0 lies on the fault.
    let (mut vx, mut vy) = (vec![0.0; n], vec![0.0; n]);
    let (mut sxx, mut syy, mut sxy) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let soak: Vec<f64> = (0..n)
        .map(|k| {
            let (i, j) = (k % ALONG, k / ALONG);
            let deep = [
                SPONGE.saturating_sub(i),
                (i + SPONGE).saturating_sub(ALONG - 1),
                (j + SPONGE).saturating_sub(AWAY - 1),
            ]
            .into_iter()
            .max()
            .unwrap_or(0);
            (-(0.012 * deep as f64).powi(2)).exp()
        })
        .collect();

    let peak = DROP * (1.0 + excess); // above the sliding stress
    // Long enough for a crack to run away: 1.3 times Andrews' critical half-length.
    let start = 1.3 * 2.0 * MODULUS * (0.5 * WEAKENING * peak)
        / (std::f64::consts::PI * 0.75 * DROP * DROP);
    // Stress above the sliding stress: higher than the peak in the middle, to get going.
    let load: Vec<f64> = (0..ALONG)
        .map(|i| {
            let x = (i as f64 + 0.5 - 0.5 * ALONG as f64) * h;
            if x.abs() < start { peak * 1.005 } else { DROP }
        })
        .collect();

    let mut slip = vec![0.0; ALONG];
    let mut arrival = vec![f64::NAN; ALONG];
    let mut out = Vec::new();
    for step in 0..steps {
        // ANCHOR: fault
        // On the fault: hold it still if the stress needed is within its strength, or else let
        // it slip against that strength.
        for i in 1..ALONG - 1 {
            let along = (sxx[i] - sxx[i - 1]) / h;
            // The traction on the fault, above the background, that would keep it still.
            let holding = sxy[i] + 0.5 * h * (along + rho * vx[i] / dt);
            let strength = peak * (1.0 - (slip[i] / WEAKENING).min(1.0));
            let traction = if load[i] + holding > strength {
                strength - load[i]
            } else {
                holding
            };
            vx[i] += dt / rho * (along + (sxy[i] - traction) / (0.5 * h));
            slip[i] += 2.0 * vx[i] * dt;
            if arrival[i].is_nan() && vx[i] > 0.05 {
                arrival[i] = step as f64 * dt;
            }
        }
        // ANCHOR_END: fault
        for j in 0..AWAY - 1 {
            for i in 1..ALONG - 1 {
                let k = i + j * ALONG;
                if j > 0 {
                    vx[k] += dt / rho * ((sxx[k] - sxx[k - 1]) + (sxy[k] - sxy[k - ALONG])) / h;
                }
                vy[k] += dt / rho * ((sxy[k + 1] - sxy[k]) + (syy[k + ALONG] - syy[k])) / h;
            }
        }
        for (k, keep) in soak.iter().enumerate() {
            vx[k] *= keep;
            vy[k] *= keep;
        }
        for j in 0..AWAY - 1 {
            for i in 0..ALONG - 1 {
                let k = i + j * ALONG;
                let ex = (vx[k + 1] - vx[k]) / h;
                if j == 0 {
                    // By symmetry nothing pulls across the fault line itself.
                    sxx[k] += dt * 4.0 * mu * (lambda + mu) / (lambda + 2.0 * mu) * ex;
                } else {
                    let ey = (vy[k] - vy[k - ALONG]) / h;
                    sxx[k] += dt * ((lambda + 2.0 * mu) * ex + lambda * ey);
                    syy[k] += dt * ((lambda + 2.0 * mu) * ey + lambda * ex);
                }
                if i > 0 {
                    sxy[k] += dt * mu * ((vx[k + ALONG] - vx[k]) + (vy[k] - vy[k - 1])) / h;
                }
            }
        }
        for (k, keep) in soak.iter().enumerate() {
            sxx[k] *= keep;
            syy[k] *= keep;
            sxy[k] *= keep;
        }
        if step % skip == 0 {
            out.extend((0..ALONG).map(|i| (2.0 * vx[i]).max(0.0)));
        }
    }
    Run {
        every: skip as f64 * dt,
        rate: out,
        arrival,
        slip,
    }
}

/// The speed of the rupture front, m/s, between two distances from the middle, to the right.
/// NaN if it did not get there.
pub fn speed(run: &Run, from: f64, to: f64) -> f64 {
    let at = |x: f64| run.arrival[ALONG / 2 + (x / CELL) as usize];
    (to - from) / (at(to) - at(from))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strong faults rupture below the Rayleigh speed; weak ones end up faster than shear waves.
    #[test]
    fn the_burridge_andrews_divide() {
        for (excess, fast) in [(0.6, true), (1.0, true), (2.5, false), (3.0, false)] {
            let run = rupture(excess, 7.0);
            let v = speed(&run, 14e3, 18e3);
            println!("S {excess}: {:.0} m/s", v);
            if fast {
                assert!(v > 1.2 * SHEAR && v < 1.1 * PRESSURE, "{excess}: {v}");
            } else {
                assert!(v > 0.4 * SHEAR && v < 0.97 * SHEAR, "{excess}: {v}");
            }
        }
    }

    /// The same both ways, and no slip backwards.
    #[test]
    fn symmetric() {
        let run = rupture(1.5, 4.0);
        for i in 1..ALONG / 2 {
            assert!((run.slip[i] - run.slip[ALONG - 1 - i]).abs() < 0.05 * (run.slip[i] + 0.01));
            assert!(run.slip[i] >= -1e-9);
        }
        assert!(run.slip[ALONG / 2] > 0.5);
    }
}
