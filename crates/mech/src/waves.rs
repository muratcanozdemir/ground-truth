//! Shear waves: exactly, for flat layers shaken at one frequency, and on a grid for anything else.

use std::f64::consts::PI;
use std::ops::{Add, Div, Mul, Sub};

/// Just enough complex arithmetic.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    /// `e^z`.
    pub fn exp(self) -> Self {
        let r = self.re.exp();
        Self::new(r * self.im.cos(), r * self.im.sin())
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
}
impl Add for Complex {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for Complex {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for Complex {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
}
impl Div for Complex {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let d = o.re * o.re + o.im * o.im;
        Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
}

/// A flat layer of ground.
#[derive(Clone, Copy)]
pub struct Layer {
    /// Thickness, m.
    pub thickness: f64,
    /// Shear-wave speed, m/s.
    pub speed: f64,
    /// Density, kg/m³.
    pub density: f64,
    /// Damping ratio.
    pub damping: f64,
}

/// The waves in one layer: `u = up·e^{ikz} + down·e^{-ikz}`, `z` measured down from its top.
#[derive(Clone, Copy)]
struct Waves {
    k: Complex,
    up: Complex,
    down: Complex,
}

/// Follows the waves from the free surface down into the rock, for a surface moving with unit
/// amplitude times two. Returns the waves in each layer and the rising wave in the rock.
// ANCHOR: recursion
fn descend(
    layers: &[Layer],
    rock: Layer,
    frequency: f64,
    mut each: impl FnMut(Layer, Waves),
) -> Complex {
    let omega = 2.0 * PI * frequency;
    // Damping as a complex wave speed.
    let speed = |l: Layer| Complex::new(l.speed, l.speed * l.damping);
    // No stress at the surface: as much goes down as comes up.
    let (mut up, mut down) = (Complex::new(1.0, 0.0), Complex::new(1.0, 0.0));
    for (i, &layer) in layers.iter().enumerate() {
        let k = Complex::new(omega, 0.0) / speed(layer);
        each(layer, Waves { k, up, down });
        let below = *layers.get(i + 1).unwrap_or(&rock);
        // Impedance ratio across the interface.
        let a = speed(layer) * Complex::new(layer.density, 0.0)
            / (speed(below) * Complex::new(below.density, 0.0));
        let phase = k * Complex::new(0.0, layer.thickness);
        let (u, d) = (up * phase.exp(), down * (Complex::default() - phase).exp());
        let half = Complex::new(0.5, 0.0);
        let one = Complex::new(1.0, 0.0);
        // Displacement and stress are the same on both sides.
        up = half * (u * (one + a) + d * (one - a));
        down = half * (u * (one - a) + d * (one + a));
    }
    up
}
// ANCHOR_END: recursion

/// Surface motion over the motion the same waves would give bare rock.
pub fn amplification(layers: &[Layer], rock: Layer, frequency: f64) -> f64 {
    1.0 / descend(layers, rock, frequency, |_, _| {}).abs()
}

/// The displacement at `points` depths from the surface to the top of the rock, relative to
/// bare-rock motion.
pub fn profile(layers: &[Layer], rock: Layer, frequency: f64, points: usize) -> Vec<Complex> {
    let mut found = Vec::new();
    let incoming = descend(layers, rock, frequency, |layer, waves| {
        found.push((layer, waves))
    });
    let depth: f64 = layers.iter().map(|l| l.thickness).sum();
    let outcrop = incoming * Complex::new(2.0, 0.0);
    (0..points)
        .map(|n| {
            let mut z = depth * n as f64 / (points - 1) as f64;
            let mut i = 0;
            while i + 1 < found.len() && z > found[i].0.thickness {
                z -= found[i].0.thickness;
                i += 1;
            }
            let w = found[i].1;
            let phase = w.k * Complex::new(0.0, z);
            (w.up * phase.exp() + w.down * (Complex::default() - phase).exp()) / outcrop
        })
        .collect()
}

/// How much a one-mode building amplifies the shaking of its base. `ratio` is the forcing
/// frequency over the building's own.
pub fn building(ratio: f64, damping: f64) -> f64 {
    let d = 2.0 * damping * ratio;
    ((1.0 + d * d) / ((1.0 - ratio * ratio).powi(2) + d * d)).sqrt()
}

pub const WIDE: usize = 240;
pub const DEEP: usize = 120;
/// The time step, in cells per unit speed.
pub const STEP: f64 = 0.5;
/// Cells of damping at the sides and bottom, to swallow what leaves.
const SPONGE: usize = 24;

/// Shear waves in a cross-section with a free surface on top: `u_tt = ∇·(c² ∇u)`, density uniform.
/// Lengths are in cells and speeds in units of the rock's.
pub struct Field {
    /// Displacement now.
    pub now: Vec<f64>,
    before: Vec<f64>,
    stiffness: Vec<f64>,
    /// The largest motion each surface cell has seen.
    pub shaking: Vec<f64>,
    absorbing: bool,
    source: usize,
    period: f64,
    pub time: f64,
}

impl Field {
    /// Rock, with a half-ellipse of softer ground at the middle of the surface, and a pulse
    /// starting at `source` (cells across, cells down).
    pub fn new(speed: f64, half_width: f64, depth: f64, source: (usize, usize)) -> Self {
        let mut stiffness = vec![1.0; WIDE * DEEP];
        for y in 0..DEEP {
            for x in 0..WIDE {
                let dx = (x as f64 - WIDE as f64 / 2.0) / half_width;
                let dy = y as f64 / depth;
                if dx * dx + dy * dy < 1.0 {
                    stiffness[y * WIDE + x] = speed * speed;
                }
            }
        }
        Self {
            now: vec![0.0; WIDE * DEEP],
            before: vec![0.0; WIDE * DEEP],
            stiffness,
            shaking: vec![0.0; WIDE],
            absorbing: true,
            source: source.1 * WIDE + source.0,
            period: 24.0,
            time: 0.0,
        }
    }

    pub fn step(&mut self) {
        // ANCHOR: leapfrog
        let mut next = vec![0.0; WIDE * DEEP];
        for y in 0..DEEP {
            for x in 0..WIDE {
                let i = y * WIDE + x;
                let here = self.now[i];
                // The pull of each neighbour. A missing one pulls not at all: a free edge.
                let mut pull = 0.0;
                let mut add = |j: usize| {
                    // Across a change of ground, the two stiffnesses act in series.
                    let (a, b) = (self.stiffness[i], self.stiffness[j]);
                    pull += 2.0 * a * b / (a + b) * (self.now[j] - here);
                };
                if x > 0 {
                    add(i - 1);
                }
                if x + 1 < WIDE {
                    add(i + 1);
                }
                if y > 0 {
                    add(i - WIDE);
                }
                if y + 1 < DEEP {
                    add(i + WIDE);
                }
                let edge = x.min(WIDE - 1 - x).min(DEEP - 1 - y);
                let drag = if self.absorbing && edge < SPONGE {
                    0.15 * ((SPONGE - edge) as f64 / SPONGE as f64).powi(2)
                } else {
                    0.0
                };
                next[i] = (2.0 * here - (1.0 - drag) * self.before[i] + STEP * STEP * pull)
                    / (1.0 + drag);
            }
        }
        // ANCHOR_END: leapfrog
        // A Ricker wavelet, the usual seismologist's pulse.
        let a = (PI * (self.time / self.period - 1.2)).powi(2);
        next[self.source] += STEP * STEP * (1.0 - 2.0 * a) * (-a).exp();
        self.before = std::mem::replace(&mut self.now, next);
        self.time += STEP;
        for x in 0..WIDE {
            self.shaking[x] = self.shaking[x].max(self.now[x].abs());
        }
    }

    /// The quantity the leapfrog scheme conserves when nothing absorbs and the source is quiet.
    pub fn energy(&self) -> f64 {
        let mut e = 0.0;
        for y in 0..DEEP {
            for x in 0..WIDE {
                let i = y * WIDE + x;
                e += ((self.now[i] - self.before[i]) / STEP).powi(2);
                let mut bond = |j: usize| {
                    let (a, b) = (self.stiffness[i], self.stiffness[j]);
                    e += 2.0 * a * b / (a + b)
                        * (self.now[j] - self.now[i])
                        * (self.before[j] - self.before[i]);
                };
                if x + 1 < WIDE {
                    bond(i + 1);
                }
                if y + 1 < DEEP {
                    bond(i + WIDE);
                }
            }
        }
        e / 2.0
    }

    /// Makes the sides and bottom reflect, for checking.
    pub fn close(&mut self) {
        self.absorbing = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(thickness: f64, speed: f64, density: f64, damping: f64) -> Layer {
        Layer {
            thickness,
            speed,
            density,
            damping,
        }
    }

    fn near(got: f64, want: f64, within: f64) {
        assert!((got - want).abs() <= within, "got {got}, want {want}");
    }

    /// An undamped layer on rock: `1/sqrt(cos²(ωH/V) + α² sin²(ωH/V))`.
    #[test]
    fn one_layer_matches_the_closed_form() {
        let soil = layer(30.0, 200.0, 1800.0, 0.0);
        let rock = layer(0.0, 800.0, 2200.0, 0.0);
        let a: f64 = 1800.0 * 200.0 / (2200.0 * 800.0);
        for f in [0.1, 0.8, 200.0 / 120.0, 3.0, 5.0, 7.7] {
            let kh = 2.0 * PI * f * 30.0 / 200.0;
            let want = 1.0 / (kh.cos().powi(2) + (a * kh.sin()).powi(2)).sqrt();
            near(amplification(&[soil], rock, f), want, 1e-12);
        }
        // Resonance at V/4H, amplified by one over the impedance ratio.
        near(amplification(&[soil], rock, 200.0 / 120.0), 1.0 / a, 1e-9);
    }

    #[test]
    fn splitting_a_layer_changes_nothing() {
        let rock = layer(0.0, 800.0, 2200.0, 0.0);
        let whole = [layer(30.0, 200.0, 1800.0, 0.05)];
        let halves = [
            layer(12.0, 200.0, 1800.0, 0.05),
            layer(18.0, 200.0, 1800.0, 0.05),
        ];
        for f in [0.5, 1.7, 4.2] {
            near(
                amplification(&halves, rock, f),
                amplification(&whole, rock, f),
                1e-12,
            );
            for (a, b) in profile(&halves, rock, f, 11)
                .iter()
                .zip(profile(&whole, rock, f, 11))
            {
                assert!((*a - b).abs() < 1e-12);
            }
        }
        near(
            profile(&whole, rock, 1.7, 11)[0].abs(),
            amplification(&whole, rock, 1.7),
            1e-12,
        );
    }

    #[test]
    fn building_resonates() {
        near(building(0.0, 0.05), 1.0, 1e-12);
        near(building(1.0, 0.05), (1.0 + 0.01f64).sqrt() / 0.1, 1e-12);
        near(building(2f64.sqrt(), 0.3), 1.0, 1e-12);
    }

    #[test]
    fn closed_box_keeps_its_energy() {
        let mut field = Field::new(0.4, 60.0, 30.0, (60, 80));
        field.close();
        for _ in 0..200 {
            field.step();
        }
        let start = field.energy();
        for _ in 0..2000 {
            field.step();
        }
        near(field.energy(), start, 1e-9 * start);
    }

    /// The pulse reaches a point `d` cells away `d` time units after it left.
    #[test]
    fn waves_travel_at_the_wave_speed() {
        let mut field = Field::new(1.0, 1.0, 1.0, (120, 90));
        let (mut near_peak, mut far_peak) = ((0.0, 0.0), (0.0, 0.0));
        for _ in 0..400 {
            field.step();
            for (cell, best) in [(120 - 30, &mut near_peak), (120 - 70, &mut far_peak)] {
                let v = field.now[90 * WIDE + cell];
                if v > best.0 {
                    *best = (v, field.time);
                }
            }
        }
        near(far_peak.1 - near_peak.1, 40.0, 1.0);
    }
}
