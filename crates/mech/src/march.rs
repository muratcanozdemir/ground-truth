//! The North Anatolian earthquakes of 1939 to 1999, and the stress each left for the next.
//!
//! The paths are a few towns and lakes joined by straight lines: close to the fault, not the
//! surveyed rupture. The model is `transfer`'s, with its limits.

use crate::transfer::{Rupture, coulomb};

/// Shear modulus of the crust, MPa.
const MODULUS: f64 = 32e3;

pub struct Quake {
    pub year: f64,
    /// Longitude and latitude, east end first.
    pub path: &'static [[f64; 2]],
    /// Slip used in the model, m.
    pub slip: f64,
}

pub const QUAKES: [Quake; 8] = [
    Quake {
        year: 1939.0,
        path: &[
            [39.6, 39.75],
            [38.77, 39.9],
            [38.1, 40.15],
            [37.35, 40.38],
            [36.95, 40.58],
            [36.0, 40.55],
        ],
        slip: 4.0,
    },
    Quake {
        year: 1942.0,
        path: &[[36.95, 40.6], [36.35, 40.75]],
        slip: 1.5,
    },
    Quake {
        year: 1943.0,
        path: &[
            [36.35, 40.75],
            [35.9, 40.9],
            [34.9, 41.1],
            [34.05, 41.02],
            [33.6, 40.95],
        ],
        slip: 2.5,
    },
    Quake {
        year: 1944.0,
        path: &[[33.6, 40.95], [32.7, 40.88], [32.2, 40.8], [31.35, 40.65]],
        slip: 4.4,
    },
    Quake {
        year: 1957.0,
        path: &[[31.35, 40.65], [30.9, 40.66]],
        slip: 1.0,
    },
    Quake {
        year: 1967.0,
        path: &[[31.2, 40.62], [30.75, 40.66], [30.3, 40.7]],
        slip: 1.5,
    },
    Quake {
        year: 1999.6,
        path: &[
            [30.95, 40.75],
            [30.35, 40.72],
            [29.9, 40.73],
            [29.55, 40.71],
        ],
        slip: 3.0,
    },
    Quake {
        year: 1999.9,
        path: &[[31.55, 40.77], [30.95, 40.77]],
        slip: 3.0,
    },
];

/// The whole fault, from Karlıova in the east to Ganos in the west.
pub const FAULT: [[f64; 2]; 19] = [
    [41.0, 39.3],
    [40.45, 39.45],
    [39.6, 39.75],
    [38.77, 39.9],
    [38.1, 40.15],
    [37.35, 40.38],
    [36.95, 40.6],
    [36.35, 40.75],
    [35.9, 40.9],
    [34.9, 41.1],
    [34.05, 41.02],
    [32.7, 40.88],
    [31.35, 40.65],
    [30.3, 40.7],
    [29.55, 40.71],
    [29.0, 40.8],
    [28.0, 40.85],
    [27.45, 40.75],
    [26.8, 40.6],
];

pub const BOUNDS: [f64; 4] = [26.0, 41.5, 38.9, 41.9]; // west, east, south, north
pub const COLUMNS: usize = 248;
pub const ROWS: usize = 62;

/// Kilometres east and north of the middle of the map, flat.
fn flat([lon, lat]: [f64; 2]) -> [f64; 2] {
    [
        (lon - 34.0) * 111.2 * 40.4f64.to_radians().cos(),
        (lat - 40.4) * 111.2,
    ]
}

fn length(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// Points every `step` km along a path of places, with the direction of the path there.
fn walk(path: &[[f64; 2]], step: f64) -> Vec<([f64; 2], [f64; 2])> {
    let mut out = Vec::new();
    let mut next = 0.5 * step;
    let mut done = 0.0;
    for w in path.windows(2) {
        let (a, b) = (flat(w[0]), flat(w[1]));
        let long = length(a, b);
        while next < done + long {
            let f = (next - done) / long;
            let place = [
                w[0][0] + f * (w[1][0] - w[0][0]),
                w[0][1] + f * (w[1][1] - w[0][1]),
            ];
            out.push((place, [(b[0] - a[0]) / long, (b[1] - a[1]) / long]));
            next += step;
        }
        done += long;
    }
    out
}

/// Change of Coulomb stress, MPa, at a place on a fault of the given strike, after the first
/// `count` earthquakes.
pub fn change(count: usize, place: [f64; 2], strike: [f64; 2], friction: f64) -> f64 {
    let [x, y] = flat(place);
    QUAKES[..count]
        .iter()
        .map(|q| {
            let path: Vec<_> = q.path.iter().map(|&p| flat(p)).collect();
            let rupture = Rupture {
                path: &path,
                slip: q.slip * 1e-3,
            };
            MODULUS * coulomb(rupture.stress(x, y), strike, friction)
        })
        .sum()
}

/// Whether one of the first `count` earthquakes broke the ground within `near` km.
fn broken(count: usize, place: [f64; 2], near: f64) -> bool {
    let p = flat(place);
    QUAKES[..count].iter().any(|q| {
        walk(q.path, near)
            .iter()
            .any(|&(at, _)| length(flat(at), p) < near)
    })
}

/// What the first `count` earthquakes did to the stretch that broke in the next: the mean change
/// of stress, MPa, over the parts of it more than 5 km from any earlier rupture.
pub fn on_next(count: usize, friction: f64) -> f64 {
    let points: Vec<f64> = walk(QUAKES[count].path, 2.0)
        .iter()
        .filter(|(p, _)| !broken(count, *p, 5.0))
        .map(|&(p, strike)| change(count, p, strike, friction))
        .collect();
    points.iter().sum::<f64>() / points.len().max(1) as f64
}

/// The stress on faults running east to west, over the map, row by row from the south.
pub fn map(count: usize, friction: f64) -> Vec<f64> {
    let [west, east, south, north] = BOUNDS;
    let mut out = Vec::with_capacity(COLUMNS * ROWS);
    for j in 0..ROWS {
        for i in 0..COLUMNS {
            let place = [
                west + (east - west) * (i as f64 + 0.5) / COLUMNS as f64,
                south + (north - south) * (j as f64 + 0.5) / ROWS as f64,
            ];
            out.push(change(count, place, [1.0, 0.0], friction));
        }
    }
    out
}

/// Along the whole fault, every 4 km: distance, stress and whether it has already broken.
pub fn along(count: usize, friction: f64) -> Vec<[f64; 3]> {
    walk(&FAULT, 4.0)
        .iter()
        .enumerate()
        .map(|(i, &(p, strike))| {
            let gone = broken(count, p, 6.0);
            [
                4.0 * i as f64 + 2.0,
                change(count, p, strike, friction),
                f64::from(u8::from(gone)),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each rupture is about as long as reported.
    #[test]
    fn lengths() {
        for (q, km) in QUAKES
            .iter()
            .zip([360.0, 60.0, 260.0, 190.0, 40.0, 80.0, 125.0, 55.0])
        {
            let got: f64 = q
                .path
                .windows(2)
                .map(|w| length(flat(w[0]), flat(w[1])))
                .sum();
            assert!((got / km - 1.0).abs() < 0.2, "{}: {got}", q.year);
        }
    }

    /// Every later rupture broke fault that the earlier ones had brought closer to slipping,
    /// whatever the friction.
    #[test]
    fn each_was_loaded_by_those_before() {
        for friction in [0.0, 0.4, 0.8] {
            for (count, next) in QUAKES.iter().enumerate().skip(1) {
                let got = on_next(count, friction);
                assert!(got > 0.05, "{friction} {}: {got}", next.year);
            }
        }
    }
}
