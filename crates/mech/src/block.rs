//! A rigid plate on a sphere turns about an axis through the Earth's centre. Given velocities
//! measured at stations, this finds the turning that fits them best, and how badly.

/// Radius of the Earth, km.
pub const RADIUS: f64 = 6371.0;

/// A station: degrees north and east, and velocity east and north in mm a year.
#[derive(Clone, Copy)]
pub struct Station {
    pub lat: f64,
    pub lon: f64,
    pub east: f64,
    pub north: f64,
}

pub struct Fit {
    /// The turning, radians per million years, about axes through (0°N, 0°E), (0°N, 90°E) and
    /// the north pole.
    pub turn: [f64; 3],
    /// Root mean square of what is left over, mm a year.
    pub misfit: f64,
}

// ANCHOR: fit
/// How much each of the three turnings moves a station, east and north. One radian per million
/// years at the Earth's radius is that many km per million years, which is mm a year.
fn rows(lat: f64, lon: f64) -> [[f64; 3]; 2] {
    let (slat, clat) = lat.to_radians().sin_cos();
    let (slon, clon) = lon.to_radians().sin_cos();
    [
        [-slat * clon, -slat * slon, clat].map(|v| v * RADIUS),
        [slon, -clon, 0.0].map(|v| v * RADIUS),
    ]
}

/// The velocity a turning gives a place, `[east, north]` in mm a year.
pub fn velocity(turn: [f64; 3], lat: f64, lon: f64) -> [f64; 2] {
    rows(lat, lon).map(|r| r[0] * turn[0] + r[1] * turn[1] + r[2] * turn[2])
}

/// Least squares: the turning that leaves the smallest sum of squared misses.
pub fn fit(stations: &[Station]) -> Fit {
    // The normal equations, three by three, with the answer's right side in the last column.
    let mut a = [[0.0; 4]; 3];
    for s in stations {
        for (row, seen) in rows(s.lat, s.lon).into_iter().zip([s.east, s.north]) {
            for i in 0..3 {
                for j in 0..3 {
                    a[i][j] += row[i] * row[j];
                }
                a[i][3] += row[i] * seen;
            }
        }
    }
    // ANCHOR_END: fit
    // Elimination with the largest pivot first.
    for k in 0..3 {
        let p = (k..3)
            .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
            .unwrap_or(k);
        a.swap(k, p);
        for i in 0..3 {
            if i != k {
                let f = a[i][k] / a[k][k];
                let pivot = a[k];
                for (v, p) in a[i].iter_mut().zip(pivot) {
                    *v -= f * p;
                }
            }
        }
    }
    let turn = [a[0][3] / a[0][0], a[1][3] / a[1][1], a[2][3] / a[2][2]];
    let left: f64 = stations
        .iter()
        .map(|s| {
            let [east, north] = velocity(turn, s.lat, s.lon);
            (s.east - east).powi(2) + (s.north - north).powi(2)
        })
        .sum();
    Fit {
        turn,
        misfit: (left / (2.0 * stations.len() as f64)).sqrt(),
    }
}

/// The point the plate turns about, `[latitude, longitude]` in degrees, and the rate in degrees
/// per million years, counterclockwise seen from above it.
pub fn pole(turn: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = turn;
    [
        z.atan2(x.hypot(y)).to_degrees(),
        y.atan2(x).to_degrees(),
        (x * x + y * y + z * z).sqrt().to_degrees(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Velocities made from a known turning give it back exactly.
    #[test]
    fn recovers_a_known_turning() {
        let turn = [0.004, 0.006, 0.011];
        let stations: Vec<_> = [(36.0, 28.0), (39.0, 33.0), (40.0, 30.0), (38.0, 36.0)]
            .map(|(lat, lon)| {
                let [east, north] = velocity(turn, lat, lon);
                Station {
                    lat,
                    lon,
                    east,
                    north,
                }
            })
            .to_vec();
        let got = fit(&stations);
        for (g, t) in got.turn.iter().zip(turn) {
            assert!((g - t).abs() < 1e-10, "{g} {t}");
        }
        assert!(got.misfit < 1e-8);
    }

    /// Turning about the north pole moves a place due east, faster nearer the equator.
    #[test]
    fn about_the_north_pole() {
        let turn = [0.0, 0.0, 0.01];
        let [east, north] = velocity(turn, 60.0, 45.0);
        assert!((east - 0.01 * RADIUS * 0.5).abs() < 1e-9 && north.abs() < 1e-12);
        let p = pole(turn);
        assert!((p[0] - 90.0).abs() < 1e-9);
    }
}
