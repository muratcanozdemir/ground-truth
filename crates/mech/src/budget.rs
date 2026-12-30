//! What a quiet stretch of fault owes: the slip the plates have asked of it since it last broke,
//! and the size of earthquake that paying it at once would make.

/// Shear modulus of the crust, Pa.
pub const MODULUS: f64 = 32e9;

pub struct Budget {
    /// Slip owed, m.
    pub slip: f64,
    /// Seismic moment, N m.
    pub moment: f64,
    /// Moment magnitude.
    pub magnitude: f64,
}

// ANCHOR: budget
/// A stretch `length` km long, locked from the surface down to `depth` km, loaded at `rate` mm a
/// year for `years`. `locked` is the share of that loading it stores: 1 for a locked fault, less
/// if part of it creeps away.
pub fn budget(length: f64, depth: f64, rate: f64, years: f64, locked: f64) -> Budget {
    let slip = rate * 1e-3 * years * locked;
    // Moment: stiffness × area × slip.
    let moment = MODULUS * (length * 1e3) * (depth * 1e3) * slip;
    Budget {
        slip,
        moment,
        magnitude: (moment.log10() - 9.05) / 1.5,
    }
}
// ANCHOR_END: budget

#[cfg(test)]
mod tests {
    use super::*;

    /// 100 km × 15 km × 3 m is 1.44e20 N m, magnitude 7.41.
    #[test]
    fn by_hand() {
        let b = budget(100.0, 15.0, 20.0, 150.0, 1.0);
        assert!((b.slip - 3.0).abs() < 1e-12);
        assert!((b.moment / 1.44e20 - 1.0).abs() < 1e-12);
        assert!((b.magnitude - 7.41).abs() < 0.005, "{}", b.magnitude);
    }

    /// Ten times the length is two thirds of a magnitude more; a creeping half halves the slip.
    #[test]
    fn scaling() {
        let a = budget(10.0, 15.0, 20.0, 100.0, 1.0);
        let b = budget(100.0, 15.0, 20.0, 100.0, 1.0);
        assert!((b.magnitude - a.magnitude - 2.0 / 3.0).abs() < 1e-12);
        assert!((budget(10.0, 15.0, 20.0, 100.0, 0.5).slip - 1.0).abs() < 1e-12);
    }
}
