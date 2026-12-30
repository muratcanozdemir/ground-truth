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
    /// Shear stress on each patch before any slip, Pa.
    prestress: Vec<f64>,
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

    /// Starts with no slip, every patch sliding at the plate rate, under the friction coefficient
    /// that holds the deepest patch steady there.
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
        let prestress = self
            .patches
            .iter()
            .map(|p| p.normal * steady + damping * v)
            .collect();
        // The state that makes each patch slide at the plate rate under that stress.
        let psi = self
            .patches
            .iter()
            .map(|p| (p.a * (2.0 * V0 / v * (steady / p.a).sinh()).ln() - MU0) / p.b)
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
                let mut sum = self.prestress[i];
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

/// Where the parts of a year are told apart, s.
pub const YEAR: f64 = 3.156e7;

/// A section of the North Anatolian Fault that creeps at the top: strengthening down to about
/// `creep_depth` by `excess = a − b`, weakening from there to 14 km, strengthening below.
/// The normal stress grows with depth to 50 MPa.
pub fn creeping(creep_depth: f64, excess: f64) -> Fault {
    const SPACING: f64 = 200.0;
    const DEPTH: f64 = 24e3;
    // 22 mm a year, in the range that satellites measure across this part of the fault.
    const PLATE: f64 = 0.022 / YEAR;
    // Depth of the base of the earthquakes, and the height of the changes from one friction to
    // another.
    const BASE: f64 = 14e3;
    const CHANGE: f64 = 1e3;
    let b = 0.015;
    let weakening = -0.005;
    let patches = (0..(DEPTH / SPACING) as usize)
        .map(|i| {
            let z = (i as f64 + 0.5) * SPACING;
            let top = ((creep_depth - z) / CHANGE + 0.5).clamp(0.0, 1.0);
            let bottom = ((z - BASE) / CHANGE + 0.5).clamp(0.0, 1.0);
            Patch {
                a: b + weakening + (excess - weakening) * top + 0.015 * bottom,
                b,
                distance: 0.015,
                normal: (1e6 + 18e3 * z).min(50e6),
            }
        })
        .collect();
    let wave_speed = 3464.0;
    Fault {
        patches,
        spacing: SPACING,
        modulus: 2670.0 * wave_speed * wave_speed,
        wave_speed,
        plate: PLATE,
    }
}

/// Speeds at which an earthquake is taken to begin and to be over, m/s.
const QUAKE: f64 = 1e-2;
const OVER: f64 = 1e-3;
/// Slips that follow within this long, s, are counted with the earthquake that set them off.
const APART: f64 = YEAR;

/// One earthquake and the quiet after it, from a fault that has forgotten how it started.
pub struct Cycle {
    /// Years from this earthquake to the next, or none within the time given.
    pub interval: Option<f64>,
    /// Slip of each patch during the earthquake, m.
    pub sudden: Vec<f64>,
    /// Slip of each patch from the end of the earthquake to the start of the next, m.
    pub quiet: Vec<f64>,
    /// Years since the earthquake began, and slip at the surface since then, m.
    pub surface: Vec<(f64, f64)>,
}

/// Runs `fault` through `skip` earthquakes and records the one after, watching for at most
/// `years` in all. `None` if there are not that many.
pub fn cycle(fault: Fault, skip: usize, years: f64) -> Option<Cycle> {
    let mut s = fault.start();
    let end = years * YEAR;
    let mut count = 0;
    let mut seismic = false;
    // A bound on the work, far above what the demo's ranges need.
    let mut budget = 400_000u32;
    // The last time an earthquake began, and the recorded one: its time and the slip before it.
    let mut last = f64::NEG_INFINITY;
    let mut began: Option<(f64, Vec<f64>)> = None;
    let mut over: Vec<f64> = Vec::new();
    let mut surface: Vec<(f64, f64)> = Vec::new();
    let mut interval = None;
    while s.time < end && budget > 0 {
        budget -= 1;
        let before = s.slip.clone();
        s.advance((end - s.time).min(YEAR));
        let fastest = s.fastest();
        if !seismic && fastest > QUAKE {
            seismic = true;
            if s.time - last > APART {
                last = s.time;
                count += 1;
                if count == skip + 1 {
                    began = Some((s.time, before));
                } else if let Some((time, _)) = &began {
                    interval = Some((s.time - time) / YEAR);
                    break;
                }
            }
        } else if seismic && fastest < OVER {
            seismic = false;
            if began.as_ref().is_some_and(|(t, _)| s.time - t < APART) {
                over.clone_from(&s.slip);
            }
        }
        if let Some((time, slip)) = &began {
            let since = (s.time - time) / YEAR;
            // Every step in the earthquake and just after; then a few a year.
            if surface
                .last()
                .is_none_or(|&(t, _)| since - t > 0.02 * t.min(10.0))
            {
                surface.push((since, s.slip[0] - slip[0]));
            }
        }
    }
    let (_, start) = began?;
    if over.is_empty() {
        return None;
    }
    let sudden = over.iter().zip(&start).map(|(a, b)| a - b).collect();
    let quiet = s.slip.iter().zip(&over).map(|(a, b)| a - b).collect();
    Some(Cycle {
        interval,
        sudden,
        quiet,
        surface,
    })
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
            let got = s - sequence.prestress[i];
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

    /// Offset of the wall at İsmetpaşa station, built across the fault in 1957: the year and the
    /// millimetres (Bilham et al. 2016, table 1). The earthquake before it was in 1944.
    const WALL: [(f64, f64); 5] = [
        (1969.4, 125.0),
        (1978.7, 204.0),
        (1984.4, 276.0),
        (2007.7, 455.0),
        (2016.3, 516.0),
    ];

    /// The creeping section follows the wall to within 15%, keeps the earthquake off the
    /// surface, and halving its patches changes little.
    #[test]
    fn creep_as_at_ismetpasa() {
        for halve in [false, true] {
            let mut fault = creeping(5e3, 0.01);
            if halve {
                fault.patches = fault.patches.iter().flat_map(|&p| [p, p]).collect();
                fault.spacing /= 2.0;
            }
            let c = cycle(fault, 2, 3000.0).unwrap();
            let at = |years: f64| {
                let i = c.surface.partition_point(|p| p.0 < years);
                c.surface[i].1
            };
            let built = at(1957.0 - 1944.1);
            for (year, offset) in WALL {
                let got = 1000.0 * (at(year - 1944.1) - built);
                println!("{year}: {got:.0} mm, wall {offset}");
                assert!((got / offset - 1.0).abs() < 0.15, "{year}: {got} {offset}");
            }
            let deep = c.sudden.iter().fold(0.0f64, |a, &b| a.max(b));
            assert!(c.sudden[0] < 0.2 && deep > 1.0, "{} {deep}", c.sudden[0]);
        }
    }

    /// With the top weakening like the rest, the earthquake breaks the surface and there is
    /// little creep after it.
    #[test]
    fn a_locked_fault_breaks_the_surface() {
        let c = cycle(creeping(4e3, -0.002), 2, 3000.0).unwrap();
        let interval = c.interval.unwrap();
        let after = c.surface.last().unwrap().1 - c.sudden[0];
        assert!(
            c.sudden[0] > 1.0 && after < 0.2 * c.sudden[0],
            "{} {after} {interval}",
            c.sudden[0]
        );
    }
}
