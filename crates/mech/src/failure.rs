//! Mohr–Coulomb failure: the stresses at which ground gives way, and slopes that slide.

use std::f64::consts::PI;

/// Strength of a soil or rock: `τ = c + σ tan φ` on the plane that slips.
#[derive(Clone, Copy)]
pub struct Strength {
    /// Cohesion, Pa.
    pub cohesion: f64,
    /// Friction angle, radians.
    pub friction: f64,
}

/// The horizontal stresses between which ground under a level surface stands still.
pub struct Limits {
    /// Below this it stretches and fails: a wall moving away, a normal fault.
    pub active: f64,
    /// Above this it squeezes and fails: a wall pushed in, a thrust fault.
    pub passive: f64,
    /// Dip of the plane that slips when stretched, and when squeezed, radians from level.
    pub active_dip: f64,
    pub passive_dip: f64,
}

// ANCHOR: rankine
pub fn limits(strength: Strength, vertical: f64) -> Limits {
    let (s, c) = strength.friction.sin_cos();
    // The Mohr circle touches the strength line when
    //     (σ1 - σ3)/2 = (σ1 + σ3)/2 · sin φ + c cos φ
    let ka = (1.0 - s) / (1.0 + s);
    Limits {
        active: ka * vertical - 2.0 * strength.cohesion * c / (1.0 + s),
        passive: (vertical + 2.0 * strength.cohesion * c / (1.0 + s)) / ka,
        active_dip: PI / 4.0 + strength.friction / 2.0,
        passive_dip: PI / 4.0 - strength.friction / 2.0,
    }
}
// ANCHOR_END: rankine

/// A plain slope: level ground, a straight face, level ground, on a firm base one height below
/// the toe. The toe is at the origin.
#[derive(Clone, Copy)]
pub struct Slope {
    /// Height of the face, m.
    pub height: f64,
    /// Angle of the face, radians.
    pub angle: f64,
    pub strength: Strength,
    /// Unit weight, N/m³.
    pub weight: f64,
    /// Pore pressure as a fraction of the weight of ground above.
    pub pore_ratio: f64,
}

impl Slope {
    pub fn ground(&self, x: f64) -> f64 {
        (x * self.angle.tan()).clamp(0.0, self.height)
    }
}

/// A circular slip surface and its factor of safety: strength over what is needed.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// Where the circle cuts the ground: low end, high end.
    pub from: f64,
    pub to: f64,
    pub safety: f64,
}

const SLICES: usize = 40;

/// Bishop's simplified method on the circle through the ground at `from` and `to` that subtends
/// twice `half_angle`. `None` if that is not a slip surface.
pub fn bishop(slope: &Slope, from: f64, to: f64, half_angle: f64) -> Option<Circle> {
    let (y1, y2) = (slope.ground(from), slope.ground(to));
    let (dx, dy) = (to - from, y2 - y1);
    if dx <= 0.0 || y2 <= y1 {
        return None;
    }
    let chord = dx.hypot(dy);
    let radius = chord / (2.0 * half_angle.sin());
    let away = radius * half_angle.cos();
    let x = (from + to) / 2.0 - away * dy / chord;
    let y = (y1 + y2) / 2.0 + away * dx / chord;
    // The arc must not curl back on itself, nor pass through the firm base.
    if y < y2 || (x > from && x < to && y - radius < -slope.height) {
        return None;
    }
    let width = dx / SLICES as f64;
    let mut slices = [(0.0, 0.0, 0.0); SLICES]; // weight, sin α, cos α
    let mut driving = 0.0;
    let mut deepest: f64 = 0.0;
    for (i, slice) in slices.iter_mut().enumerate() {
        let middle = from + (i as f64 + 0.5) * width;
        let sin = (middle - x) / radius;
        let cos = (1.0 - sin * sin).max(0.0).sqrt();
        let thick = slope.ground(middle) - (y - radius * cos);
        if thick < -1e-9 * slope.height || cos < 0.02 {
            return None;
        }
        deepest = deepest.max(thick);
        let weight = slope.weight * width * thick.max(0.0);
        driving += weight * sin;
        *slice = (weight, sin, cos);
    }
    // A sliver has no meaning.
    if driving <= 0.0 || deepest < 0.01 * slope.height {
        return None;
    }
    let (cohesion, tan) = (slope.strength.cohesion, slope.strength.friction.tan());
    // ANCHOR: bishop
    // Each slice's strength depends on the answer, through m. So guess, and repeat.
    let mut safety = 1.0;
    for _ in 0..60 {
        let mut resisting = 0.0;
        for &(weight, sin, cos) in &slices {
            let m = cos + sin * tan / safety;
            if m < 0.2 {
                return None; // the method breaks down on so steep a base
            }
            // Friction acts on the weight that the pore water does not carry.
            resisting += (cohesion * width + weight * (1.0 - slope.pore_ratio) * tan) / m;
        }
        let next: f64 = resisting / driving;
        let done = (next - safety).abs() < 1e-6;
        safety = next;
        if done {
            break;
        }
    }
    // ANCHOR_END: bishop
    Some(Circle {
        x,
        y,
        radius,
        from,
        to,
        safety,
    })
}

/// The circle with the lowest factor of safety: a coarse search, then ever finer ones about the
/// best so far.
pub fn critical(slope: &Slope) -> Option<Circle> {
    let h = slope.height;
    let face = h / slope.angle.tan();
    // from, to, half-angle
    let low = [-1.5 * h, 0.05 * face, 0.03];
    let high = [0.8 * face, face + 2.0 * h, 1.45];
    let mut centre = [0, 1, 2].map(|i| (low[i] + high[i]) / 2.0);
    let mut span = [0, 1, 2].map(|i| (high[i] - low[i]) / 2.0);
    let mut best: Option<(Circle, [f64; 3])> = None;
    for pass in 0..5 {
        let n: i32 = if pass == 0 { 12 } else { 4 };
        for i in -n..=n {
            for j in -n..=n {
                for k in -n..=n {
                    let at = [0, 1, 2].map(|d| {
                        let step = [i, j, k][d] as f64 / n as f64;
                        (centre[d] + step * span[d]).clamp(low[d], high[d])
                    });
                    if let Some(circle) = bishop(slope, at[0], at[1], at[2])
                        && best.is_none_or(|(b, _)| circle.safety < b.safety)
                    {
                        best = Some((circle, at));
                    }
                }
            }
        }
        centre = best?.1;
        span = span.map(|s| s * 2.0 / n as f64);
    }
    best.map(|(circle, _)| circle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slope(height: f64, degrees: f64, cohesion: f64, friction: f64, pore_ratio: f64) -> Slope {
        Slope {
            height,
            angle: degrees.to_radians(),
            strength: Strength {
                cohesion,
                friction: friction.to_radians(),
            },
            weight: 20e3,
            pore_ratio,
        }
    }

    #[test]
    fn rankine_circles_touch_the_strength_line() {
        let strength = Strength {
            cohesion: 5e3,
            friction: 32f64.to_radians(),
        };
        let out = limits(strength, 100e3);
        for other in [out.active, out.passive] {
            let (mean, radius) = ((100e3 + other) / 2.0, (100e3 - other).abs() / 2.0);
            let reach =
                mean * strength.friction.sin() + strength.cohesion * strength.friction.cos();
            assert!((radius - reach).abs() < 1e-6, "{radius} against {reach}");
        }
        assert!((out.active_dip.to_degrees() - 61.0).abs() < 1e-9);
        assert!((out.passive_dip.to_degrees() - 29.0).abs() < 1e-9);
    }

    /// ACADS problem 1(a): 10 m at 2 to 1, c' 3 kPa, φ' 19.6°, 20 kN/m³. The referee's factor of
    /// safety is 1.00, and Bishop's method is reported to give 0.987.
    #[test]
    fn acads_benchmark() {
        let case = slope(10.0, 0.5f64.atan().to_degrees(), 3e3, 19.6, 0.0);
        let found = critical(&case).unwrap();
        assert!((found.safety - 0.987).abs() < 0.01, "{found:?}");
    }

    /// Without cohesion the worst slide is a thin skin, at tan φ / tan β.
    #[test]
    fn cohesionless_slope_is_an_infinite_slope() {
        let found = critical(&slope(10.0, 30.0, 0.0, 35.0, 0.0)).unwrap();
        let want = 35f64.to_radians().tan() / 30f64.to_radians().tan();
        assert!(
            (found.safety - want).abs() < 0.02 * want,
            "{found:?} {want}"
        );
    }

    /// Only c/(γH) matters, not the size itself.
    #[test]
    fn scale_enters_only_through_cohesion() {
        let small = critical(&slope(10.0, 35.0, 10e3, 25.0, 0.0)).unwrap();
        let large = critical(&slope(1000.0, 35.0, 1000e3, 25.0, 0.0)).unwrap();
        let weak = critical(&slope(1000.0, 35.0, 10e3, 25.0, 0.0)).unwrap();
        assert!((small.safety - large.safety).abs() < 1e-6);
        assert!(weak.safety < 0.75 * small.safety);
    }

    #[test]
    fn water_weakens_a_slope() {
        let dry = critical(&slope(10.0, 30.0, 5e3, 30.0, 0.0)).unwrap();
        let wet = critical(&slope(10.0, 30.0, 5e3, 30.0, 0.4)).unwrap();
        assert!(wet.safety < 0.8 * dry.safety);
    }
}
