//! Water pressure spreading through the pores of the ground: `∂u/∂t = c ∂²u/∂z²`.
//!
//! Lengths are in units of a length `L` and times in units of `L²/c`, so one solution serves
//! every ground.

/// Intervals across the unit length.
const PER_UNIT: usize = 100;

/// One implicit step of `length` in time. `u[0]` is held at its value. The far end is held too,
/// or, if `sealed`, lets no water through. `added` is pressure put in everywhere during the step.
/// `weight` 1 is backward Euler, 1/2 Crank–Nicolson.
fn step(u: &mut [f64], length: f64, weight: f64, sealed: bool, added: f64) {
    let n = u.len();
    let r = length * (PER_UNIT * PER_UNIT) as f64;
    // ANCHOR: step
    // Each point's new value depends on its neighbours' new values: a band of three, solved by
    // one sweep down and one back.
    let last = if sealed { n - 1 } else { n - 2 };
    let mut above = vec![0.0; n];
    let mut right = vec![0.0; n];
    let old_first = u[0];
    let mut previous_old = old_first;
    for i in 1..=last {
        // A sealed end sees its own neighbour mirrored beyond it.
        let next = if i + 1 < n { u[i + 1] } else { u[i - 1] };
        let below = if i + 1 < n { -weight * r } else { 0.0 };
        let left = if i + 1 < n {
            -weight * r
        } else {
            -2.0 * weight * r
        };
        let known = u[i] + (1.0 - weight) * r * (previous_old - 2.0 * u[i] + next) + added;
        let carried = if i == 1 { -left * old_first } else { 0.0 };
        let pivot = 1.0 + 2.0 * weight * r - if i == 1 { 0.0 } else { left * above[i - 1] };
        above[i] = below / pivot;
        right[i] = (known + carried - if i == 1 { 0.0 } else { left * right[i - 1] }) / pivot;
        previous_old = u[i];
    }
    if !sealed {
        right[last] -= above[last] * u[n - 1];
    }
    u[last] = right[last];
    for i in (1..last).rev() {
        u[i] = right[i] - above[i] * u[i + 1];
    }
    // ANCHOR_END: step
}

/// A clay layer of unit thickness loaded from above.
pub struct Consolidation {
    /// Excess pore pressure over the load, from the top down, at each requested time.
    pub profiles: Vec<Vec<f64>>,
    /// The share of the final settlement reached at each requested time.
    pub settled: Vec<f64>,
}

/// The load grows evenly to its full value over `ramp`, then stays. Water leaves at the top,
/// and at the bottom too if `both`. `times` must rise.
pub fn consolidate(both: bool, ramp: f64, times: &[f64]) -> Consolidation {
    let mut u = vec![0.0; PER_UNIT + 1];
    let load = |t: f64| if t >= ramp { 1.0 } else { t / ramp };
    if ramp <= 0.0 {
        // All at once: the water takes the whole load, except where it can leave at once.
        u.fill(1.0);
        u[0] = 0.0;
        if both {
            u[PER_UNIT] = 0.0;
        }
    }
    let mut out = Consolidation {
        profiles: Vec::new(),
        settled: Vec::new(),
    };
    let (mut now, mut taken) = (0.0, 0);
    for &time in times {
        while now < time {
            // Short steps early, when things change fast.
            let dt = (0.01 * now).clamp(2e-5, 0.01).min(time - now);
            let added = if ramp > 0.0 {
                load(now + dt) - load(now)
            } else {
                0.0
            };
            // A few damped steps first, or a sudden load rings.
            let weight = if taken < 20 { 1.0 } else { 0.5 };
            step(&mut u, dt, weight, !both, added);
            now += dt;
            taken += 1;
        }
        // The ground has settled by as much of the load as the water no longer carries.
        let mean = (u.iter().sum::<f64>() - (u[0] + u[PER_UNIT]) / 2.0) / PER_UNIT as f64;
        let carried = if ramp > 0.0 { load(time) } else { 1.0 };
        out.settled.push(carried - mean);
        out.profiles.push(u.clone());
    }
    out
}

/// `n` times from `first` to `last`, each the same factor after the one before.
pub fn spread(first: f64, last: f64, n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| first * (last / first).powf(i as f64 / (n - 1) as f64))
        .collect()
}

/// How far the computed ground reaches from a well, in units of the distance to the fault.
const REACH: usize = 40;

/// Pressure held at 1 at `z = 0` from time zero, in ground at first at 0. Returns the profile
/// out to `z = 4` and the value at `z = 1`, at each time.
pub fn inject(times: &[f64]) -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut u = vec![0.0; REACH * PER_UNIT + 1];
    u[0] = 1.0;
    let (mut profiles, mut there) = (Vec::new(), Vec::new());
    let (mut now, mut taken) = (0.0, 0);
    for &time in times {
        while now < time {
            let dt = (0.01 * now).clamp(1e-4, 0.05).min(time - now);
            step(&mut u, dt, if taken < 20 { 1.0 } else { 0.5 }, false, 0.0);
            now += dt;
            taken += 1;
        }
        profiles.push(u[..=4 * PER_UNIT].to_vec());
        there.push(u[PER_UNIT]);
    }
    (profiles, there)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// Terzaghi's series for a sudden load, drainage path 1: pressure at depth `z`, and settled
    /// share.
    fn terzaghi(z: f64, t: f64) -> (f64, f64) {
        let (mut u, mut left) = (0.0, 0.0);
        for m in 0..200 {
            let k = PI * (2 * m + 1) as f64 / 2.0;
            let decay = (-k * k * t).exp();
            u += 2.0 / k * (k * z).sin() * decay;
            left += 2.0 / (k * k) * decay;
        }
        (u, 1.0 - left)
    }

    #[test]
    fn matches_terzaghi() {
        let times = [0.02, 0.197, 0.5, 0.848, 1.5];
        let out = consolidate(false, 0.0, &times);
        for (i, &t) in times.iter().enumerate() {
            for node in [10, 50, 100] {
                let want = terzaghi(node as f64 / 100.0, t).0;
                let got = out.profiles[i][node];
                assert!((got - want).abs() < 2e-3, "t {t} node {node}: {got} {want}");
            }
            assert!((out.settled[i] - terzaghi(0.0, t).1).abs() < 5e-3, "t {t}");
        }
        // The textbook pair: half settled at Tv = 0.197, nine tenths at 0.848.
        assert!((out.settled[1] - 0.5).abs() < 5e-3);
        assert!((out.settled[3] - 0.9).abs() < 5e-3);
    }

    #[test]
    fn draining_both_ways_is_four_times_quicker() {
        let one = consolidate(false, 0.0, &[0.2]).settled[0];
        let two = consolidate(true, 0.0, &[0.05]).settled[0];
        assert!((one - two).abs() < 5e-3, "{one} {two}");
    }

    #[test]
    fn a_slow_load_ends_in_the_same_place() {
        let out = consolidate(false, 0.5, &[0.25, 6.0]);
        assert!(out.settled[0] < consolidate(false, 0.0, &[0.25]).settled[0]);
        assert!((out.settled[1] - 1.0).abs() < 1e-3);
    }

    /// From a face held at constant pressure: `erfc(z / 2√t)`.
    #[test]
    fn injection_matches_erfc() {
        let erfc = |x: f64| {
            let n = 2000;
            let h = x / n as f64;
            let area: f64 = (0..n)
                .map(|i| (-((i as f64 + 0.5) * h).powi(2)).exp() * h)
                .sum();
            1.0 - 2.0 / PI.sqrt() * area
        };
        // 50 is the demo's last time, when the pressure has spread furthest.
        let times = [0.1, 1.0, 5.0, 50.0];
        let (profiles, there) = inject(&times);
        for (i, t) in times.iter().enumerate() {
            let want = erfc(1.0 / (2.0 * f64::sqrt(*t)));
            assert!((there[i] - want).abs() < 2e-3, "{} {want}", there[i]);
            assert!((profiles[i][200] - erfc(1.0 / f64::sqrt(*t))).abs() < 2e-3);
            assert!((profiles[i][400] - erfc(2.0 / f64::sqrt(*t))).abs() < 2e-3);
        }
    }
}
