//! Prints a solution from each solver, one number a line, for `scripts/test_wasm.mjs` to hold the wasm build against.

use mech::beam::{Load, Plate, solve};
use mech::waves::{Field, Layer, amplification};

fn beam() -> Vec<f64> {
    let out = solve(
        Plate {
            modulus: 70e9,
            poisson: 0.25,
            thickness: 30e3,
            foundation: 6e3,
        },
        Load {
            pressure: 7e7,
            length: 8.0,
            centre: 3.0,
            half_width: 0.4,
        },
    );
    [out.deflection, out.moment, out.shear].concat()
}

fn site() -> Vec<f64> {
    let layer = |thickness, speed, density| Layer {
        thickness,
        speed,
        density,
        damping: 0.05,
    };
    let layers = [layer(10.0, 120.0, 1800.0), layer(20.0, 250.0, 1800.0)];
    let mut rock = layer(0.0, 800.0, 2200.0);
    rock.damping = 0.0;
    vec![amplification(&layers, rock, 2.3)]
}

fn field() -> Vec<f64> {
    let mut field = Field::new(0.4, 60.0, 30.0, (120, 90));
    for _ in 0..300 {
        field.step();
    }
    field.now
}

fn main() {
    let cases = [("beam", beam()), ("site", site()), ("field", field())];
    for (name, values) in cases {
        for v in values {
            println!("{name} {v:e}");
        }
    }
}
