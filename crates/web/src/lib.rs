//! The solvers, as the browser calls them.

use std::cell::RefCell;

use mech::beam::{Load, Plate, solve};

thread_local! {
    static OUT: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

/// Solves one plate and returns the address of `[D, α, deflection.., moment.., shear..]`, which
/// stays valid until the next call. See `mech::beam` for the units.
#[unsafe(no_mangle)]
pub extern "C" fn beam(
    modulus: f64,
    poisson: f64,
    thickness: f64,
    foundation: f64,
    pressure: f64,
    length: f64,
    centre: f64,
    half_width: f64,
) -> *const f64 {
    let plate = Plate {
        modulus,
        poisson,
        thickness,
        foundation,
    };
    let response = solve(
        plate,
        Load {
            pressure,
            length,
            centre,
            half_width,
        },
    );
    OUT.with_borrow_mut(|out| {
        out.clear();
        out.extend([plate.rigidity(), plate.flexural_length()]);
        out.extend(response.deflection);
        out.extend(response.moment);
        out.extend(response.shear);
        out.as_ptr()
    })
}
