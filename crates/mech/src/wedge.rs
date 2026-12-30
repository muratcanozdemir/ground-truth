//! A wedge of broken material pushed along its base: the critical taper, and a box of grains.

/// What a wedge is made of and rides on.
#[derive(Clone, Copy)]
pub struct Wedge {
    /// Friction angle of the wedge itself, radians.
    pub friction: f64,
    /// Friction angle of the base, radians. No more than `friction`.
    pub base_friction: f64,
    /// Pore pressure as a share of the weight above, in the wedge and on the base.
    pub pore: f64,
    pub base_pore: f64,
    /// Density of the water over the surface over that of the wedge: 0 in air.
    pub cover: f64,
}

// ANCHOR: taper
/// The surface slope at which a wedge without cohesion is on the point of failing everywhere,
/// for a base dipping `dip` towards the back. Angles in radians. (Dahlen 1984.)
pub fn surface_slope(wedge: Wedge, dip: f64) -> f64 {
    let base = (wedge.base_friction.tan() * (1.0 - wedge.base_pore) / (1.0 - wedge.pore)).atan();
    let psi =
        |angle: f64, by: f64| 0.5 * ((angle.sin() / by.sin()).clamp(-1.0, 1.0).asin() - angle);
    let psi_base = psi(base, wedge.friction);
    // α + β = ψ_base - ψ_surface, and ψ_surface depends on α: find it by halving.
    let excess = |alpha: f64| {
        let effective = ((1.0 - wedge.cover) / (1.0 - wedge.pore) * alpha.tan()).atan();
        alpha + dip - psi_base + psi(effective, wedge.friction)
    };
    let (mut low, mut high) = (-dip, wedge.friction);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if excess(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    low
}
// ANCHOR_END: taper

/// Stiffness of a grain contact, weight and mass being 1 and a grain about 1 across.
const STIFF: f64 = 1000.0;
const STEP: f64 = 0.004;
/// How fast the wall advances: slow against the time grains take to fall.
pub const PUSH: f64 = 0.2;
const NEIGHBOURS: usize = 10;
const BASE: u32 = u32::MAX;
const WALL: u32 = u32::MAX - 1;
const NONE: u32 = u32::MAX - 2;

#[derive(Clone, Copy)]
pub struct Grain {
    pub x: f64,
    pub y: f64,
    u: f64,
    v: f64,
    pub radius: f64,
    /// Which of the coloured layers it started in.
    pub layer: u8,
}

/// A long box of sand with a wall that pushes in from the left. The grains do not turn, which
/// stands in for their being rough and angular.
pub struct Sandbox {
    pub grains: Vec<Grain>,
    pub wall: f64,
    friction: f64,
    base_friction: f64,
    /// For each grain, whom it touches and how far the contact has been sheared.
    memory: Vec<[(u32, f64); NEIGHBOURS]>,
    width: f64,
}

impl Sandbox {
    /// `across` by `deep` grains, settled. Frictions are coefficients.
    pub fn new(across: usize, deep: usize, friction: f64, base_friction: f64) -> Self {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut random = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut grains = Vec::with_capacity(across * deep);
        for j in 0..deep {
            for i in 0..across {
                grains.push(Grain {
                    x: 0.5 + i as f64 + 0.5 * (j % 2) as f64 + 0.05 * random(),
                    y: 0.5 + 0.88 * j as f64,
                    u: 0.0,
                    v: 0.0,
                    radius: 0.3 + 0.25 * random(),
                    layer: (j * 5 / deep) as u8,
                });
            }
        }
        let count = grains.len();
        let mut sandbox = Self {
            grains,
            wall: 0.0,
            friction,
            base_friction,
            memory: vec![[(NONE, 0.0); NEIGHBOURS]; count],
            width: across as f64 + 2.0,
        };
        for _ in 0..1500 {
            sandbox.step(0.0);
        }
        sandbox
    }

    /// One time step with the wall moving at `push`.
    pub fn step(&mut self, push: f64) {
        self.wall += push * STEP;
        let n = self.grains.len();
        // Sort the grains into squares one grain across, to find neighbours quickly.
        let columns = self.width as usize + 1;
        let rows = 80;
        let cell = |g: &Grain| {
            let cx = (g.x.max(0.0) as usize).min(columns - 1);
            let cy = (g.y.max(0.0) as usize).min(rows - 1);
            (cx, cy)
        };
        let mut head = vec![NONE; columns * rows];
        let mut next = vec![NONE; n];
        for (i, g) in self.grains.iter().enumerate() {
            let (cx, cy) = cell(g);
            next[i] = head[cy * columns + cx];
            head[cy * columns + cx] = i as u32;
        }
        let mut fx = vec![0.0; n];
        let mut fy = vec![-1.0; n];
        let mut seen = vec![[(NONE, 0.0); NEIGHBOURS]; n];
        let mut used = vec![0usize; n];
        // ANCHOR: contact
        // Two bodies that overlap push apart like a spring, and resist sliding like a spring up
        // to friction's limit: Mohr-Coulomb again, grain by grain.
        let contact = |overlap: f64, closing: f64, sheared: &mut f64, sliding: f64, mu: f64| {
            let normal = (STIFF * overlap + 12.0 * closing).max(0.0);
            *sheared += sliding * STEP;
            let shear = -0.5 * STIFF * *sheared;
            let limit = mu * normal;
            if shear.abs() > limit {
                *sheared = -limit.copysign(shear) / (0.5 * STIFF);
            }
            (normal, shear.clamp(-limit, limit))
        };
        // ANCHOR_END: contact
        let recall = |memory: &[(u32, f64); NEIGHBOURS], other: u32| {
            memory.iter().find(|m| m.0 == other).map_or(0.0, |m| m.1)
        };
        for i in 0..n {
            let a = self.grains[i];
            let (cx, cy) = cell(&a);
            for y in cy.saturating_sub(1)..(cy + 2).min(rows) {
                for x in cx.saturating_sub(1)..(cx + 2).min(columns) {
                    let mut j = head[y * columns + x];
                    while j != NONE {
                        let b = self.grains[j as usize];
                        let other = j;
                        j = next[j as usize];
                        if other as usize <= i {
                            continue;
                        }
                        let (dx, dy) = (b.x - a.x, b.y - a.y);
                        let reach = a.radius + b.radius;
                        let apart = dx * dx + dy * dy;
                        if apart >= reach * reach {
                            continue;
                        }
                        let distance = apart.sqrt();
                        let (nx, ny) = (dx / distance, dy / distance);
                        let (du, dv) = (a.u - b.u, a.v - b.v);
                        let mut sheared = recall(&self.memory[i], other);
                        let (normal, shear) = contact(
                            reach - distance,
                            du * nx + dv * ny,
                            &mut sheared,
                            du * -ny + dv * nx,
                            self.friction,
                        );
                        let (px, py) = (-normal * nx - shear * ny, -normal * ny + shear * nx);
                        fx[i] += px;
                        fy[i] += py;
                        fx[other as usize] -= px;
                        fy[other as usize] -= py;
                        if used[i] < NEIGHBOURS {
                            seen[i][used[i]] = (other, sheared);
                            used[i] += 1;
                        }
                    }
                }
            }
            // The floor, and the advancing wall.
            if a.y < a.radius {
                let mut sheared = recall(&self.memory[i], BASE);
                let (normal, shear) =
                    contact(a.radius - a.y, -a.v, &mut sheared, a.u, self.base_friction);
                fy[i] += normal;
                fx[i] += shear;
                if used[i] < NEIGHBOURS {
                    seen[i][used[i]] = (BASE, sheared);
                    used[i] += 1;
                }
            }
            if a.x - a.radius < self.wall {
                let mut sheared = recall(&self.memory[i], WALL);
                let (normal, shear) = contact(
                    self.wall - (a.x - a.radius),
                    push - a.u,
                    &mut sheared,
                    a.v,
                    self.friction,
                );
                fx[i] += normal;
                fy[i] += shear;
                if used[i] < NEIGHBOURS {
                    seen[i][used[i]] = (WALL, sheared);
                    used[i] += 1;
                }
            }
            let stop = self.width - a.radius;
            if a.x > stop {
                fx[i] -= STIFF * (a.x - stop);
            }
        }
        self.memory = seen;
        for (i, g) in self.grains.iter_mut().enumerate() {
            // A little drag everywhere takes out rattling.
            g.u = (g.u + fx[i] * STEP) * (1.0 - 0.5 * STEP);
            g.v = (g.v + fy[i] * STEP) * (1.0 - 0.5 * STEP);
            g.x += g.u * STEP;
            g.y += g.v * STEP;
        }
    }

    /// The height of the sand in each column one grain wide, from the wall onwards.
    pub fn surface(&self, columns: usize) -> Vec<f64> {
        let mut top = vec![0.0f64; columns];
        for g in &self.grains {
            let column = (g.x - self.wall).floor();
            if column >= 0.0 && (column as usize) < columns {
                let c = column as usize;
                top[c] = top[c].max(g.y + g.radius);
            }
        }
        top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wedge(friction: f64, base: f64, pore: f64, cover: f64) -> Wedge {
        Wedge {
            friction: friction.to_radians(),
            base_friction: base.to_radians(),
            pore,
            base_pore: pore,
            cover,
        }
    }

    #[test]
    fn a_frictionless_base_holds_no_taper() {
        assert!(surface_slope(wedge(30.0, 0.0, 0.0, 0.0), 0.0).abs() < 1e-9);
    }

    /// Davis, Suppe and Dahlen's thin-wedge limit: `α + β = (β + μb) / (1 + K)`,
    /// `K = 2 / (csc φ - 1)`.
    #[test]
    fn thin_wedges_match_the_small_angle_form() {
        let w = wedge(40.0, 3.0, 0.0, 0.0);
        let dip = 1f64.to_radians();
        let k = 2.0 / (1.0 / w.friction.sin() - 1.0);
        let want = (dip + w.base_friction.tan()) / (1.0 + k) - dip;
        let got = surface_slope(w, dip);
        assert!(
            (got - want).abs() < 0.02 * want.abs().max(0.01),
            "{got} {want}"
        );
    }

    /// Their fit to Taiwan: a base dipping 6° under a surface near 3°.
    #[test]
    fn taiwan() {
        let w = wedge(
            1.03f64.atan().to_degrees(),
            0.85f64.atan().to_degrees(),
            0.7,
            0.0,
        );
        let slope = surface_slope(w, 6f64.to_radians()).to_degrees();
        assert!((2.0..4.0).contains(&slope), "{slope}");
    }

    #[test]
    fn steeper_for_a_rougher_or_weaker() {
        let slope = |f, b| surface_slope(wedge(f, b, 0.0, 0.0), 0.0);
        assert!(slope(35.0, 25.0) > slope(35.0, 15.0));
        assert!(slope(25.0, 15.0) > slope(35.0, 15.0));
    }

    /// The grains are not fitted to the theory; they should still do what it says: pile into a
    /// wedge against the wall, a taller one on a rougher base.
    #[test]
    fn pushed_sand_piles_into_a_wedge() {
        let near_far = |base: f64| {
            let mut sand = Sandbox::new(100, 8, 0.5, base);
            for _ in 0..(36.0 / (PUSH * STEP)) as usize {
                sand.step(PUSH);
            }
            let top = sand.surface(70);
            assert!(sand.grains.iter().all(|g| g.y > 0.0 && g.y < 60.0));
            let near: f64 = top[1..17].iter().sum::<f64>() / 16.0;
            let far: f64 = top[50..66].iter().sum::<f64>() / 16.0;
            (near, far)
        };
        let (near, far) = near_far(0.6);
        assert!(near > far + 2.0, "{near} {far}");
        assert!(near > near_far(0.2).0 + 0.5);
    }
}
