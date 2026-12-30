//! What the surface does when a fault at depth slips up or down its dip, or a vertical crack
//! opens: an elastic half-space in plane strain, seen in cross-section.
//!
//! `x` is horizontal, depth is positive downwards, and the fault dips towards +x. The fault is
//! taken to run far compared with its depth into and out of the page.

use std::f64::consts::PI;

#[derive(Clone, Copy)]
pub struct Fault {
    /// Depth of the upper edge, and width down the dip, in any one unit.
    pub top: f64,
    pub width: f64,
    /// Dip from horizontal, radians.
    pub dip: f64,
    /// Slip up the dip (a thrust; negative for a normal fault), and opening.
    pub slip: f64,
    pub open: f64,
}

// ANCHOR: surface
/// The surface displacement `[along x, upwards]` at `x` of a dislocation running from an edge at
/// horizontal position 0 and depth `d` to infinity down the dip.
fn edge(x: f64, d: f64, dip: f64, slip: f64, open: f64) -> [f64; 2] {
    let z = x / d;
    let (sin, cos) = dip.sin_cos();
    let (turn, near) = (z.atan(), 1.0 / (1.0 + z * z));
    [
        (slip * (-cos * turn - (sin - z * cos) * near)
            + open * (sin * turn - (cos + z * sin) * near))
            / PI,
        (slip * (sin * turn + (cos + z * sin) * near)
            + open * (cos * turn - (sin - z * cos) * near))
            / PI,
    ]
}

impl Fault {
    /// Surface displacement `[along x, upwards]` at `x`, the upper edge being below `x = 0`.
    pub fn surface(&self, x: f64) -> [f64; 2] {
        let (sin, cos) = self.dip.sin_cos();
        let top = edge(x, self.top, self.dip, self.slip, self.open);
        let bottom = edge(
            x - self.width * cos,
            self.top + self.width * sin,
            self.dip,
            self.slip,
            self.open,
        );
        [top[0] - bottom[0], top[1] - bottom[1]]
    }
}
// ANCHOR_END: surface

#[cfg(test)]
mod tests {
    use super::*;

    const NU: f64 = 0.25;

    /// An edge dislocation in unbounded rock with Burgers vector `b` at `(0, -d)`, `y` upwards,
    /// shear modulus 1: stresses `[xx, yy, xy]` and displacement `[x, y]` (Hirth and Lothe).
    fn unbounded(x: f64, y: f64, b: [f64; 2]) -> ([f64; 3], [f64; 2]) {
        let size = b[0].hypot(b[1]);
        let (c, s) = (b[0] / size, b[1] / size);
        let (u, v) = (x * c + y * s, -x * s + y * c);
        let r2 = u * u + v * v;
        let k = size / (2.0 * PI * (1.0 - NU));
        let xx = -k * v * (3.0 * u * u + v * v) / (r2 * r2);
        let yy = k * v * (u * u - v * v) / (r2 * r2);
        let xy = k * u * (u * u - v * v) / (r2 * r2);
        let along = size / (2.0 * PI) * (v.atan2(u) + u * v / (2.0 * (1.0 - NU) * r2));
        let across = -size / (2.0 * PI)
            * ((1.0 - 2.0 * NU) / (4.0 * (1.0 - NU)) * r2.ln()
                + (u * u - v * v) / (4.0 * (1.0 - NU) * r2));
        (
            [
                xx * c * c + yy * s * s - 2.0 * xy * c * s,
                xx * s * s + yy * c * c + 2.0 * xy * c * s,
                (xx - yy) * c * s + xy * (c * c - s * s),
            ],
            [along * c - across * s, along * s + across * c],
        )
    }

    /// Surface slopes `[du_x/dx, du_y/dx]` built without the formulas above: the unbounded field,
    /// plus what a half-plane does under the tractions that cancel it at the surface (Johnson,
    /// Contact Mechanics, 2.25).
    fn by_images(x: f64, d: f64, b: [f64; 2]) -> [f64; 2] {
        let at = |s: f64| unbounded(s, d, b);
        let h = 1e-5;
        let (stress, _) = at(x);
        let strain = ((1.0 - NU) * stress[0] - NU * stress[1]) / 2.0;
        let slope = (at(x + h).1[1] - at(x - h).1[1]) / (2.0 * h);
        // Principal-value integrals, by points placed evenly either side of x.
        let (mut p, mut q) = (0.0, 0.0);
        let n = 40_000;
        for i in 0..n {
            let angle = 0.5 * PI * (i as f64 + 0.5) / n as f64;
            let t = d * angle.tan();
            let weight = d / angle.cos().powi(2) * 0.5 * PI / n as f64;
            let (right, left) = (at(x + t).0, at(x - t).0);
            p += weight * (left[1] - right[1]) / t;
            q += weight * (left[2] - right[2]) / t;
        }
        let e = 2.0 * (1.0 + NU); // Young's modulus
        let across = 2.0 * (1.0 - NU * NU) / (PI * e);
        let own = (1.0 - 2.0 * NU) * (1.0 + NU) / e;
        // Johnson measures depth into the body, which here is -y: the pressure to apply is the
        // unbounded yy stress and the surface shear minus the xy stress.
        [
            strain - own * stress[1] + across * q,
            slope + across * p + own * stress[2],
        ]
    }

    #[test]
    fn agrees_with_unbounded_rock_made_free_at_the_surface() {
        for dip in [0.2f64, 0.7, 1.2, PI / 2.0] {
            for (slip, open) in [(1.0, 0.0), (0.0, 1.0)] {
                for x in [-2.0, -0.3, 0.6, 3.0] {
                    let (sin, cos) = dip.sin_cos();
                    // With y upwards the fault runs down to the right. The side above it moves
                    // up the dip, or away from the other side; the Burgers vector of the
                    // formulas in `unbounded` is the opposite of that movement.
                    let b = [slip * cos - open * sin, -slip * sin - open * cos];
                    let want = by_images(x, 1.0, b);
                    let h = 1e-5;
                    let (r, l) = (
                        edge(x + h, 1.0, dip, slip, open),
                        edge(x - h, 1.0, dip, slip, open),
                    );
                    for k in 0..2 {
                        let got = (r[k] - l[k]) / (2.0 * h);
                        assert!(
                            (got - want[k]).abs() < 2e-3,
                            "{dip} {slip} {open} {x} {k}: {got} {}",
                            want[k]
                        );
                    }
                }
            }
        }
    }

    /// A fault that reaches the surface steps it by the slip.
    #[test]
    fn the_scarp() {
        let f = Fault {
            top: 1e-6,
            width: 10.0,
            dip: 1.0,
            slip: 2.0,
            open: 0.0,
        };
        let (a, b) = (f.surface(1e-2), f.surface(-1e-2));
        assert!(
            (a[1] - b[1] - 2.0 * 1.0f64.sin()).abs() < 0.01,
            "{a:?} {b:?}"
        );
    }
}
