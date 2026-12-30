//! Prints a solution from each solver, one number a line, for `scripts/test_wasm.mjs` to hold the wasm build against.

use mech::beam::{Load, Plate, solve};
use mech::block::{self, Station};
use mech::budget::budget;
use mech::convect::Convection;
use mech::creep::Burgers;
use mech::diffusion::{consolidate, inject, spread};
use mech::dip;
use mech::dynamic::rupture;
use mech::failure::{Slope, Strength, critical};
use mech::fault::{creeping, cycle};
use mech::fold::fold;
use mech::march;
use mech::slider::{Slider, run};
use mech::trigger;
use mech::tsunami::crossing;
use mech::waves::{Field, Layer, amplification};
use mech::wedge::{PUSH, Sandbox};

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

fn slope() -> Vec<f64> {
    let found = critical(&Slope {
        height: 10.0,
        angle: 0.5,
        strength: Strength {
            cohesion: 3e3,
            friction: 0.35,
        },
        weight: 20e3,
        pore_ratio: 0.1,
    })
    .expect("a slip circle");
    vec![found.safety, found.x, found.y, found.radius]
}

fn stick() -> Vec<f64> {
    let slider = Slider {
        a: 0.01,
        b: 0.015,
        distance: 1e-5,
        normal: 5e6,
        stiffness: 0.5 * 5e6 * (0.015 - 0.01) / 1e-5,
        drive: 1e-6,
        damping: 1.25e7,
    };
    run(&slider, 1600.0, 800).friction
}

fn clay() -> Vec<f64> {
    consolidate(false, 0.2, &spread(1e-3, 3.0, 121)).settled
}

fn well() -> Vec<f64> {
    inject(&spread(0.02, 50.0, 121)).1
}

fn sand() -> Vec<f64> {
    let mut sand = Sandbox::new(160, 8, 0.5, 0.4);
    for _ in 0..200 {
        sand.step(PUSH);
    }
    sand.grains.iter().flat_map(|g| [g.x, g.y]).collect()
}

fn mantle() -> Vec<f64> {
    let mut mantle = Convection::new(1e4);
    for _ in 0..100 {
        mantle.step();
    }
    mantle.temperature
}

fn concrete() -> Vec<f64> {
    let body = Burgers {
        maxwell: 8.0,
        delayed: 1.5,
        kelvin: 0.7,
    };
    (0..=300)
        .map(|i| body.strain(f64::from(i) / 50.0, 3.0))
        .collect()
}

fn ismetpasa() -> Vec<f64> {
    let c = cycle(creeping(5e3, 0.01), 2, 3000.0).expect("a cycle");
    [c.sudden, c.quiet].concat()
}

fn main() {
    let cases = [
        ("beam", beam()),
        ("site", site()),
        ("field", field()),
        ("slope", slope()),
        ("stick", stick()),
        ("clay", clay()),
        ("well", well()),
        ("fold", fold(200.0, 2.0, 0.12, 7)),
        ("sand", sand()),
        ("mantle", mantle()),
        ("creep", concrete()),
        ("ismetpasa", ismetpasa()),
        (
            "march",
            march::along(4, 0.4).into_iter().flatten().collect(),
        ),
        ("dynamic", rupture(1.0, 3.0).slip),
        ("dip", {
            let f = dip::Fault {
                top: 3.0,
                width: 20.0,
                dip: 30f64.to_radians(),
                slip: 2.0,
                open: 0.5,
            };
            (0..241)
                .flat_map(|i| f.surface(50.0 * (i as f64 / 120.0 - 1.0)))
                .collect()
        }),
        ("block", {
            let at = |lat, lon, east, north| Station {
                lat,
                lon,
                east,
                north,
            };
            let f = block::fit(&[
                at(36.0, 28.0, -15.0, -20.0),
                at(39.0, 33.0, -20.0, 2.0),
                at(40.0, 30.0, -18.0, -3.0),
            ]);
            let [a, b, c] = block::pole(f.turn);
            vec![f.misfit, a, b, c]
        }),
        (
            "trigger",
            vec![
                trigger::front(5.0, 0.3, 1e8, 0.5),
                trigger::rise(5.0, 4000.0, 1e8, 0.5),
            ],
        ),
        ("budget", {
            let b = budget(100.0, 15.0, 20.0, 150.0, 0.8);
            vec![b.slip, b.moment, b.magnitude]
        }),
        ("tsunami", crossing(500.0, 15e3, 1.0, 10e3, 1500.0).shore),
    ];
    for (name, values) in cases {
        for v in values {
            println!("{name} {v:e}");
        }
    }
}
