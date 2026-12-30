//! Thermal convection in a unit box: Stokes flow of constant viscosity, heated from below.
//!
//! Lengths are in box heights, times in diffusion times, temperature from 0 at the top to 1 at
//! the bottom. Walls let the fluid slip freely; the side walls pass no heat.

use std::f64::consts::PI;

/// Intervals each way.
pub const N: usize = 48;
const W: usize = N + 1;
const INNER: usize = N - 1;

pub struct Convection {
    /// Rayleigh number: buoyancy against viscosity and diffusion.
    pub rayleigh: f64,
    /// Temperature at each node, row by row from the bottom.
    pub temperature: Vec<f64>,
    /// Streamfunction: `u = ∂ψ/∂y`, `v = -∂ψ/∂x`.
    pub stream: Vec<f64>,
    pub time: f64,
    sine: Vec<f64>,
}

impl Convection {
    pub fn new(rayleigh: f64) -> Self {
        let mut temperature = vec![0.0; W * W];
        for j in 0..W {
            for i in 0..W {
                let (x, y) = (i as f64 / N as f64, j as f64 / N as f64);
                // Conduction, nudged so that one roll starts, rising on the left.
                temperature[j * W + i] = 1.0 - y + 0.05 * (PI * x).cos() * (PI * y).sin();
            }
        }
        let sine = (0..INNER * INNER)
            .map(|n| (PI * ((n / INNER + 1) * (n % INNER + 1)) as f64 / N as f64).sin())
            .collect();
        let mut out = Self {
            rayleigh,
            temperature,
            stream: vec![0.0; W * W],
            time: 0.0,
            sine,
        };
        out.solve_flow();
        out
    }

    /// Multiplies every row of an `INNER × INNER` array by the sine matrix and transposes, so
    /// that twice over transforms both ways.
    fn transform(&self, from: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; INNER * INNER];
        for (row, values) in from.as_chunks::<INNER>().0.iter().enumerate() {
            for k in 0..INNER {
                let basis = &self.sine[k * INNER..(k + 1) * INNER];
                out[k * INNER + row] = basis.iter().zip(values).map(|(a, b)| a * b).sum();
            }
        }
        out
    }

    // ANCHOR: stokes
    /// Finds the flow that the temperature drives now: `∇⁴ψ = Ra ∂T/∂x`.
    ///
    /// With free slip both `ψ` and `∇²ψ` vanish on the walls, and then sine waves solve the
    /// problem one at a time: transform, divide each wave by its own `λ²`, transform back.
    pub fn solve_flow(&mut self) {
        let h = 1.0 / N as f64;
        let t = &self.temperature;
        let mut force = vec![0.0; INNER * INNER];
        for j in 1..N {
            for i in 1..N {
                let slope = (t[j * W + i + 1] - t[j * W + i - 1]) / (2.0 * h);
                force[(j - 1) * INNER + i - 1] = self.rayleigh * slope;
            }
        }
        let mut waves = self.transform(&self.transform(&force));
        let lambda = |k: usize| -4.0 * (PI * k as f64 / (2.0 * N as f64)).sin().powi(2) / (h * h);
        for (n, wave) in waves.iter_mut().enumerate() {
            let sum = lambda(n / INNER + 1) + lambda(n % INNER + 1);
            // (2/N)² undoes the two transforms.
            *wave *= 4.0 / (N * N) as f64 / (sum * sum);
        }
        let psi = self.transform(&self.transform(&waves));
        for j in 1..N {
            for i in 1..N {
                self.stream[j * W + i] = psi[(j - 1) * INNER + i - 1];
            }
        }
    }
    // ANCHOR_END: stokes

    /// Velocity at a node, rightwards and upwards.
    pub fn velocity(&self, i: usize, j: usize) -> (f64, f64) {
        let h = 1.0 / N as f64;
        let psi = |i: usize, j: usize| self.stream[j * W + i];
        // ψ is zero on the walls and odd across them.
        let u = if j == 0 {
            psi(i, 1) / h
        } else if j == N {
            -psi(i, N - 1) / h
        } else {
            (psi(i, j + 1) - psi(i, j - 1)) / (2.0 * h)
        };
        let v = if i == 0 {
            -psi(1, j) / h
        } else if i == N {
            psi(N - 1, j) / h
        } else {
            -(psi(i + 1, j) - psi(i - 1, j)) / (2.0 * h)
        };
        (u, v)
    }

    /// Carries and conducts the heat for one time step, then updates the flow. Returns the
    /// largest change of temperature per unit time.
    pub fn step(&mut self) -> f64 {
        let h = 1.0 / N as f64;
        let mut fastest: f64 = 0.0;
        for j in 0..W {
            for i in 0..W {
                let (u, v) = self.velocity(i, j);
                fastest = fastest.max(u.abs() + v.abs());
            }
        }
        // Short enough for diffusion, and for central differences carried by this flow.
        let dt = (0.2 * h * h).min(1.0 / (fastest * fastest + 1.0));
        let old = &self.temperature;
        let mut next = old.clone();
        let mut change: f64 = 0.0;
        for j in 1..N {
            for i in 0..W {
                let at = j * W + i;
                // An insulating side mirrors its neighbour.
                let left = if i == 0 { old[at + 1] } else { old[at - 1] };
                let right = if i == N { old[at - 1] } else { old[at + 1] };
                let (up, down) = (old[at + W], old[at - W]);
                let (u, v) = self.velocity(i, j);
                let rate = (left + right + up + down - 4.0 * old[at]) / (h * h)
                    - u * (right - left) / (2.0 * h)
                    - v * (up - down) / (2.0 * h);
                next[at] = old[at] + dt * rate;
                change = change.max(rate.abs());
            }
        }
        self.temperature = next;
        self.time += dt;
        self.solve_flow();
        change
    }

    /// Heat carried across the box over what conduction alone would carry: `1 + ⟨vT⟩`. In a
    /// steady state this is the flux leaving the top, and it is far more accurate on a coarse grid
    /// than the slope of the temperature there.
    pub fn nusselt(&self) -> f64 {
        let mut sum = 0.0;
        for j in 0..W {
            for i in 0..W {
                let edge = |k: usize| if k == 0 || k == N { 0.5 } else { 1.0 };
                sum += edge(i) * edge(j) * self.velocity(i, j).1 * self.temperature[j * W + i];
            }
        }
        1.0 + sum / (N * N) as f64
    }

    /// Root-mean-square speed.
    pub fn speed(&self) -> f64 {
        let mut sum = 0.0;
        for j in 0..W {
            for i in 0..W {
                let (u, v) = self.velocity(i, j);
                let edge = |k: usize| if k == 0 || k == N { 0.5 } else { 1.0 };
                sum += edge(i) * edge(j) * (u * u + v * v);
            }
        }
        (sum / (N * N) as f64).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Below the critical Rayleigh number, 27π⁴/4 ≈ 658 for this box's roll or more, the fluid
    /// only conducts.
    #[test]
    fn small_rayleigh_number_conducts() {
        let mut box_ = Convection::new(500.0);
        while box_.time < 1.0 {
            box_.step();
        }
        assert!((box_.nusselt() - 1.0).abs() < 1e-3, "{}", box_.nusselt());
        assert!(box_.speed() < 0.05);
    }

    /// Blankenbach et al. (1989), case 1a: Nu = 4.884409, Vrms = 42.864947.
    #[test]
    fn blankenbach_1a() {
        let mut box_ = Convection::new(1e4);
        while box_.step() > 1e-3 && box_.time < 2.0 {}
        let (nu, v) = (box_.nusselt(), box_.speed());
        assert!((nu - 4.884409).abs() < 0.005 * 4.884409, "Nu {nu}");
        assert!((v - 42.864947).abs() < 0.01 * 42.864947, "Vrms {v}");
    }
}
