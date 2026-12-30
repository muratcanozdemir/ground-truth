//! A vertical strike-slip fault made of many patches, one above the other, each with
//! rate-and-state friction and all sharing stress through the rock around them.
//!
//! The rock is an elastic half-space, and nothing varies along the strike (antiplane strain).
//! Inertia is only the radiation damping of chapter 4 ("quasi-dynamic"). Below the deepest patch
//! the fault creeps steadily at the plate rate, and that is what loads it.

use std::f64::consts::PI;

use crate::slider::{MU0, Slider, V0};

/// Friction of one patch.
#[derive(Clone, Copy)]
pub struct Patch {
    pub a: f64,
    pub b: f64,
    /// Slip over which the contacts are renewed, m.
    pub distance: f64,
    /// Effective normal stress, Pa.
    pub normal: f64,
}

pub struct Fault {
    /// From the surface down.
    pub patches: Vec<Patch>,
    /// Height of each patch, m.
    pub spacing: f64,
    /// Shear modulus, Pa, and shear wave speed, m/s.
    pub modulus: f64,
    pub wave_speed: f64,
    /// Plate rate, m/s.
    pub plate: f64,
}

/// A fault on its way through time.
pub struct Sequence {
    fault: Fault,
    /// Stress on a patch from unit slip deficit on another: by their separation, and by the
    /// separation from its mirror image above the free surface.
    direct: Vec<f64>,
    image: Vec<f64>,
    /// Shear stress before any slip, Pa.
    prestress: f64,
    pub time: f64,
    pub slip: Vec<f64>,
    /// `ln(V0 θ / Dc)`.
    pub psi: Vec<f64>,
    /// Sliding speed, m/s.
    pub speed: Vec<f64>,
    next_step: f64,
    rates: Rates,
}

/// Rates of change of slip (the speed) and of ψ.
#[derive(Clone)]
struct Rates {
    slip: Vec<f64>,
    psi: Vec<f64>,
}

/// Error allowed in a step, in ψ and in slip over the renewal distance.
const TOLERANCE: f64 = 1e-4;

impl Fault {
    fn damping(&self) -> f64 {
        self.modulus / (2.0 * self.wave_speed)
    }

    fn slider(&self, patch: Patch) -> Slider {
        Slider {
            a: patch.a,
            b: patch.b,
            distance: patch.distance,
            normal: patch.normal,
            stiffness: 0.0,
            drive: self.plate,
            damping: self.damping(),
        }
    }

    /// Starts with no slip, every patch sliding at the plate rate, under the stress that holds
    /// the deepest patch steady there.
    pub fn start(self) -> Sequence {
        let n = self.patches.len();
        let unit = self.modulus / (2.0 * PI * self.spacing);
        // A screw dislocation at each edge of the source patch, evaluated at the middle of the
        // receiving one.
        let direct = (0..n)
            .map(|k| unit / ((k * k) as f64 - 0.25))
            .collect::<Vec<_>>();
        let image = (0..2 * n)
            .map(|m| unit / ((m as f64 + 0.5) * (m as f64 + 1.5)))
            .collect();
        let v = self.plate;
        let damping = self.damping();
        let deepest = self.patches[n - 1];
        let steady = self.slider(deepest).friction(v, (V0 / v).ln());
        let prestress = deepest.normal * steady + damping * v;
        // The state that makes each patch slide at the plate rate under that stress.
        let psi = self
            .patches
            .iter()
            .map(|p| {
                let strength = (prestress - damping * v) / p.normal;
                (p.a * (2.0 * V0 / v * (strength / p.a).sinh()).ln() - MU0) / p.b
            })
            .collect();
        let mut sequence = Sequence {
            direct,
            image,
            prestress,
            time: 0.0,
            slip: vec![0.0; n],
            psi,
            speed: vec![v; n],
            next_step: 1.0,
            rates: Rates {
                slip: vec![0.0; n],
                psi: vec![0.0; n],
            },
            fault: self,
        };
        sequence.rates = sequence.rates_at(0.0, &sequence.slip, &sequence.psi);
        sequence
    }
}

impl Sequence {
    pub fn fault(&self) -> &Fault {
        &self.fault
    }

    // ANCHOR: stress
    /// Shear stress on every patch, before what waves carry off: what was there at the start,
    /// plus what each patch's lag behind the plate has added.
    fn stress_at(&self, time: f64, slip: &[f64]) -> Vec<f64> {
        let n = slip.len();
        let plate = self.fault.plate * time;
        let deficit: Vec<f64> = slip.iter().map(|s| s - plate).collect();
        (0..n)
            .map(|i| {
                let mut sum = self.prestress;
                for (j, d) in deficit.iter().enumerate() {
                    // Negative on the patch itself: slipping relieves its stress.
                    sum += (self.direct[i.abs_diff(j)] + self.image[i + j]) * d;
                }
                sum
            })
            .collect()
    }
    // ANCHOR_END: stress

    /// Shear stress on each patch now, Pa.
    pub fn stress(&self) -> Vec<f64> {
        let damping = self.fault.damping();
        let mut stress = self.stress_at(self.time, &self.slip);
        for (s, v) in stress.iter_mut().zip(&self.speed) {
            *s -= damping * v;
        }
        stress
    }

    fn rates_at(&self, time: f64, slip: &[f64], psi: &[f64]) -> Rates {
        let stress = self.stress_at(time, slip);
        let mut rates = Rates {
            slip: Vec::with_capacity(slip.len()),
            psi: Vec::with_capacity(slip.len()),
        };
        for (i, &patch) in self.fault.patches.iter().enumerate() {
            let v = self
                .fault
                .slider(patch)
                .speed(stress[i], psi[i], self.speed[i]);
            rates.slip.push(v);
            rates.psi.push((V0 * (-psi[i]).exp() - v) / patch.distance);
        }
        rates
    }

    /// Takes one step of at most `limit` seconds, its length chosen to hold the error down.
    /// Bogacki and Shampine's third-order method with a second-order check.
    pub fn advance(&mut self, limit: f64) {
        let n = self.slip.len();
        let mut dt = self.next_step.min(limit);
        loop {
            let along = |from: &[f64], rate: &[f64], by: f64| -> Vec<f64> {
                from.iter().zip(rate).map(|(x, r)| x + by * r).collect()
            };
            let k1 = &self.rates;
            let k2 = self.rates_at(
                self.time + 0.5 * dt,
                &along(&self.slip, &k1.slip, 0.5 * dt),
                &along(&self.psi, &k1.psi, 0.5 * dt),
            );
            let k3 = self.rates_at(
                self.time + 0.75 * dt,
                &along(&self.slip, &k2.slip, 0.75 * dt),
                &along(&self.psi, &k2.psi, 0.75 * dt),
            );
            let third = |x: &[f64], a: &[f64], b: &[f64], c: &[f64]| -> Vec<f64> {
                (0..n)
                    .map(|i| x[i] + dt * (2.0 * a[i] + 3.0 * b[i] + 4.0 * c[i]) / 9.0)
                    .collect()
            };
            let slip = third(&self.slip, &k1.slip, &k2.slip, &k3.slip);
            let psi = third(&self.psi, &k1.psi, &k2.psi, &k3.psi);
            let k4 = self.rates_at(self.time + dt, &slip, &psi);
            let mut error: f64 = 0.0;
            for i in 0..n {
                let miss = |a: f64, b: f64, c: f64, d: f64| {
                    (dt * (-5.0 * a + 6.0 * b + 8.0 * c - 9.0 * d) / 72.0).abs()
                };
                let in_slip = miss(k1.slip[i], k2.slip[i], k3.slip[i], k4.slip[i])
                    / self.fault.patches[i].distance;
                let in_psi = miss(k1.psi[i], k2.psi[i], k3.psi[i], k4.psi[i]);
                error = error.max(in_slip).max(in_psi);
            }
            let factor = if error.is_finite() {
                (0.9 * (TOLERANCE / error).cbrt()).clamp(0.2, 3.0)
            } else {
                0.2
            };
            if error <= TOLERANCE {
                self.time += dt;
                self.slip = slip;
                self.psi = psi;
                self.speed.clone_from(&k4.slip);
                self.rates = k4;
                // A step cut short by `limit` says little about the next.
                self.next_step = (dt * factor).max(self.next_step.min(dt * 3.0));
                return;
            }
            dt *= factor;
            self.next_step = dt;
        }
    }

    /// The fastest sliding anywhere on the fault now, m/s.
    pub fn fastest(&self) -> f64 {
        self.speed.iter().fold(0.0, |a, &b| a.max(b))
    }
}

/// The first problem of the SCEC community exercise on earthquake sequences (BP1-QD, Erickson
/// and Jiang 2018), with patches `spacing` metres high: velocity weakening down to 15 km,
/// strengthening below 18 km, rate-and-state to 40 km.
pub fn bp1(spacing: f64) -> Fault {
    const DEPTH: f64 = 40e3;
    let patches = (0..(DEPTH / spacing).round() as usize)
        .map(|i| {
            let z = (i as f64 + 0.5) * spacing;
            let share = ((z - 15e3) / 3e3).clamp(0.0, 1.0);
            Patch {
                a: 0.010 + 0.015 * share,
                b: 0.015,
                distance: 0.008,
                normal: 50e6,
            }
        })
        .collect();
    let wave_speed = 3464.0;
    Fault {
        patches,
        spacing,
        modulus: 2670.0 * wave_speed * wave_speed,
        wave_speed,
        plate: 1e-9,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: f64 = 3.156e7;

    /// A crack that slips uniformly from the surface down to `depth` in a half-space is a screw
    /// dislocation and its image: the stress is known exactly.
    #[test]
    fn stress_of_a_uniform_slip_is_exact() {
        let fault = bp1(400.0);
        let (spacing, modulus) = (fault.spacing, fault.modulus);
        let sequence = fault.start();
        let n = sequence.slip.len();
        let slipped = 25;
        let depth = slipped as f64 * spacing;
        let slip: Vec<f64> = (0..n)
            .map(|i| if i < slipped { 1.0 } else { 0.0 })
            .collect();
        let stress = sequence.stress_at(0.0, &slip);
        for (i, s) in stress.iter().enumerate() {
            let z = (i as f64 + 0.5) * spacing;
            let want = modulus / (2.0 * PI) * (1.0 / (z - depth) - 1.0 / (z + depth));
            let got = s - sequence.prestress;
            assert!(
                (got - want).abs() < 1e-6 * want.abs().max(1.0),
                "{z}: {got} {want}"
            );
        }
    }

    /// A fault sliding steadily everywhere at the plate rate stays so, if every patch has the
    /// same friction.
    #[test]
    fn a_uniform_strengthening_fault_only_creeps() {
        let mut fault = bp1(800.0);
        for p in &mut fault.patches {
            p.a = 0.025;
        }
        let mut s = fault.start();
        while s.time < 100.0 * YEAR {
            s.advance(100.0 * YEAR - s.time);
        }
        for i in 0..s.slip.len() {
            assert!((s.speed[i] / 1e-9 - 1.0).abs() < 1e-3, "{}", s.speed[i]);
            assert!((s.slip[i] - 1e-9 * s.time).abs() < 1e-3);
        }
    }

    /// Against what the eleven codes of the exercise agree on (Erickson et al. 2020, figures 5
    /// and 6): the first earthquake near year 195, then one each 78 to 79 years; at 7.5 km the
    /// rupture passes at about 0.35 m/s and its reflection from the surface some 20 s later at
    /// about 0.22 m/s, taking the stress from about 30 MPa to about 27.
    #[test]
    fn scec_bp1() {
        let mut s = bp1(100.0).start();
        let at = 75; // the patch just below 7.5 km
        let mut events: Vec<f64> = Vec::new();
        let mut seismic = false;
        let (mut first_peak, mut second_peak, mut began) = (0.0f64, 0.0f64, 0.0);
        let mut before = 0.0;
        let mut after = 0.0;
        while s.time < 360.0 * YEAR {
            s.advance(YEAR);
            let fastest = s.fastest();
            if !seismic && fastest > 1e-2 {
                seismic = true;
                events.push(s.time / YEAR);
                began = s.time;
                if events.len() == 2 {
                    before = s.stress()[at];
                }
            } else if seismic && fastest < 1e-3 {
                seismic = false;
                if events.len() == 2 {
                    after = s.stress()[at];
                }
            }
            if seismic && events.len() == 2 {
                let v = s.speed[at];
                // The reflection arrives some 20 s behind the front.
                if v > first_peak && second_peak == 0.0 {
                    first_peak = v;
                } else if s.time - began > 25.0 && first_peak > 0.0 {
                    let dip = v < 0.5 * first_peak;
                    if dip || second_peak > 0.0 {
                        second_peak = second_peak.max(v);
                    }
                }
            }
        }
        println!(
            "events {events:?}, peaks {first_peak} {second_peak}, stress {before} {after}, slip {}",
            s.slip[0]
        );
        assert_eq!(events.len(), 3, "{events:?}");
        assert!((185.0..205.0).contains(&events[0]), "{events:?}");
        for w in events.windows(2) {
            assert!((75.0..82.0).contains(&(w[1] - w[0])), "{events:?}");
        }
        assert!((0.3..0.45).contains(&first_peak), "{first_peak}");
        assert!((0.17..0.28).contains(&second_peak), "{second_peak}");
        assert!((28.5e6..31e6).contains(&before), "{before}");
        assert!((26e6..28.5e6).contains(&after), "{after}");
    }
}
