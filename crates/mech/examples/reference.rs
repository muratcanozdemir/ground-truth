//! Prints one solution, for `scripts/test_wasm.mjs` to hold the wasm build against.

use mech::beam::{Load, Plate, solve};

fn main() {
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
    for v in out.deflection.iter().chain(&out.moment).chain(&out.shear) {
        println!("{v:e}");
    }
}
