//! The solvers, as the browser calls them.

use std::cell::RefCell;

use mech::beam::{Load, Plate, solve};
use mech::block;
use mech::budget::budget;
use mech::convect::Convection;
use mech::creep::Burgers;
use mech::diffusion::{consolidate, inject, spread};
use mech::dip;
use mech::dynamic;
use mech::failure::{Slope, Strength, critical, limits};
use mech::fault::{creeping, cycle};
use mech::fold;
use mech::march;
use mech::slider::{Slider, run};
use mech::trigger;
use mech::tsunami::crossing;
use mech::waves::{DEEP, Field, Layer, WIDE, amplification, profile};
use mech::wedge::{PUSH, Sandbox, Wedge, surface_slope};

thread_local! {
    static OUT: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static FIELD: RefCell<Option<Field>> = const { RefCell::new(None) };
    static MANTLE: RefCell<Option<Convection>> = const { RefCell::new(None) };
    static SAND: RefCell<Option<Sandbox>> = const { RefCell::new(None) };
}

thread_local! {
    static IN: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Room for `length` numbers from the page, and its address, for the calls that take a list.
#[unsafe(no_mangle)]
pub extern "C" fn input(length: usize) -> *mut f64 {
    IN.with_borrow_mut(|v| {
        v.clear();
        v.resize(length, 0.0);
        v.as_mut_ptr()
    })
}

/// Replaces what the last call left, and returns the address of the new numbers.
fn answer(fill: impl FnOnce(&mut Vec<f64>)) -> *const f64 {
    OUT.with_borrow_mut(|out| {
        out.clear();
        fill(out);
        out.as_ptr()
    })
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
    answer(|out| {
        out.extend([plate.rigidity(), plate.flexural_length()]);
        out.extend(response.deflection);
        out.extend(response.moment);
        out.extend(response.shear);
    })
}

/// Two layers of soil on rock, shaken at `frequency`. Returns
/// `[amplification, spectrum (300 values up to top_frequency).., profile re (101).., im (101)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn site(
    top_thickness: f64,
    top_speed: f64,
    thickness: f64,
    speed: f64,
    density: f64,
    damping: f64,
    rock_speed: f64,
    rock_density: f64,
    frequency: f64,
    top_frequency: f64,
) -> *const f64 {
    let soil = |thickness, speed| Layer {
        thickness,
        speed,
        density,
        damping,
    };
    let layers = [soil(top_thickness, top_speed), soil(thickness, speed)];
    let rock = Layer {
        thickness: 0.0,
        speed: rock_speed,
        density: rock_density,
        damping: 0.0,
    };
    answer(|out| {
        out.push(amplification(&layers, rock, frequency));
        out.extend(
            (1..=300).map(|i| amplification(&layers, rock, top_frequency * i as f64 / 300.0)),
        );
        let shape = profile(&layers, rock, frequency, 101);
        out.extend(shape.iter().map(|c| c.re));
        out.extend(shape.iter().map(|c| c.im));
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn building(ratio: f64, damping: f64) -> f64 {
    mech::waves::building(ratio, damping)
}

/// Starts the 2D wave field afresh. See `mech::waves::Field`.
#[unsafe(no_mangle)]
pub extern "C" fn field_start(speed: f64, half_width: f64, depth: f64, x: u32, y: u32) {
    let source = ((x as usize).min(WIDE - 1), (y as usize).min(DEEP - 1));
    FIELD.set(Some(Field::new(speed, half_width, depth, source)));
}

/// Takes `steps` steps and returns `[time, displacement.., largest surface motion..]`.
#[unsafe(no_mangle)]
pub extern "C" fn field_step(steps: u32) -> *const f64 {
    FIELD.with_borrow_mut(|field| {
        let field = field.get_or_insert_with(|| Field::new(1.0, 1.0, 1.0, (WIDE / 2, DEEP / 2)));
        for _ in 0..steps {
            field.step();
        }
        answer(|out| {
            out.push(field.time);
            out.extend(&field.now);
            out.extend(&field.shaking);
        })
    })
}

/// Where level ground fails, sideways: `[active, passive, active dip, passive dip]`.
#[unsafe(no_mangle)]
pub extern "C" fn rankine(cohesion: f64, friction: f64, vertical: f64) -> *const f64 {
    let out = limits(Strength { cohesion, friction }, vertical);
    answer(|to| to.extend([out.active, out.passive, out.active_dip, out.passive_dip]))
}

/// The worst slip circle of a slope: `[safety, x, y, radius, from, to]`. All zero if none is found.
#[unsafe(no_mangle)]
pub extern "C" fn slope(
    height: f64,
    angle: f64,
    cohesion: f64,
    friction: f64,
    weight: f64,
    pore_ratio: f64,
) -> *const f64 {
    let found = critical(&Slope {
        height,
        angle,
        strength: Strength { cohesion, friction },
        weight,
        pore_ratio,
    });
    answer(|to| match found {
        Some(c) => to.extend([c.safety, c.x, c.y, c.radius, c.from, c.to]),
        None => to.extend([0.0; 6]),
    })
}

/// Drags a block and returns
/// `[critical stiffness, events, last interval, last slip, friction (800).., speed (800)..]`.
/// `ratio` is the spring's stiffness over the critical one.
#[unsafe(no_mangle)]
pub extern "C" fn stick(
    a: f64,
    b: f64,
    distance: f64,
    normal: f64,
    ratio: f64,
    drive: f64,
    damping: f64,
    duration: f64,
) -> *const f64 {
    let mut slider = Slider {
        a,
        b,
        distance,
        normal,
        stiffness: 0.0,
        drive,
        damping,
    };
    let critical = slider.critical_stiffness().abs();
    slider.stiffness = ratio * critical;
    let history = run(&slider, duration, 800);
    let n = history.events.len();
    let interval = if n > 1 {
        history.events[n - 1].0 - history.events[n - 2].0
    } else {
        0.0
    };
    let slip = history.events.last().map_or(0.0, |e| e.1);
    answer(|to| {
        to.extend([critical, n as f64, interval, slip]);
        to.extend(history.friction);
        to.extend(history.speed);
    })
}

/// A loaded clay layer at 121 times: `[times.., settled.., profiles (121 × 101)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn consolidation(both: u32, ramp: f64) -> *const f64 {
    let times = spread(1e-3, 3.0, 121);
    let out = consolidate(both != 0, ramp, &times);
    answer(|to| {
        to.extend(times);
        to.extend(out.settled);
        to.extend(out.profiles.concat());
    })
}

/// Pressure spreading from a well, at 121 times:
/// `[times.., at the fault.., profiles (121 × 401)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn injection() -> *const f64 {
    let times = spread(0.02, 50.0, 121);
    let (profiles, there) = inject(&times);
    answer(|to| {
        to.extend(times);
        to.extend(there);
        to.extend(profiles.concat());
    })
}

/// A squeezed viscous layer: `[dominant wavelength, deflection (600)..]`, in thicknesses.
#[unsafe(no_mangle)]
pub extern "C" fn folded(ratio: f64, sides: f64, strain: f64, seed: u32) -> *const f64 {
    answer(|to| {
        to.push(fold::wavelength(ratio, sides));
        to.extend(fold::fold(ratio, sides, strain, seed.into()));
    })
}

/// An elastic layer: `[wavelength, critical strain, wrinkle height]`, in thicknesses.
#[unsafe(no_mangle)]
pub extern "C" fn wrinkled(ratio: f64, sides: f64, strain: f64) -> *const f64 {
    answer(|to| {
        to.extend([
            fold::wavelength(ratio, sides),
            fold::critical_strain(ratio, sides),
            fold::wrinkle_height(ratio, sides, strain),
        ])
    })
}

/// Growth of a viscous ripple per unit squeeze, at wavenumber `k` times the thickness.
#[unsafe(no_mangle)]
pub extern "C" fn fold_growth(ratio: f64, sides: f64, k: f64) -> f64 {
    fold::growth(ratio, sides, k)
}

/// The critical surface slope of a wedge, radians. See `mech::wedge`.
#[unsafe(no_mangle)]
pub extern "C" fn taper(
    friction: f64,
    base_friction: f64,
    pore: f64,
    base_pore: f64,
    cover: f64,
    dip: f64,
) -> f64 {
    surface_slope(
        Wedge {
            friction,
            base_friction,
            pore,
            base_pore,
            cover,
        },
        dip,
    )
}

/// Fills a box with sand, on a base of friction coefficient `base_friction`.
#[unsafe(no_mangle)]
pub extern "C" fn sand_start(base_friction: f64) {
    SAND.set(Some(Sandbox::new(160, 8, 0.5, base_friction)));
}

/// Pushes the wall for `steps` steps and returns
/// `[how far it has gone, grains, (x, y, radius, layer)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn sand_step(steps: u32) -> *const f64 {
    SAND.with_borrow_mut(|sand| {
        let sand = sand.get_or_insert_with(|| Sandbox::new(160, 8, 0.5, 0.4));
        for _ in 0..steps {
            sand.step(PUSH);
        }
        answer(|to| {
            to.extend([sand.wall, sand.grains.len() as f64]);
            for g in &sand.grains {
                to.extend([g.x, g.y, g.radius, f64::from(g.layer)]);
            }
        })
    })
}

/// Starts convection afresh at Rayleigh number `rayleigh`.
#[unsafe(no_mangle)]
pub extern "C" fn convect_start(rayleigh: f64) {
    MANTLE.set(Some(Convection::new(rayleigh)));
}

/// Takes `steps` steps and returns
/// `[time, Nusselt, rms speed, fastest change, temperature.., (u, v)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn convect_step(steps: u32) -> *const f64 {
    MANTLE.with_borrow_mut(|mantle| {
        let mantle = mantle.get_or_insert_with(|| Convection::new(1e4));
        let mut change = 0.0;
        for _ in 0..steps {
            change = mantle.step();
        }
        answer(|to| {
            to.extend([mantle.time, mantle.nusselt(), mantle.speed(), change]);
            to.extend(&mantle.temperature);
            let side = mech::convect::N + 1;
            for n in 0..side * side {
                let (u, v) = mantle.velocity(n % side, n / side);
                to.extend([u, v]);
            }
        })
    })
}

/// Strain (in elastic strains) at 301 times from 0 to `until`, under a load taken off at `off`.
#[unsafe(no_mangle)]
pub extern "C" fn creep(
    maxwell: f64,
    delayed: f64,
    kelvin: f64,
    off: f64,
    until: f64,
) -> *const f64 {
    let body = Burgers {
        maxwell,
        delayed,
        kelvin,
    };
    answer(|to| to.extend((0..=300).map(|i| body.strain(until * f64::from(i) / 300.0, off))))
}

/// One earthquake cycle of a section that creeps at the top (see `mech::fault::creeping`):
/// `[years to the next, patches, samples, slip in the quake (patches).., slip after it
/// (patches).., (years since, surface slip) (samples)..]`. All zero if there is no cycle.
#[unsafe(no_mangle)]
pub extern "C" fn creeping_cycle(creep_depth: f64, excess: f64) -> *const f64 {
    let found = cycle(creeping(creep_depth, excess), 2, 3000.0);
    answer(|to| match found {
        Some(c) => {
            let interval = c.interval.unwrap_or(0.0);
            to.extend([interval, c.sudden.len() as f64, c.surface.len() as f64]);
            to.extend(c.sudden);
            to.extend(c.quiet);
            to.extend(c.surface.into_iter().flat_map(|(t, s)| [t, s]));
        }
        None => to.extend([0.0; 3]),
    })
}

/// A sudden fall of the sea floor and the wave it sends to a shore (see `mech::tsunami`):
/// `[seconds between frames, places in a frame, frames, depth.., shore.., surface (frames)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn tsunami(deep: f64, shelf: f64, drop: f64, width: f64, until: f64) -> *const f64 {
    let c = crossing(deep, shelf, drop, width, until);
    answer(|to| {
        to.extend([c.every, c.depth.len() as f64, c.shore.len() as f64]);
        to.extend(c.depth);
        to.extend(c.shore);
        to.extend(c.frames);
    })
}

/// The North Anatolian sequence after its first `count` earthquakes (see `mech::march`):
/// `[columns, rows, places along, stress on the next stretch (or NaN), west, east, south, north,
/// quakes, (year, points, (lon, lat)..).., fault points, (lon, lat).., map..,
/// (km, stress, broken)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn march(count: usize, friction: f64) -> *const f64 {
    let count = count.min(march::QUAKES.len());
    let along = march::along(count, friction);
    let next = if (1..march::QUAKES.len()).contains(&count) {
        march::on_next(count, friction)
    } else {
        f64::NAN
    };
    answer(|to| {
        to.extend([march::COLUMNS, march::ROWS, along.len()].map(|n| n as f64));
        to.push(next);
        to.extend(march::BOUNDS);
        to.push(march::QUAKES.len() as f64);
        for q in &march::QUAKES {
            to.extend([q.year, q.path.len() as f64]);
            to.extend(q.path.iter().flatten());
        }
        to.push(march::FAULT.len() as f64);
        to.extend(march::FAULT.iter().flatten());
        to.extend(march::map(count, friction));
        to.extend(along.into_iter().flatten());
    })
}

/// What a quiet fault owes (see `mech::budget`): `[slip m, moment N m, magnitude]`.
#[unsafe(no_mangle)]
pub extern "C" fn owed(length: f64, depth: f64, rate: f64, years: f64, locked: f64) -> *const f64 {
    let b = budget(length, depth, rate, years, locked);
    answer(|to| to.extend([b.slip, b.moment, b.magnitude]))
}

/// A rupture with inertia (see `mech::dynamic`): `[seconds between rows, rows, front speed m/s
/// (or NaN), final slip.., slip rate (rows)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn dynamic_rupture(excess: f64, seconds: f64) -> *const f64 {
    let run = dynamic::rupture(excess, seconds);
    let speed = dynamic::speed(&run, 14e3, 18e3);
    answer(|to| {
        let rows = run.rate.len() / dynamic::ALONG;
        to.extend([run.every, rows as f64, speed]);
        to.extend(run.slip);
        to.extend(run.rate);
    })
}

/// Surface movement above a dipping fault or a dike (see `mech::dip`), at 241 places from
/// `-half` to `half` of its upper edge: `[(along, up)..]`. Lengths in km, `slip` and `open` in m.
#[unsafe(no_mangle)]
pub extern "C" fn dip_surface(
    top: f64,
    width: f64,
    degrees: f64,
    slip: f64,
    open: f64,
    half: f64,
) -> *const f64 {
    let fault = dip::Fault {
        top,
        width,
        dip: degrees.to_radians(),
        slip,
        open,
    };
    answer(|to| {
        for i in 0..241 {
            to.extend(fault.surface(half * (i as f64 / 120.0 - 1.0)));
        }
    })
}

/// Fits a rigid turning to the stations written at `input`, as `lat, lon, east, north` each (see
/// `mech::block`): `[misfit, pole lat, pole lon, degrees/Myr, (east, north fitted)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn fit_block() -> *const f64 {
    let stations: Vec<_> = IN.with_borrow(|v| {
        v.as_chunks::<4>()
            .0
            .iter()
            .map(|&[lat, lon, east, north]| block::Station {
                lat,
                lon,
                east,
                north,
            })
            .collect()
    });
    let fit = block::fit(&stations);
    answer(|to| {
        to.push(fit.misfit);
        to.extend(block::pole(fit.turn));
        for s in &stations {
            to.extend(block::velocity(fit.turn, s.lat, s.lon));
        }
    })
}

/// Water pressure spreading from a source (see `mech::trigger`): `[front m, (rise at 0..=200 of
/// `reach` m).., (front at 0..=200 of `seconds`)..]`.
#[unsafe(no_mangle)]
pub extern "C" fn pressure_front(
    source: f64,
    needed: f64,
    seconds: f64,
    d: f64,
    reach: f64,
) -> *const f64 {
    answer(|to| {
        to.push(trigger::front(source, needed, seconds, d));
        to.extend(
            (0..=200).map(|i| trigger::rise(source, reach * f64::from(i) / 200.0, seconds, d)),
        );
        to.extend(
            (0..=200).map(|i| trigger::front(source, needed, seconds * f64::from(i) / 200.0, d)),
        );
    })
}
