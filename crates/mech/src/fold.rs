//! A thin stiff layer squeezed along its length, held by a softer surround on one side or two.
//!
//! `ratio` is how much stiffer the layer is than the surround: of plane-strain moduli for elastic
//! ground, of viscosities for viscous. `sides` is 1 for a skin on a core, 2 for a buried layer.

use std::f64::consts::PI;

/// Biot's dominant wavelength, in layer thicknesses.
pub fn wavelength(ratio: f64, sides: f64) -> f64 {
    2.0 * PI * (ratio / (3.0 * sides)).cbrt()
}

/// The squeeze (strain) at which an elastic layer wrinkles.
pub fn critical_strain(ratio: f64, sides: f64) -> f64 {
    (3.0 * sides / ratio).powf(2.0 / 3.0) / 4.0
}

/// The height of an elastic layer's wrinkles once past that squeeze, in thicknesses.
pub fn wrinkle_height(ratio: f64, sides: f64, strain: f64) -> f64 {
    (strain / critical_strain(ratio, sides) - 1.0)
        .max(0.0)
        .sqrt()
}

// ANCHOR: growth
/// How fast a ripple of wavenumber `k` (times the thickness) grows in a viscous layer, per unit of
/// squeeze: the layer's push against its own bending and the surround's drag.
pub fn growth(ratio: f64, sides: f64, k: f64) -> f64 {
    // (η h³k⁴/3 + 2·sides·η_m k) dA/dt = 4 η h ε' k² A
    4.0 * ratio * k / (ratio * k.powi(3) / 3.0 + 2.0 * sides)
}
// ANCHOR_END: growth

const MODES: usize = 80;
pub const POINTS: usize = 600;
/// Length of the unsqueezed layer, in thicknesses.
pub const SPAN: f64 = 60.0;

/// A viscous layer with a slightly rough face, squeezed by `strain` (natural strain). Returns its
/// deflection at `POINTS` places along its new length, in units of its first thickness.
pub fn fold(ratio: f64, sides: f64, strain: f64, seed: u64) -> Vec<f64> {
    // A small, repeatable random number.
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut random = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let length = SPAN * (-strain).exp();
    let mut w = vec![0.0; POINTS];
    let steps = 200;
    for mode in 1..=MODES {
        let k0 = 2.0 * PI * mode as f64 / SPAN;
        let phase = 2.0 * PI * random();
        // Short ripples start smaller, as on any real surface.
        let start = 0.02 * random() * (6.0 / mode as f64).min(1.0);
        let mut log = start.max(1e-6).ln();
        // Squeezing shortens the ripple and thickens the layer as it grows.
        for i in 0..steps {
            let e = strain * (i as f64 + 0.5) / steps as f64;
            let k_thickness = k0 * (2.0 * e).exp();
            // The extra 1 is what squeezing alone does to any bump.
            log += (growth(ratio, sides, k_thickness) + 1.0) * strain / steps as f64;
        }
        // The theory is linear and would grow for ever. Stop each ripple at a slope of about a half,
        // well past where it can be trusted: the demo says so.
        let amplitude = log.exp().min(0.08 * length / mode as f64);
        for (i, value) in w.iter_mut().enumerate() {
            let x = i as f64 / (POINTS - 1) as f64;
            *value += amplitude * (2.0 * PI * mode as f64 * x + phase).cos();
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wavelength that grows fastest, found by trying them all, is Biot's.
    #[test]
    fn fastest_growth_is_biots_wavelength() {
        for (ratio, sides) in [(50.0, 2.0), (1000.0, 2.0), (300.0, 1.0)] {
            let best = (1..200_000)
                .map(|i| i as f64 * 1e-5)
                .max_by(|&a, &b| growth(ratio, sides, a).total_cmp(&growth(ratio, sides, b)))
                .unwrap();
            let want = wavelength(ratio, sides);
            assert!((2.0 * PI / best - want).abs() < 1e-3 * want);
        }
    }

    /// The elastic threshold is the least squeeze that balances any ripple.
    #[test]
    fn critical_strain_is_the_lowest_balance() {
        for (ratio, sides) in [(1000.0, 1.0), (500.0, 2.0)] {
            let balance = |k: f64| k * k / 12.0 + sides / (2.0 * ratio * k);
            let least = (1..100_000)
                .map(|i| balance(i as f64 * 1e-5))
                .fold(f64::MAX, f64::min);
            let want = critical_strain(ratio, sides);
            assert!((least - want).abs() < 1e-6 * want, "{least} {want}");
        }
        assert_eq!(
            wrinkle_height(1000.0, 1.0, 0.5 * critical_strain(1000.0, 1.0)),
            0.0
        );
        let twice = wrinkle_height(1000.0, 1.0, 2.0 * critical_strain(1000.0, 1.0));
        assert!((twice - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_stiff_layer_folds_near_the_dominant_wavelength() {
        let ratio = 200.0;
        // Averaged over many rough layers: one holds only a few folds.
        let crossings = (0..20)
            .map(|seed| {
                let w = fold(ratio, 2.0, 0.12, seed);
                w.windows(2).filter(|p| p[0] < 0.0 && p[1] >= 0.0).count()
            })
            .sum::<usize>() as f64
            / 20.0;
        // Squeezed wavelengths: between the dominant one now and as shortened since it began.
        let length = SPAN * (-0.12f64).exp();
        let found = length / crossings;
        let want = wavelength(ratio, 2.0);
        assert!((0.6..1.3).contains(&(found / want)), "{found} {want}");
        assert!(fold(ratio, 2.0, 0.0, 7).iter().all(|v| v.abs() < 0.2));
    }
}
