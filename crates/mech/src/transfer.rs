//! Stress passed from one stretch of a strike-slip fault to its neighbours, seen on a map.
//!
//! The ground is elastic and in plane strain: every rupture is taken to reach from the surface to
//! a depth much greater than the distances of interest. Real ruptures stop some 15 km down, so
//! beyond a few tens of kilometres the stress here is larger than the Earth's.
//!
//! Lengths are in any one unit; stresses come out in units of the shear modulus per unit of slip
//! per unit of length.

use std::f64::consts::PI;

/// Poisson's ratio of the crust.
pub const POISSON: f64 = 0.25;

/// A rupture along a path of straight stretches, with its right-lateral slip.
#[derive(Clone, Copy)]
pub struct Rupture<'a> {
    pub path: &'a [[f64; 2]],
    pub slip: f64,
}

/// Change of stress at a point, in the map's axes, tension positive.
#[derive(Clone, Copy, Default)]
pub struct Stress {
    pub xx: f64,
    pub yy: f64,
    pub xy: f64,
}

/// Pieces a rupture is cut into, so that its slip can fall smoothly to nothing at its ends.
const PIECES: usize = 40;

// ANCHOR: dislocation
/// The stress of an edge dislocation at the origin whose slip is along x, times `2π(1−ν)/(G b)`.
fn dislocation(x: f64, y: f64) -> Stress {
    let r4 = (x * x + y * y).powi(2);
    Stress {
        xx: -y * (3.0 * x * x + y * y) / r4,
        yy: y * (x * x - y * y) / r4,
        xy: x * (x * x - y * y) / r4,
    }
}
// ANCHOR_END: dislocation

impl Rupture<'_> {
    /// The stress it causes at `(x, y)`, in units of the shear modulus. Its slip is largest
    /// halfway along and falls to nothing at the two ends, as in a crack.
    pub fn stress(&self, x: f64, y: f64) -> Stress {
        let length = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let half = 0.5 * self.path.windows(2).map(length).sum::<f64>();
        let strength = -self.slip / (2.0 * PI * (1.0 - POISSON));
        let mut sum = Stress::default();
        let mut before = -half; // distance of this stretch's start from the middle
        for w in self.path.windows(2) {
            let long = length(w);
            let (cos, sin) = ((w[1][0] - w[0][0]) / long, (w[1][1] - w[0][1]) / long);
            // The point in the stretch's own axes: along it from its start, and to its left.
            let (rx, ry) = (x - w[0][0], y - w[0][1]);
            let (along, across) = (rx * cos + ry * sin, -rx * sin + ry * cos);
            // Cut evenly in angle along the whole rupture, finer towards its ends. Each piece
            // is a pair of opposite dislocations. The strength is negative because
            // right-lateral slip moves the left side back along the rupture.
            let edge = |k: usize| -half * (PI * k as f64 / PIECES as f64).cos();
            let mut own = Stress::default();
            for i in 0..PIECES {
                let (start, end) = (edge(i).max(before), edge(i + 1).min(before + long));
                if end <= start {
                    continue;
                }
                let middle = -half * (PI * (i as f64 + 0.5) / PIECES as f64).cos();
                let slip = strength * (1.0 - (middle / half).powi(2)).sqrt();
                let a = dislocation(along - (end - before), across);
                let b = dislocation(along - (start - before), across);
                own.xx += slip * (a.xx - b.xx);
                own.yy += slip * (a.yy - b.yy);
                own.xy += slip * (a.xy - b.xy);
            }
            // Back to the map's axes.
            let (c2, s2, cs) = (cos * cos, sin * sin, cos * sin);
            sum.xx += own.xx * c2 + own.yy * s2 - 2.0 * own.xy * cs;
            sum.yy += own.xx * s2 + own.yy * c2 + 2.0 * own.xy * cs;
            sum.xy += (own.xx - own.yy) * cs + own.xy * (c2 - s2);
            before += long;
        }
        sum
    }
}

/// How much closer to slipping right-laterally a fault striking along `(cos, sin)` is brought:
/// the shear stress in that sense plus `friction` times the unclamping.
pub fn coulomb(s: Stress, strike: [f64; 2], friction: f64) -> f64 {
    let [cos, sin] = strike;
    let shear = (s.yy - s.xx) * cos * sin + s.xy * (cos * cos - sin * sin);
    let normal = s.xx * sin * sin + s.yy * cos * cos - 2.0 * s.xy * cos * sin;
    // Right-lateral shear is negative in these axes.
    -shear + friction * normal
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALONG: [f64; 2] = [1.0, 0.0];

    const STRAIGHT: [[f64; 2]; 2] = [[-50.0, 0.0], [50.0, 0.0]];

    fn straight(slip: f64) -> Rupture<'static> {
        Rupture {
            path: &STRAIGHT,
            slip,
        }
    }

    /// An elliptical slip on a crack drops the stress by `G s / (2(1−ν) a)` all along it.
    #[test]
    fn a_crack_relieves_evenly() {
        let r = straight(4.0);
        let want = -4.0 / (2.0 * (1.0 - POISSON) * 50.0);
        // Read at the middles of pieces: at their joints the steps in slip are singular.
        for k in [5.0, 12.0, 20.0, 27.0, 33.0] {
            let x = -50.0 * (PI * (k + 0.5) / PIECES as f64).cos();
            let got = coulomb(r.stress(x, 0.0), ALONG, 0.0);
            assert!((got / want - 1.0).abs() < 0.03, "{x}: {got} {want}");
        }
    }

    /// Ahead of its end the same crack loads the fault by `drop (x/√(x²−a²) − 1)`.
    #[test]
    fn ahead_of_the_end() {
        let r = straight(4.0);
        let drop = 4.0 / (2.0 * (1.0 - POISSON) * 50.0);
        for x in [55.0f64, 70.0, 120.0] {
            let want = drop * (x / (x * x - 2500.0).sqrt() - 1.0);
            let got = coulomb(r.stress(x, 0.0), ALONG, 0.0);
            assert!((got / want - 1.0).abs() < 0.02, "{x}: {got} {want}");
        }
    }

    /// The stresses balance: `∂σxx/∂x + ∂σxy/∂y = 0`, and the same for y, for a slanted rupture.
    #[test]
    fn equilibrium() {
        let r = Rupture {
            path: &[[-20.0, -10.0], [5.0, 12.0], [30.0, 25.0]],
            slip: 3.0,
        };
        let h = 1e-3;
        for (x, y) in [(10.0, -15.0), (-25.0, 5.0), (60.0, 40.0)] {
            let (e, w) = (r.stress(x + h, y), r.stress(x - h, y));
            let (n, s) = (r.stress(x, y + h), r.stress(x, y - h));
            let first = (e.xx - w.xx + n.xy - s.xy) / (2.0 * h);
            let second = (e.xy - w.xy + n.yy - s.yy) / (2.0 * h);
            let size = (e.xx - w.xx).abs() / (2.0 * h) + (n.xy - s.xy).abs() / (2.0 * h);
            assert!(
                first.abs() < 1e-5 * size && second.abs() < 1e-5 * size,
                "{first} {second} {size}"
            );
        }
    }

    /// Turning the whole picture changes nothing.
    #[test]
    fn turned_about() {
        let (cos, sin) = (0.6, 0.8);
        let turn = |p: [f64; 2]| [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
        let r = straight(4.0);
        let path = [turn(STRAIGHT[0]), turn(STRAIGHT[1])];
        let turned = Rupture {
            path: &path,
            slip: r.slip,
        };
        let p = [70.0, 20.0];
        let q = turn(p);
        let a = coulomb(r.stress(p[0], p[1]), ALONG, 0.4);
        let b = coulomb(turned.stress(q[0], q[1]), [cos, sin], 0.4);
        assert!((a - b).abs() < 1e-12, "{a} {b}");
    }

    /// A bend in the path that is no bend changes nothing.
    #[test]
    fn a_path_in_one_line() {
        let parts = Rupture {
            path: &[[-50.0, 0.0], [-7.0, 0.0], [50.0, 0.0]],
            slip: 4.0,
        };
        let (a, b) = (straight(4.0).stress(20.0, 9.0), parts.stress(20.0, 9.0));
        assert!((a.xy - b.xy).abs() < 1e-12 && (a.xx - b.xx).abs() < 1e-12);
    }
}
