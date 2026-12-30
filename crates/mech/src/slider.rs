//! A block on a surface, dragged through a spring, with rate-and-state friction.

/// The friction law and what drives it.
#[derive(Clone, Copy)]
pub struct Slider {
    /// Sensitivity to speed at once, and through the state of the contacts.
    pub a: f64,
    pub b: f64,
    /// Slip over which the contacts are renewed, m.
    pub distance: f64,
    /// Normal stress, Pa.
    pub normal: f64,
    /// Spring stiffness, stress per metre, Pa/m.
    pub stiffness: f64,
    /// Speed of the far end of the spring, m/s.
    pub drive: f64,
    /// Radiation damping `G/2Vs`, Pa·s/m: the stress shed into waves per unit speed. It must not
    /// be zero, or nothing limits how fast a sudden slip becomes.
    pub damping: f64,
}

/// Friction coefficient at the reference speed, and that speed, m/s.
pub const MU0: f64 = 0.6;
pub const V0: f64 = 1e-6;

/// Where the block is: the stress in the spring and the state, `ψ = ln(V0 θ / Dc)`.
#[derive(Clone, Copy)]
pub struct State {
    pub stress: f64,
    pub psi: f64,
    pub time: f64,
    pub slip: f64,
    /// Sliding speed, m/s.
    pub speed: f64,
}

impl Slider {
    /// The stiffness below which steady sliding is unstable (Ruina 1983).
    pub fn critical_stiffness(&self) -> f64 {
        self.normal * (self.b - self.a) / self.distance
    }

    /// Friction coefficient at speed `v` and state `psi`, well behaved down to `v = 0`.
    pub fn friction(&self, v: f64, psi: f64) -> f64 {
        self.a * (v / (2.0 * V0) * ((MU0 + self.b * psi) / self.a).exp()).asinh()
    }

    /// The speed at which friction and damping carry the spring's stress.
    pub(crate) fn speed(&self, stress: f64, psi: f64, guess: f64) -> f64 {
        // Newton's method on ln v, in which the problem is nearly straight.
        let scale = ((MU0 + self.b * psi) / self.a).exp() / (2.0 * V0);
        // Without damping the answer is exact, and damping only lowers it.
        let top = (stress / (self.a * self.normal)).sinh() / scale;
        let mut x = guess.min(top).max(1e-30).ln();
        for _ in 0..60 {
            let v = x.exp();
            let z = v * scale;
            let miss = self.normal * self.a * z.asinh() + self.damping * v - stress;
            let slope = self.normal * self.a * z / (1.0 + z * z).sqrt() + self.damping * v;
            let step = (miss / slope).clamp(-2.0, 2.0);
            x = (x - step).min(top.ln());
            if step.abs() < 1e-12 {
                break;
            }
        }
        x.exp()
    }

    /// Sliding steadily at speed `v`.
    pub fn steady(&self, v: f64) -> State {
        let psi = (V0 / v).ln();
        State {
            stress: self.normal * self.friction(v, psi) + self.damping * v,
            psi,
            time: 0.0,
            slip: 0.0,
            speed: v,
        }
    }

    // ANCHOR: rates
    /// Rates of change of the stress and the state, and the speed now.
    fn rates(&self, stress: f64, psi: f64, guess: f64) -> (f64, f64, f64) {
        let v = self.speed(stress, psi, guess);
        // The spring is wound by the drive and unwound by sliding.
        let stress_rate = self.stiffness * (self.drive - v);
        // The ageing law: contacts grow while still, and are replaced by sliding.
        let psi_rate = (V0 * (-psi).exp() - v) / self.distance;
        (stress_rate, psi_rate, v)
    }
    // ANCHOR_END: rates

    /// A time step short against everything that is changing now.
    fn step_size(&self, s: &State) -> f64 {
        let v = s.speed.max(self.drive);
        let renew = self.distance / v;
        let age = self.distance / V0 * s.psi.exp();
        let spring = self.a * self.normal / (self.stiffness * v);
        (0.05 * renew).min(0.2 * age).min(0.2 * spring)
    }

    /// Advances by at most `limit` seconds.
    pub fn advance(&self, s: &mut State, limit: f64) {
        let dt = self.step_size(s).min(limit);
        let k1 = self.rates(s.stress, s.psi, s.speed);
        let k2 = self.rates(s.stress + dt / 2.0 * k1.0, s.psi + dt / 2.0 * k1.1, k1.2);
        let k3 = self.rates(s.stress + dt / 2.0 * k2.0, s.psi + dt / 2.0 * k2.1, k2.2);
        let k4 = self.rates(s.stress + dt * k3.0, s.psi + dt * k3.1, k3.2);
        s.stress += dt / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        s.psi += dt / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        s.slip += dt / 6.0 * (k1.2 + 2.0 * k2.2 + 2.0 * k3.2 + k4.2);
        s.time += dt;
        s.speed = self.speed(s.stress, s.psi, k4.2);
    }
}

/// A run, sampled in equal slices of time.
pub struct History {
    /// Friction coefficient (spring stress over normal stress) at the end of each slice.
    pub friction: Vec<f64>,
    /// Fastest sliding in each slice, m/s.
    pub speed: Vec<f64>,
    /// Times at which a sudden slip began, s, and how far the block slid in each.
    pub events: Vec<(f64, f64)>,
}

/// A sudden slip: faster than this many times the drive.
const FAST: f64 = 100.0;

/// Drags the block for `duration` seconds, starting a little off steady sliding.
pub fn run(slider: &Slider, duration: f64, slices: usize) -> History {
    let mut state = slider.steady(slider.drive);
    state.psi += 0.1;
    state.speed = slider.speed(state.stress, state.psi, slider.drive);
    let mut out = History {
        friction: Vec::with_capacity(slices),
        speed: Vec::with_capacity(slices),
        events: Vec::new(),
    };
    let mut started: Option<(f64, f64)> = None;
    // A bound on the work, far above what the demo's ranges need.
    let mut budget = 2_000_000u32;
    for i in 1..=slices {
        let end = duration * i as f64 / slices as f64;
        let mut fastest = state.speed;
        while state.time < end && budget > 0 {
            let left = end - state.time;
            slider.advance(&mut state, left);
            budget -= 1;
            fastest = fastest.max(state.speed);
            match started {
                None if state.speed > FAST * slider.drive => {
                    started = Some((state.time, state.slip));
                }
                Some((time, slip)) if state.speed < FAST / 2.0 * slider.drive => {
                    out.events.push((time, state.slip - slip));
                    started = None;
                }
                _ => {}
            }
        }
        out.friction.push(state.stress / slider.normal);
        out.speed.push(fastest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slider(a: f64, b: f64, ratio: f64) -> Slider {
        let mut s = Slider {
            a,
            b,
            distance: 1e-5,
            normal: 5e6,
            stiffness: 0.0,
            drive: 1e-6,
            damping: 0.0,
        };
        s.stiffness = ratio * 5e6 * (b - a).abs() / 1e-5;
        s
    }

    fn settle(s: &Slider, state: &mut State, seconds: f64) {
        let end = state.time + seconds;
        while state.time < end {
            let left = end - state.time;
            s.advance(state, left);
        }
    }

    /// After a step in the drive, friction settles `(a − b) ln(V2/V1)` away.
    #[test]
    fn velocity_step() {
        for (a, b) in [(0.015, 0.01), (0.01, 0.013)] {
            let mut s = slider(a, b, 5.0);
            let mut state = s.steady(s.drive);
            let before = state.stress / s.normal;
            s.drive *= 10.0;
            settle(&s, &mut state, 500.0 * s.distance / s.drive);
            let change = state.stress / s.normal - before;
            let want = (a - b) * 10f64.ln();
            assert!((change - want).abs() < 1e-6, "{change} {want}");
            assert!((state.speed / s.drive - 1.0).abs() < 1e-6);
        }
    }

    /// A nudge dies away above the critical stiffness and grows below it.
    #[test]
    fn critical_stiffness() {
        let grows = |ratio: f64| {
            let s = slider(0.01, 0.015, ratio);
            assert!((s.critical_stiffness() * ratio - s.stiffness).abs() < 1.0);
            let mut state = s.steady(s.drive);
            state.psi += 0.001;
            let period = s.distance / s.drive;
            let swing = |state: &mut State| {
                let mut most: f64 = 0.0;
                let end = state.time + 40.0 * period;
                while state.time < end {
                    let left = end - state.time;
                    s.advance(state, left);
                    most = most.max((state.speed / s.drive).ln().abs());
                }
                most
            };
            let first = swing(&mut state);
            swing(&mut state);
            swing(&mut state) > first
        };
        assert!(grows(0.95));
        assert!(!grows(1.05));
    }

    #[test]
    fn soft_spring_sticks_and_slips_and_strengthening_never_does() {
        let mut weak = slider(0.01, 0.015, 0.4);
        weak.damping = 1e7;
        let long = 1000.0 * weak.distance / weak.drive;
        let out = run(&weak, long, 500);
        assert!(out.events.len() >= 3, "{}", out.events.len());
        let mut strong = slider(0.015, 0.01, 0.4);
        strong.damping = 1e7;
        assert!(run(&strong, long, 500).events.is_empty());
    }

    /// Over a cycle the block covers what the drive does, mostly in the sudden part.
    #[test]
    fn slip_keeps_up_with_the_drive() {
        let mut s = slider(0.01, 0.015, 0.4);
        s.damping = 1e7;
        let out = run(&s, 2000.0 * s.distance / s.drive, 800);
        let n = out.events.len();
        assert!(n > 4);
        let gap = out.events[n - 1].0 - out.events[n - 2].0;
        let slip = out.events[n - 2].1;
        let share = slip / (s.drive * gap);
        assert!((0.75..1.0).contains(&share), "{share}");
        // Regular: each cycle like the one before.
        assert!((gap - (out.events[n - 2].0 - out.events[n - 3].0)).abs() < 0.01 * gap);
    }
}
