//! Long waves on water of varying depth, along one line: the linear shallow-water equations,
//! `η_t + (h u)_x = 0` and `u_t + g η_x = 0`, between two walls.
//!
//! Good while the wave is much longer than the water is deep and much lower than the depth. It
//! cannot say how far a wave runs up the land.

pub const G: f64 = 9.81;

/// Water on a line of cells: heights in the middle of each, speeds between them.
pub struct Sea {
    /// Depth of still water in each cell, m.
    depth: Vec<f64>,
    /// Width of a cell, m.
    spacing: f64,
    /// Surface above still water, m, at time `time`.
    pub height: Vec<f64>,
    /// Speed across the edges between cells, m/s, half a step behind.
    speed: Vec<f64>,
    pub time: f64,
    step: f64,
}

impl Sea {
    /// Still water over `depth`, released with the surface at `height`.
    pub fn new(depth: Vec<f64>, spacing: f64, height: Vec<f64>) -> Self {
        assert_eq!(depth.len(), height.len());
        let deepest = depth.iter().fold(0.0f64, |a, &b| a.max(b));
        // Short enough that no wave crosses a whole cell.
        let step = 0.9 * spacing / (G * deepest).sqrt();
        let n = depth.len();
        let mut sea = Sea {
            depth,
            spacing,
            height,
            speed: vec![0.0; n - 1],
            time: 0.0,
            step,
        };
        // Half a step for the speeds, so that they start half a step behind.
        sea.push(-0.5 * step);
        sea
    }

    // ANCHOR: step
    /// Water speeds up down the slope of its surface.
    fn push(&mut self, dt: f64) {
        for (i, u) in self.speed.iter_mut().enumerate() {
            *u -= dt * G * (self.height[i + 1] - self.height[i]) / self.spacing;
        }
    }

    /// The surface rises where more flows in than out.
    fn pile(&mut self) {
        let n = self.height.len();
        let flux = |i: usize| 0.5 * (self.depth[i] + self.depth[i + 1]) * self.speed[i];
        let through: Vec<f64> = (0..n - 1).map(flux).collect();
        for i in 0..n {
            let inward = if i > 0 { through[i - 1] } else { 0.0 };
            let outward = if i < n - 1 { through[i] } else { 0.0 };
            self.height[i] += self.step * (inward - outward) / self.spacing;
        }
    }
    // ANCHOR_END: step

    pub fn advance(&mut self) {
        self.push(self.step);
        self.pile();
        self.time += self.step;
    }
}

/// What a sudden movement of the sea floor does along a line from a source to a shore.
pub struct Crossing {
    /// The surface every `LENGTH / 200` at `FRAMES` times, one after another.
    pub frames: Vec<f64>,
    /// The time between frames, s.
    pub every: f64,
    /// Height at the shore at each of those times, m.
    pub shore: Vec<f64>,
    /// Depth of the sea at the same places as a frame, m.
    pub depth: Vec<f64>,
}

/// Length of the line, m, its cells, and the frames kept.
pub const LENGTH: f64 = 45e3;
const CELLS: usize = 600;
pub const FRAMES: usize = 181;

/// A sea floor that falls by `drop` m over `width` m centred 15 km along the line and rises by
/// half as much behind it, as above a normal fault dipping towards the shore. The sea is `deep` m
/// over the fault and shoals over the last `shelf` m to 5 m at the shore, 45 km along. Watched for
/// `until` seconds.
pub fn crossing(deep: f64, shelf: f64, drop: f64, width: f64, until: f64) -> Crossing {
    let dx = LENGTH / CELLS as f64;
    let depth: Vec<f64> = (0..CELLS)
        .map(|i| {
            let left = LENGTH - (i as f64 + 0.5) * dx;
            5.0 + (deep - 5.0) * (left / shelf).min(1.0)
        })
        .collect();
    let bump = |x: f64, centre: f64| {
        let s = (x - centre) / (0.5 * width);
        (-s * s).exp()
    };
    let start: Vec<f64> = (0..CELLS)
        .map(|i| {
            let x = (i as f64 + 0.5) * dx;
            drop * (0.5 * bump(x, 15e3 - 0.7 * width) - bump(x, 15e3 + 0.3 * width))
        })
        .collect();
    let sample = |v: &[f64]| v.iter().step_by(CELLS / 200).copied().collect::<Vec<_>>();
    let mut sea = Sea::new(depth.clone(), dx, start);
    let every = until / (FRAMES - 1) as f64;
    let mut out = Crossing {
        frames: sample(&sea.height),
        every,
        shore: vec![sea.height[CELLS - 1]],
        depth: sample(&depth),
    };
    for frame in 1..FRAMES {
        while sea.time < frame as f64 * every {
            sea.advance();
        }
        out.frames.extend(sample(&sea.height));
        out.shore.push(sea.height[CELLS - 1]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pulse(n: usize, centre: f64, width: f64) -> Vec<f64> {
        (0..n)
            .map(|i| (-((i as f64 - centre) / width).powi(2)).exp())
            .collect()
    }

    fn crest(sea: &Sea, from: usize) -> (usize, f64) {
        (from..sea.height.len())
            .map(|i| (i, sea.height[i]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap()
    }

    /// A hump splits in two halves that travel at `√(g h)`.
    #[test]
    fn a_hump_splits_and_travels_at_the_long_wave_speed() {
        let (n, dx, deep) = (2000, 100.0, 400.0);
        let mut sea = Sea::new(vec![deep; n], dx, pulse(n, 1000.0, 30.0));
        while sea.time < 1000.0 {
            sea.advance();
        }
        let (at, high) = crest(&sea, 1000);
        let speed = (at as f64 - 1000.0) * dx / sea.time;
        assert!((speed / (G * deep).sqrt() - 1.0).abs() < 0.01, "{speed}");
        assert!((high - 0.5).abs() < 0.01, "{high}");
    }

    /// Climbing gently into shallower water a wave grows as the depth to the minus one quarter
    /// (Green's law).
    #[test]
    fn greens_law() {
        let (n, dx) = (6000, 100.0);
        let depth: Vec<f64> = (0..n)
            .map(|i| 400.0 - 300.0 * ((i as f64 - 1500.0) / 3000.0).clamp(0.0, 1.0))
            .collect();
        let mut sea = Sea::new(depth.clone(), dx, pulse(n, 700.0, 30.0));
        while sea.time < 6000.0 {
            sea.advance();
        }
        let (at, high) = crest(&sea, 2000);
        let want = 0.5 * (400.0 / depth[at]).powf(0.25);
        assert!(
            at > 3500 && (high / want - 1.0).abs() < 0.03,
            "{at} {high} {want}"
        );
    }

    /// No water is made or lost, and a wall sends the wave back at twice the height.
    #[test]
    fn walls_reflect_and_keep_the_water() {
        let (n, dx) = (1000, 100.0);
        let mut sea = Sea::new(vec![100.0; n], dx, pulse(n, 800.0, 30.0));
        let before: f64 = sea.height.iter().sum();
        let mut at_wall: f64 = 0.0;
        while sea.time < 1000.0 {
            sea.advance();
            at_wall = at_wall.max(sea.height[n - 1]);
        }
        assert!((sea.height.iter().sum::<f64>() - before).abs() < 1e-9 * before);
        assert!((at_wall - 1.0).abs() < 0.02, "{at_wall}");
    }

    /// Over a shallow shelf the wave is higher at the shore than it set out.
    #[test]
    fn the_shore_sees_the_sea_withdraw_and_return() {
        let c = crossing(500.0, 20e3, 1.0, 10e3, 2400.0);
        let low = c.shore.iter().fold(0.0f64, |a, &b| a.min(b));
        let high = c.shore.iter().fold(0.0f64, |a, &b| a.max(b));
        let first = c.shore.iter().position(|h| h.abs() > 0.1).unwrap();
        assert!(c.shore[first] < 0.0, "the sea withdraws first");
        assert!(high > 0.5 && low < -1.0, "{low} {high}");
    }
}
