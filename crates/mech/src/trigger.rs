//! Water pressure spreading through rock from a place where it was raised, and how far out it
//! has brought faults to slip.
//!
//! In one dimension, away from a wide flat source held at pressure `p0`, the rise after time `t`
//! is `p0 · erfc(x / 2√(Dt))`. A fault slips once the rise reaches what it lacks:
//! `τ ≥ μ (σₙ − p)`.

/// The complementary error function, to about 1e-7 of its value (Numerical Recipes, `erfcc`).
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = [
        -1.265_512_23,
        1.000_023_68,
        0.374_091_96,
        0.096_784_18,
        -0.186_288_06,
        0.278_868_07,
        -1.135_203_98,
        1.488_515_87,
        -0.822_152_23,
        0.170_872_77,
    ]
    .iter()
    .rev()
    .fold(0.0, |a, &c| a * t + c);
    let r = t * (-z * z + poly).exp();
    if x >= 0.0 { r } else { 2.0 - r }
}

// ANCHOR: front
/// The pressure rise `x` metres from the source after `t` seconds, with diffusivity `d` m²/s.
pub fn rise(source: f64, x: f64, t: f64, d: f64) -> f64 {
    source * erfc(x / (2.0 * (d * t).sqrt()))
}

/// How far out, m, the rise has reached `needed`. Nothing if the source itself is weaker.
pub fn front(source: f64, needed: f64, t: f64, d: f64) -> f64 {
    if needed >= source {
        return 0.0;
    }
    // erfc falls steadily from 1 to 0: halve the interval until it is found.
    let (mut low, mut high) = (0.0, 6.0);
    for _ in 0..50 {
        let middle = 0.5 * (low + high);
        if erfc(middle) > needed / source {
            low = middle;
        } else {
            high = middle;
        }
    }
    low * 2.0 * (d * t).sqrt()
}
// ANCHOR_END: front

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erfc_at_known_points() {
        for (x, want) in [
            (0.0, 1.0),
            (0.5, 0.479_500_122),
            (1.0, 0.157_299_207),
            (2.0, 0.004_677_735),
            (-1.0, 1.842_700_793),
        ] {
            assert!((erfc(x) - want).abs() < 2e-7, "{x}: {}", erfc(x));
        }
    }

    /// The rise solves `∂p/∂t = D ∂²p/∂x²`.
    #[test]
    fn it_diffuses() {
        let (d, t, x) = (0.5, 1e6, 800.0);
        let (dt, dx) = (1e3, 5.0);
        let rate = (rise(1.0, x, t + dt, d) - rise(1.0, x, t - dt, d)) / (2.0 * dt);
        let curve = (rise(1.0, x + dx, t, d) - 2.0 * rise(1.0, x, t, d) + rise(1.0, x - dx, t, d))
            / (dx * dx);
        assert!((rate / (d * curve) - 1.0).abs() < 1e-2, "{rate} {curve}");
    }

    /// The front goes as the square root of time.
    #[test]
    fn the_front() {
        let one = front(5.0, 0.5, 1e6, 1.0);
        assert!((front(5.0, 0.5, 4e6, 1.0) / one - 2.0).abs() < 1e-9);
        assert!((rise(5.0, one, 1e6, 1.0) - 0.5).abs() < 1e-6);
        assert!(front(1.0, 2.0, 1e6, 1.0) == 0.0);
    }
}
