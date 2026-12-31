//! Pickups and buggies: an empty bed makes for a light tail.

use super::*;
use crate::blueprint::{Cowl, Helm, Inlay, Inside, Lever, Line, Seats};
use Finish::{Accent, Black, Chrome, HeadLamp, Paint, Plain, TailLamp};
use Part::{Bonnet, FrontBumper, LampPod, RearBumper, Shell};
use View::{Front, Rear, Side, Top};

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    built("haywain", "Haywain", Class::Pickup, &HAYWAIN,
        Drive { mass: 1450.0, horsepower: 270.0, redline: 5000.0, front: 0.0, slip: 1.8, grip: 1.34, top: 175.0, ..PICKUP_DRIVE }),
    built("millhand", "Millhand", Class::Pickup, &MILLHAND,
        Drive { mass: 1650.0, horsepower: 220.0, redline: 5200.0, front: 0.0, slip: 1.9, grip: 1.32, travel: 0.28, top: 180.0, ..PICKUP_DRIVE }),
    built("dustoff", "Dustoff", Class::Pickup, &DUSTOFF,
        Drive { mass: 1500.0, horsepower: 300.0, redline: 5800.0, grip: 1.42, travel: 0.42, drag: 0.98, top: 190.0, voice: EngineVoice::FOUR, ..PICKUP_DRIVE }),
    built("ironbark", "Ironbark Crew", Class::Pickup, &IRONBARK,
        Drive { mass: 2560.0, horsepower: 450.0, redline: 6000.0, grip: 1.4, travel: 0.4, top: 195.0, voice: EngineVoice::SIX, ..PICKUP_DRIVE }),
    built("quarryman", "Quarryman", Class::Pickup, &QUARRYMAN,
        Drive { mass: 2350.0, horsepower: 300.0, redline: 4800.0, grip: 1.33, travel: 0.36, drag: 1.0, top: 175.0, ..PICKUP_DRIVE }),
    built("outrigger", "Outrigger", Class::Pickup, &OUTRIGGER,
        Drive { mass: 2130.0, horsepower: 285.0, redline: 6600.0, pull: Pull::Even, grip: 1.4, travel: 0.38, drag: 0.95, top: 180.0, voice: EngineVoice::SIX, ..PICKUP_DRIVE }),
    built("steppe", "Steppe", Class::Pickup, &STEPPE,
        Drive { mass: 2580.0, horsepower: 536.0, redline: 6500.0, grip: 1.37, travel: 0.42, drag: 1.05, top: 190.0, ..PICKUP_DRIVE }),
    built("dunehopper", "Dunehopper", Class::Pickup, &DUNEHOPPER,
        Drive { mass: 640.0, horsepower: 150.0, redline: 6200.0, pull: Pull::Even, front: 0.0, slip: 1.9, grip: 1.42, travel: 0.42, drag: 0.8, top: 175.0, voice: EngineVoice::FOUR, ..PICKUP_DRIVE }),
    built("tumbleweed", "Tumbleweed", Class::Pickup, &TUMBLEWEED,
        Drive { mass: 690.0, horsepower: 235.0, redline: 7800.0, pull: Pull::High, front: 0.0, slip: 1.8, grip: 1.4, travel: 0.34, drag: 0.8, top: 201.0, voice: EngineVoice::FOUR, ..PICKUP_DRIVE }),
    built("trophy", "Trophy Bruiser", Class::Pickup, &TROPHY,
        Drive { mass: 2550.0, horsepower: 900.0, redline: 7200.0, pull: Pull::Even, front: 0.4, slip: 1.5, grip: 1.52, brakes: 15.2, travel: 0.55, drag: 1.02, top: 225.0, ..PICKUP_DRIVE }),
];

// What the drawings below are put together from. A `rect!` goes from one corner
// to the other, and a `row!` fits the same thing several times.

macro_rules! rect {
    ($left:expr, $low:expr, $right:expr, $high:expr) => {
        &[
            ($left, $low),
            ($right, $low),
            ($right, $high),
            ($left, $high),
        ]
    };
}

macro_rules! row {
    ($count:expr, $step:expr, $first:expr) => {
        (
            $first.0,
            Detail::Row {
                count: $count,
                step: $step,
                of: &$first.1,
            },
        )
    };
}

const fn plate(
    part: Part,
    view: View,
    outline: Line,
    raise: f32,
    finish: Finish,
) -> (Part, Detail) {
    (
        part,
        Detail::Plate {
            view,
            outline,
            raise,
            finish,
        },
    )
}

const fn round(
    part: Part,
    view: View,
    at: (f32, f32),
    radius: f32,
    raise: f32,
    finish: Finish,
    rim: Finish,
) -> (Part, Detail) {
    (
        part,
        Detail::Round {
            view,
            at,
            radius,
            raise,
            turned: 0.0,
            finish,
            rim,
        },
    )
}

const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> (Part, Detail) {
    (
        part,
        Detail::Slab {
            outline,
            across,
            finish,
        },
    )
}

const fn band(part: Part, view: View, profile: Line, wrap: f32, finish: Finish) -> (Part, Detail) {
    (
        part,
        Detail::Bumper {
            view,
            profile,
            wrap,
            finish,
        },
    )
}

const fn block(
    part: Part,
    at: [f32; 3],
    size: [f32; 3],
    tip: f32,
    finish: Finish,
) -> (Part, Detail) {
    (
        part,
        Detail::Block {
            at,
            size,
            tip,
            finish,
        },
    )
}

const fn tube(
    part: Part,
    path: &'static [[f32; 3]],
    radius: f32,
    finish: Finish,
) -> (Part, Detail) {
    (
        part,
        Detail::Tube {
            path,
            radius,
            finish,
        },
    )
}

const fn drum(
    part: Part,
    from: [f32; 3],
    to: [f32; 3],
    radius: f32,
    finish: Finish,
) -> (Part, Detail) {
    (
        part,
        Detail::Drum {
            from,
            to,
            radius,
            finish,
        },
    )
}

/// A solid axle between the wheels.
const fn axle(along: f32, height: f32, half: f32) -> (Part, Detail) {
    drum(
        Shell,
        [-half, height, along],
        [half, height, along],
        0.055,
        Black,
    )
}

/// A band of paint along the sides.
const fn painted(view: View, outline: Line, colour: [f32; 3]) -> Decal {
    Decal {
        view,
        outline,
        colour,
    }
}

const AMBER: Finish = Finish::Plain([0.8, 0.33, 0.03]);
const PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const STEEL: Finish = Finish::Plain([0.3, 0.3, 0.31]);

/// Ford F-100 of 1953: a cab between rounded wings, and a narrow bed with
/// wings of its own.
#[rustfmt::skip]
const HAYWAIN: Blueprint = Blueprint {
    long: 4.8,
    wide: 1.92,
    high: 1.9,
    axles: [0.86, 3.65],
    wheel: [0.36, 0.18],
    tuck: 0.05,
    ride: 0.42,
    deck: &[(0.0, 1.08), (0.1, 1.14), (0.5, 1.19), (1.5, 1.22), (2.68, 1.22), (2.7, 1.08), (4.8, 1.08)],
    haunch: &[(0.0, -0.13), (0.3, -0.14), (0.9, -0.15), (1.25, -0.11), (1.5, 0.0)],
    crown: 0.05,
    plan: &[(0.0, 0.86), (0.3, 0.93), (0.9, 0.95), (1.35, 0.88), (1.5, 0.86), (2.4, 0.86), (2.68, 0.82), (2.7, 0.71), (4.8, 0.71)],
    section: &[(0.0, 0.03), (0.25, 0.0), (0.7, 0.01), (0.9, 0.06), (1.0, 0.13)],
    nose: &[(0.42, 0.1), (0.6, 0.03), (0.8, 0.0), (0.98, 0.0), (1.12, 0.07)],
    tail: &[],
    corners: [0.15, 0.0],
    arch: 0.42,
    flare: [0.02, 0.0],
    screens: [1.5, 2.67],
    roof: &[(1.84, 1.83), (2.0, 1.88), (2.3, 1.9), (2.5, 1.85), (2.58, 1.78)],
    roof_plan: &[(1.8, 0.62), (2.3, 0.65), (2.58, 0.6)],
    panes: &[
        [(1.63, 1.27), (1.82, 1.27), (1.84, 1.74), (1.82, 1.74)],
        [(1.86, 1.27), (2.38, 1.27), (2.36, 1.76), (1.88, 1.76)],
    ],
    frames: [0.05, 0.16],
    doors: &[1.48, 2.44],
    cabin: Cabin::Pickup,
    rims: Rims::Steel,
    classic: true,
    paint: [0.32, 0.55, 0.45],
    accent: CREAM,
    lamps: (0.7, 0.86),
    inside: Inside {
        // Painted metal with two dials let into it, over an open floor.
        cowl: Cowl::Flush,
        dials: (0.055, 0.13),
        helm: Helm { radius: 0.205, thick: 0.0125, rim: [0.8, 0.76, 0.62], spokes: &[180.0, 60.0, -60.0], spoke: 0.02, hub: 0.045, square: false },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.27, 0.47, 0.385],
        band: [0.6, 0.57, 0.47],
        lining: [0.6, 0.57, 0.48],
        seat: [0.36, 0.13, 0.07],
        leather: true,
        bright: [0.85, 0.8, 0.66],
        thin: true,
        tunnel: 0.0,
        inlays: &[
            Inlay::Plate((0.04, 0.12), (0.2, 0.06), [0.7, 0.7, 0.7]),
            Inlay::Knobs((0.04, 0.17), 4, 0.05),
            Inlay::Plate((0.42, 0.125), (0.32, 0.08), [0.24, 0.42, 0.34]),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // The wide mouth with two bars and a post, between the lamps.
        plate(FrontBumper, Front, &[(-0.5, 0.66), (0.5, 0.66), (0.6, 0.78), (0.52, 0.94), (-0.52, 0.94), (-0.6, 0.78)], 0.008, Black),
        plate(FrontBumper, Front, &[(-0.56, 0.84), (0.56, 0.84), (0.54, 0.9), (-0.54, 0.9)], 0.045, Accent),
        plate(FrontBumper, Front, &[(-0.52, 0.71), (0.52, 0.71), (0.56, 0.77), (-0.56, 0.77)], 0.045, Accent),
        plate(FrontBumper, Front, &[(-0.05, 0.69), (0.05, 0.69), (0.08, 0.92), (-0.08, 0.92)], 0.06, Accent),
        round(FrontBumper, Front, (0.71, 0.86), 0.098, 0.05, HeadLamp, Chrome),
        round(FrontBumper, Front, (0.7, 0.68), 0.045, 0.03, AMBER, Chrome),
        band(FrontBumper, Front, &[(0.46, 0.05), (0.48, 0.1), (0.54, 0.11), (0.6, 0.1), (0.62, 0.05)], 0.22, Chrome),
        block(FrontBumper, [0.38, 0.56, -0.12], [0.06, 0.2, 0.05], 0.0, Chrome),
        // The edge along the bonnet, and its badge without a name.
        slab(Bonnet, &[(0.1, 1.14), (0.5, 1.23), (1.2, 1.25), (1.2, 1.27), (0.5, 1.26), (0.08, 1.2)], (-0.02, 0.02), Chrome),
        plate(Bonnet, Front, &[(-0.2, 1.0), (0.2, 1.0), (0.13, 1.07), (-0.13, 1.07)], 0.02, Chrome),
        plate(Shell, Top, rect!(-0.6, 1.4, 0.6, 1.46), 0.006, Black),
        // Between the cab and the bed, and running boards.
        slab(Shell, rect!(2.63, 0.42, 2.69, 1.225), (-0.8, 0.8), Paint),
        slab(Shell, rect!(1.26, 0.38, 3.12, 0.43), (0.6, 0.93), Black),
        slab(Shell, rect!(1.26, 0.39, 3.12, 0.42), (0.93, 0.945), Chrome),
        // Wings beside the bed.
        slab(Shell, &[(3.0, 0.42), (3.04, 0.62), (3.14, 0.82), (3.34, 0.97), (3.6, 1.02), (3.86, 0.99), (4.1, 0.87), (4.28, 0.68), (4.36, 0.45),
            (4.08, 0.42), (4.02, 0.6), (3.88, 0.74), (3.65, 0.8), (3.42, 0.74), (3.28, 0.6), (3.22, 0.42)], (0.69, 0.86), Paint),
        slab(Shell, &[(3.05, 0.42), (3.09, 0.6), (3.19, 0.78), (3.37, 0.91), (3.61, 0.96), (3.84, 0.93), (4.06, 0.82), (4.22, 0.64), (4.29, 0.45),
            (4.08, 0.42), (4.02, 0.6), (3.88, 0.74), (3.65, 0.8), (3.42, 0.74), (3.28, 0.6), (3.22, 0.42)], (0.86, 0.915), Paint),
        slab(Shell, &[(3.12, 0.42), (3.15, 0.58), (3.25, 0.73), (3.41, 0.84), (3.62, 0.89), (3.82, 0.87), (4.0, 0.76), (4.15, 0.6), (4.2, 0.44),
            (4.08, 0.42), (4.02, 0.6), (3.88, 0.74), (3.65, 0.8), (3.42, 0.74), (3.28, 0.6), (3.22, 0.42)], (0.915, 0.945), Paint),
        // Rails and posts of the bed.
        slab(Shell, rect!(2.71, 1.05, 4.82, 1.1), (0.69, 0.75), Paint),
        row!(3, [0.0, 0.0, 0.97], block(Shell, [0.725, 0.78, 2.78], [0.03, 0.6, 0.07], 0.0, Paint)),
        // The tailgate with its frame, lamps on stalks, bumper.
        plate(Shell, Rear, rect!(-0.6, 0.6, 0.6, 0.66), 0.015, Paint),
        plate(Shell, Rear, rect!(-0.6, 0.96, 0.6, 1.02), 0.015, Paint),
        plate(Shell, Rear, rect!(-0.6, 0.66, -0.54, 0.96), 0.015, Paint),
        plate(Shell, Rear, rect!(0.54, 0.66, 0.6, 0.96), 0.015, Paint),
        block(Shell, [0.79, 0.72, 4.56], [0.14, 0.03, 0.03], 0.0, Black),
        drum(Shell, [0.82, 0.74, 4.48], [0.82, 0.74, 4.6], 0.062, Black),
        drum(Shell, [0.82, 0.74, 4.6], [0.82, 0.74, 4.615], 0.05, TailLamp),
        band(RearBumper, Rear, &[(0.44, 0.02), (0.46, 0.08), (0.56, 0.08), (0.58, 0.02)], 0.05, Chrome),
        plate(RearBumper, Rear, rect!(-0.5, 0.6, -0.2, 0.75), 0.03, PLATE),
        axle(0.86, 0.36, 0.7),
        axle(3.65, 0.36, 0.7),
        drum(Shell, [0.5, 0.36, 3.9], [0.5, 0.36, 4.84], 0.035, Chrome),
    ],
    ..Blueprint::PLAIN
};

/// Chevrolet C10 of 1967: slab sides with a crease, and a lip over the grille.
#[rustfmt::skip]
const MILLHAND: Blueprint = Blueprint {
    long: 4.78,
    wide: 2.0,
    high: 1.79,
    axles: [0.83, 3.75],
    wheel: [0.355, 0.22],
    tuck: 0.05,
    ride: 0.36,
    deck: &[(0.0, 1.05), (0.1, 1.08), (1.45, 1.15), (2.8, 1.14), (2.82, 1.1), (4.78, 1.1)],
    haunch: &[(0.0, -0.02), (0.6, -0.02), (1.4, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.95), (0.4, 0.98), (1.4, 0.985), (4.4, 0.985), (4.78, 0.97)],
    section: &[(0.0, 0.07), (0.32, 0.015), (0.36, 0.0), (0.68, 0.0), (0.74, 0.02), (1.0, 0.09)],
    nose: &[(0.36, 0.1), (0.6, 0.05), (0.93, 0.05), (0.97, 0.0), (1.08, 0.03)],
    tail: &[(0.36, 0.06), (0.5, 0.0)],
    corners: [0.1, 0.03],
    arch: 0.42,
    flare: [0.015, 0.015],
    screens: [1.46, 2.79],
    roof: &[(1.92, 1.73), (2.05, 1.77), (2.4, 1.79), (2.62, 1.75), (2.67, 1.71)],
    roof_plan: &[(1.9, 0.68), (2.67, 0.67)],
    panes: &[
        [(1.59, 1.19), (1.86, 1.19), (1.95, 1.67), (1.93, 1.67)],
        [(1.89, 1.19), (2.52, 1.19), (2.49, 1.69), (1.98, 1.69)],
    ],
    frames: [0.045, 0.1],
    doors: &[1.46, 2.56],
    cabin: Cabin::Pickup,
    rims: Rims::Steel,
    classic: true,
    paint: [0.72, 0.29, 0.06],
    accent: WHITE,
    lamps: (0.78, 0.8),
    inside: Inside {
        // A black pad over painted metal.
        cowl: Cowl::Wide,
        dials: (0.052, 0.13),
        helm: Helm { radius: 0.2, thick: 0.014, rim: [0.05, 0.05, 0.05], spokes: &[100.0, -100.0], spoke: 0.045, hub: 0.05, square: false },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.1, 0.095, 0.09],
        band: [0.6, 0.24, 0.055],
        lining: [0.72, 0.68, 0.6],
        seat: [0.5, 0.36, 0.22],
        leather: true,
        bright: [0.86, 0.82, 0.72],
        tunnel: 0.0,
        inlays: &[
            Inlay::Plate((0.03, 0.17), (0.2, 0.055), [0.68, 0.68, 0.69]),
            Inlay::Knobs((0.03, 0.225), 5, 0.045),
            Inlay::Plate((0.42, 0.19), (0.34, 0.09), [0.55, 0.22, 0.05]),
            Inlay::Plate((0.42, 0.155), (0.3, 0.008), [0.7, 0.7, 0.7]),
            Inlay::RoundVent((0.65, 0.12), 0.035),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // A framed grille with one bar, the lamps in its ends.
        plate(FrontBumper, Front, rect!(-0.9, 0.68, 0.9, 0.93), 0.012, Accent),
        plate(FrontBumper, Front, rect!(-0.63, 0.71, 0.63, 0.9), 0.022, Black),
        block(FrontBumper, [0.0, 0.805, 0.0], [1.28, 0.045, 0.08], 0.0, Chrome),
        row!(2, [0.0, 0.12, 0.0], block(FrontBumper, [0.0, 0.745, 0.02], [1.24, 0.012, 0.08], 0.0, STEEL)),
        round(FrontBumper, Front, (0.77, 0.805), 0.092, 0.04, HeadLamp, Chrome),
        plate(FrontBumper, Front, rect!(0.52, 0.86, 0.62, 0.89), 0.035, AMBER),
        band(FrontBumper, Front, &[(0.42, 0.04), (0.45, 0.1), (0.54, 0.11), (0.57, 0.09), (0.58, 0.04)], 0.26, Chrome),
        plate(Bonnet, Front, rect!(-0.86, 0.975, 0.86, 1.0), 0.012, Chrome),
        plate(Shell, Top, rect!(-0.74, 1.36, 0.74, 1.44), 0.006, Black),
        plate(Shell, Side, rect!(0.1, 0.72, 0.2, 0.76), 0.01, AMBER),
        slab(Shell, rect!(2.75, 0.5, 2.8, 1.145), (-0.9, 0.9), Paint),
        // The tail: upright lamps in the corners and a bright band.
        plate(Shell, Rear, rect!(-0.74, 0.66, 0.74, 0.86), 0.01, Accent),
        row!(2, [0.0, 0.215, 0.0], block(Shell, [0.0, 0.65, 4.78], [1.48, 0.015, 0.05], 0.0, Chrome)),
        plate(Shell, Rear, rect!(-0.785, 0.5, -0.77, 1.08), 0.004, Black),
        plate(Shell, Rear, rect!(0.77, 0.5, 0.785, 1.08), 0.004, Black),
        plate(Shell, Rear, rect!(0.81, 0.62, 0.93, 0.98), 0.01, Chrome),
        plate(Shell, Rear, rect!(0.825, 0.72, 0.915, 0.965), 0.022, TailLamp),
        plate(Shell, Rear, rect!(0.825, 0.635, 0.915, 0.71), 0.022, PLATE),
        band(RearBumper, Rear, &[(0.4, 0.03), (0.43, 0.09), (0.54, 0.09), (0.57, 0.03)], 0.2, Chrome),
        plate(RearBumper, Rear, rect!(-0.17, 0.42, 0.17, 0.55), 0.1, PLATE),
        axle(0.83, 0.355, 0.7),
        axle(3.75, 0.355, 0.7),
        drum(Shell, [0.62, 0.32, 4.1], [0.62, 0.32, 4.7], 0.035, STEEL),
    ],
    decals: &[
        painted(Side, rect!(0.0, 0.605, 4.8, 0.855), WHITE),
        painted(Side, rect!(0.0, 0.845, 4.8, 0.865), CREAM),
        painted(Side, rect!(0.0, 0.595, 4.8, 0.615), CREAM),
        painted(Side, rect!(2.795, 0.38, 2.815, 1.12), BLACK),
        painted(Top, rect!(-1.1, 1.7, 1.1, 2.75), WHITE),
    ],
    ..Blueprint::PLAIN
};

/// Toyota Hilux of the 1980s: a small square cab on tall tyres, with lamps on
/// the hoop behind it.
#[rustfmt::skip]
const DUSTOFF: Blueprint = Blueprint {
    long: 4.45,
    wide: 1.74,
    high: 1.76,
    axles: [0.73, 3.35],
    wheel: [0.39, 0.27],
    tuck: -0.02,
    ride: 0.52,
    deck: &[(0.0, 1.02), (0.06, 1.05), (1.25, 1.14), (2.36, 1.14), (2.38, 1.12), (4.45, 1.12)],
    crown: 0.02,
    plan: &[(0.0, 0.8), (0.3, 0.82), (4.2, 0.82), (4.45, 0.81)],
    section: &[(0.0, 0.04), (0.2, 0.01), (0.56, 0.0), (0.61, 0.018), (1.0, 0.045)],
    nose: &[(0.52, 0.08), (0.7, 0.02), (0.85, 0.0), (1.02, 0.03)],
    corners: [0.06, 0.02],
    arch: 0.45,
    flare: [0.05, 0.05],
    boxy: true,
    screens: [1.26, 2.36],
    roof: &[(1.7, 1.71), (1.85, 1.75), (2.15, 1.76), (2.27, 1.72)],
    roof_plan: &[(1.7, 0.62), (2.3, 0.61)],
    panes: &[
        [(1.38, 1.19), (1.62, 1.19), (1.72, 1.64), (1.7, 1.64)],
        [(1.65, 1.19), (2.2, 1.19), (2.17, 1.66), (1.75, 1.66)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.27, 2.22],
    cabin: Cabin::Pickup,
    rims: Rims::Spokes(8),
    paint: RED,
    accent: WHITE,
    lamps: (0.6, 0.87),
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.055, 0.14),
        helm: Helm { radius: 0.19, thick: 0.014, rim: [0.06, 0.055, 0.05], spokes: &[105.0, -105.0], spoke: 0.05, hub: 0.06, square: true },
        lever: Lever::Long,
        dash: [0.23, 0.165, 0.115],
        band: [0.17, 0.12, 0.085],
        lining: [0.55, 0.47, 0.37],
        seat: [0.36, 0.25, 0.16],
        bright: [0.7, 0.33, 0.06],
        tunnel: 0.06,
        inlays: &[
            Inlay::Vent((-0.03, 0.105), (0.12, 0.045)),
            Inlay::Vent((0.1, 0.105), (0.12, 0.045)),
            Inlay::Vent((0.6, 0.105), (0.11, 0.045)),
            Inlay::Vent((-0.6, 0.105), (0.11, 0.045)),
            Inlay::Plate((0.035, 0.165), (0.2, 0.05), [0.04, 0.04, 0.045]),
            Inlay::Knobs((0.035, 0.225), 4, 0.05),
            Inlay::Plate((0.4, 0.2), (0.34, 0.085), [0.2, 0.145, 0.1]),
            Inlay::Grip((0.4, 0.125), 0.24),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // Black grille, square lamps, orange corners.
        plate(FrontBumper, Front, rect!(-0.79, 0.77, 0.79, 0.98), 0.01, Black),
        row!(4, [0.0, 0.042, 0.0], block(FrontBumper, [0.0, 0.806, 0.01], [0.84, 0.012, 0.06], 0.0, STEEL)),
        plate(FrontBumper, Front, rect!(-0.1, 0.86, 0.1, 0.91), 0.028, Chrome),
        plate(FrontBumper, Front, rect!(0.45, 0.785, 0.69, 0.965), 0.02, Chrome),
        plate(FrontBumper, Front, rect!(0.465, 0.8, 0.675, 0.95), 0.03, HeadLamp),
        plate(FrontBumper, Front, rect!(0.705, 0.79, 0.785, 0.96), 0.022, AMBER),
        plate(FrontBumper, Side, rect!(0.08, 0.79, 0.2, 0.96), 0.008, AMBER),
        band(FrontBumper, Front, &[(0.55, 0.04), (0.57, 0.12), (0.7, 0.12), (0.72, 0.04)], 0.2, Chrome),
        plate(FrontBumper, Front, rect!(-0.4, 0.59, 0.4, 0.68), 0.135, Black),
        plate(FrontBumper, Front, rect!(0.5, 0.6, 0.66, 0.67), 0.135, AMBER),
        slab(FrontBumper, &[(0.02, 0.52), (0.42, 0.36), (0.46, 0.38), (0.06, 0.55)], (-0.36, 0.36), Black),
        // Bull bar.
        tube(FrontBumper, &[[-0.5, 0.6, -0.14], [-0.48, 0.98, -0.13], [-0.38, 1.04, -0.12], [0.38, 1.04, -0.12], [0.48, 0.98, -0.13], [0.5, 0.6, -0.14]], 0.026, Black),
        tube(FrontBumper, &[[-0.49, 0.8, -0.14], [0.49, 0.8, -0.14]], 0.02, Black),
        plate(Bonnet, Top, rect!(-0.3, 0.7, 0.3, 1.0), 0.03, Paint),
        plate(Bonnet, Top, rect!(-0.25, 0.68, 0.25, 0.72), 0.036, Black),
        plate(Shell, Top, rect!(-0.6, 1.17, 0.6, 1.25), 0.006, Black),
        slab(Shell, rect!(2.33, 0.6, 2.37, 1.143), (-0.76, 0.76), Paint),
        // The hoop in the bed, with four lamps.
        tube(Shell, &[[-0.66, 0.8, 2.52], [-0.65, 1.72, 2.52], [-0.56, 1.84, 2.52], [0.56, 1.84, 2.52], [0.65, 1.72, 2.52], [0.66, 0.8, 2.52]], 0.036, Black),
        tube(Shell, &[[0.62, 1.76, 2.52], [0.67, 1.15, 3.2]], 0.03, Black),
        row!(4, [0.29, 0.0, 0.0], drum(LampPod, [-0.435, 1.86, 2.51], [-0.435, 1.86, 2.42], 0.098, Black)),
        row!(4, [0.29, 0.0, 0.0], drum(LampPod, [-0.435, 1.86, 2.422], [-0.435, 1.86, 2.41], 0.085, HeadLamp)),
        // The tail.
        plate(Shell, Rear, rect!(-0.62, 0.72, 0.62, 0.735), 0.006, Black),
        plate(Shell, Rear, rect!(0.63, 0.72, 0.64, 1.1), 0.004, Black),
        plate(Shell, Rear, rect!(0.66, 0.74, 0.78, 1.06), 0.01, Black),
        plate(Shell, Rear, rect!(0.67, 0.92, 0.77, 1.05), 0.02, TailLamp),
        plate(Shell, Rear, rect!(0.67, 0.84, 0.77, 0.91), 0.02, AMBER),
        plate(Shell, Rear, rect!(0.67, 0.75, 0.77, 0.83), 0.02, PLATE),
        band(RearBumper, Rear, &[(0.53, 0.02), (0.55, 0.1), (0.66, 0.1), (0.68, 0.02)], 0.1, Black),
        plate(RearBumper, Rear, rect!(-0.17, 0.55, 0.17, 0.66), 0.11, PLATE),
        block(Shell, [0.74, 0.42, 1.24], [0.27, 0.34, 0.015], 0.1, Black),
        block(Shell, [0.74, 0.42, 3.86], [0.27, 0.34, 0.015], 0.1, Black),
        axle(0.73, 0.39, 0.7),
        axle(3.35, 0.39, 0.7),
        drum(Shell, [0.12, 0.39, 0.55], [0.12, 0.39, 0.9], 0.13, Black),
        drum(Shell, [0.55, 0.46, 3.6], [0.55, 0.46, 4.5], 0.032, STEEL),
    ],
    decals: &[
        painted(Side, rect!(2.365, 0.54, 2.385, 1.13), BLACK),
        // Three stripes that climb to the bed.
        painted(Side, &[(0.0, 0.86), (2.0, 0.86), (2.6, 0.98), (4.45, 0.98), (4.45, 1.04), (2.55, 1.04), (1.95, 0.92), (0.0, 0.92)], [0.85, 0.5, 0.05]),
        painted(Side, &[(0.0, 0.79), (2.05, 0.79), (2.65, 0.91), (4.45, 0.91), (4.45, 0.96), (2.6, 0.96), (2.0, 0.84), (0.0, 0.84)], [0.85, 0.27, 0.03]),
        painted(Side, &[(0.0, 0.74), (2.1, 0.74), (2.7, 0.86), (4.45, 0.86), (4.45, 0.89), (2.65, 0.89), (2.05, 0.77), (0.0, 0.77)], [0.9, 0.9, 0.87]),
    ],
    ..Blueprint::PLAIN
};

/// Ford F-150 Raptor of 2017 with a crew cab: very wide, with lamps that clasp
/// a black grille and a bar across it.
#[rustfmt::skip]
const IRONBARK: Blueprint = Blueprint {
    long: 5.82,
    wide: 2.19,
    high: 1.99,
    axles: [0.95, 4.66],
    wheel: [0.435, 0.32],
    tuck: 0.03,
    ride: 0.56,
    deck: &[(0.0, 1.3), (0.12, 1.35), (1.62, 1.4), (2.18, 1.39), (2.45, 1.44), (4.02, 1.44), (5.82, 1.45)],
    haunch: &[(0.0, -0.04), (1.4, -0.03), (1.65, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.97), (0.4, 1.02), (1.5, 1.02), (1.7, 1.0), (3.9, 1.0), (4.2, 1.02), (5.4, 1.02), (5.82, 0.98)],
    section: &[(0.0, 0.07), (0.2, 0.02), (0.5, 0.03), (0.75, 0.0), (1.0, 0.07)],
    nose: &[(0.56, 0.12), (0.75, 0.0), (1.22, 0.0), (1.35, 0.06)],
    tail: &[(0.56, 0.08), (0.75, 0.0)],
    corners: [0.14, 0.04],
    arch: 0.5,
    flare: [0.07, 0.07],
    boxy: true,
    screens: [1.64, 4.0],
    roof: &[(2.28, 1.92), (2.61, 1.975), (3.28, 1.99), (3.84, 1.94)],
    roof_plan: &[(2.2, 0.69), (3.0, 0.7), (3.9, 0.68)],
    panes: &[
        [(1.98, 1.44), (2.68, 1.49), (2.68, 1.87), (2.38, 1.87)],
        [(2.76, 1.49), (3.44, 1.49), (3.44, 1.87), (2.76, 1.88)],
        [(3.5, 1.49), (3.7, 1.49), (3.64, 1.86), (3.5, 1.87)],
    ],
    frames: [0.05, 0.08],
    doors: &[1.72, 2.72, 3.7],
    cabin: Cabin::Pickup,
    rims: Rims::Spokes(6),
    paint: [0.02, 0.16, 0.5],
    accent: BLACK,
    lamps: (0.8, 1.08),
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.055, 0.17),
        helm: Helm { radius: 0.185, thick: 0.019, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 88.0, -88.0], spoke: 0.055, hub: 0.062, square: false },
        lever: Lever::Automatic,
        dash: [0.08, 0.08, 0.09],
        band: [0.13, 0.14, 0.16],
        lining: [0.2, 0.2, 0.21],
        seat: [0.05, 0.1, 0.2],
        leather: true,
        bright: [0.05, 0.25, 0.6],
        tunnel: 0.36,
        inlays: &[
            Inlay::Screen((0.02, 0.15), (0.22, 0.12), [0.05, 0.16, 0.32]),
            Inlay::Vent((-0.13, 0.14), (0.05, 0.11)),
            Inlay::Vent((0.17, 0.14), (0.05, 0.11)),
            Inlay::Vent((0.64, 0.12), (0.12, 0.06)),
            Inlay::Vent((-0.64, 0.12), (0.12, 0.06)),
            Inlay::Knobs((0.02, 0.235), 6, 0.045),
            Inlay::Plate((0.42, 0.2), (0.38, 0.08), [0.1, 0.1, 0.11]),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // Grille with its bar, and three small lamps in it.
        plate(FrontBumper, Front, &[(-0.7, 0.85), (0.7, 0.85), (0.74, 1.28), (-0.74, 1.28)], 0.012, Black),
        block(FrontBumper, [0.0, 1.09, 0.0], [1.36, 0.17, 0.08], 0.0, STEEL),
        block(FrontBumper, [0.0, 1.09, -0.02], [1.22, 0.1, 0.08], 0.0, Black),
        row!(2, [0.0, 0.05, 0.0], block(FrontBumper, [0.0, 0.9, 0.02], [1.2, 0.012, 0.08], 0.0, STEEL)),
        row!(3, [0.3, 0.0, 0.0], block(FrontBumper, [-0.3, 1.235, 0.0], [0.1, 0.026, 0.08], 0.0, AMBER)),
        // The lamps, open towards the middle.
        plate(FrontBumper, Front, rect!(0.68, 0.87, 0.97, 1.28), 0.014, Black),
        plate(FrontBumper, Front, rect!(0.74, 1.225, 0.95, 1.262), 0.024, HeadLamp),
        plate(FrontBumper, Front, rect!(0.913, 0.927, 0.95, 1.225), 0.024, HeadLamp),
        plate(FrontBumper, Front, rect!(0.74, 0.89, 0.95, 0.927), 0.024, HeadLamp),
        plate(FrontBumper, Front, rect!(0.77, 1.02, 0.87, 1.13), 0.03, HeadLamp),
        plate(FrontBumper, Side, rect!(0.14, 0.96, 0.3, 1.2), 0.03, AMBER),
        // A bumper cut away at its ends, over a skid plate.
        band(FrontBumper, Front, &[(0.62, 0.02), (0.64, 0.12), (0.8, 0.12), (0.83, 0.02)], 0.16, Black),
        block(FrontBumper, [0.68, 0.72, -0.09], [0.2, 0.08, 0.1], 0.0, HeadLamp),
        slab(FrontBumper, &[(-0.1, 0.62), (0.4, 0.42), (0.46, 0.44), (-0.06, 0.68)], (-0.44, 0.44), STEEL),
        block(FrontBumper, [0.4, 0.66, -0.13], [0.05, 0.09, 0.06], 0.0, Chrome),
        // Bonnet: a raised middle with vents.
        plate(Bonnet, Top, &[(-0.42, 0.3), (0.42, 0.3), (0.52, 1.5), (-0.52, 1.5)], 0.03, Paint),
        plate(Bonnet, Top, rect!(-0.26, 0.75, 0.26, 1.0), 0.038, Black),
        plate(Bonnet, Top, rect!(0.56, 0.95, 0.72, 1.25), 0.01, Black),
        plate(Shell, Top, rect!(-0.78, 1.54, 0.78, 1.62), 0.006, Black),
        plate(Shell, Side, &[(1.5, 1.06), (1.66, 1.06), (1.7, 1.28), (1.54, 1.28)], 0.03, Black),
        // Steps and handles.
        slab(Shell, rect!(1.56, 0.48, 4.04, 0.56), (0.86, 1.06), Black),
        plate(Shell, Side, rect!(2.46, 1.26, 2.64, 1.3), 0.012, Black),
        plate(Shell, Side, rect!(3.44, 1.26, 3.62, 1.3), 0.012, Black),
        slab(Shell, rect!(3.96, 0.7, 4.02, 1.445), (-0.93, 0.93), Paint),
        // The tail, with a black board across the gate.
        plate(Shell, Rear, rect!(-0.74, 0.98, 0.74, 1.2), 0.014, Black),
        plate(Shell, Rear, rect!(0.79, 0.9, 0.95, 1.36), 0.012, Black),
        plate(Shell, Rear, rect!(0.8, 0.91, 0.94, 1.05), 0.024, TailLamp),
        plate(Shell, Rear, rect!(0.8, 1.06, 0.94, 1.13), 0.024, PLATE),
        plate(Shell, Rear, rect!(0.8, 1.14, 0.94, 1.35), 0.024, TailLamp),
        band(RearBumper, Rear, &[(0.6, 0.02), (0.62, 0.12), (0.77, 0.12), (0.8, 0.02)], 0.2, Black),
        plate(RearBumper, Rear, rect!(-0.17, 0.64, 0.17, 0.75), 0.13, PLATE),
        slab(RearBumper, &[(5.6, 1.44), (5.86, 1.45), (5.88, 1.49), (5.84, 1.49)], (-0.9, 0.9), Black),
        drum(Shell, [0.5, 0.54, 5.3], [0.5, 0.54, 5.98], 0.055, Chrome),
        axle(0.95, 0.46, 0.8),
        axle(4.66, 0.44, 0.8),
        drum(Shell, [-0.1, 0.44, 4.45], [-0.1, 0.44, 4.88], 0.16, Black),
    ],
    decals: &[
        painted(Side, rect!(4.0, 0.6, 4.02, 1.42), BLACK),
        // Splashes of black over the wheels of the bed.
        painted(Side, &[(4.1, 1.42), (4.42, 1.42), (5.2, 0.98), (4.6, 0.98)], BLACK),
        painted(Side, &[(4.55, 1.42), (4.72, 1.42), (5.5, 1.0), (5.3, 1.0)], BLACK),
        painted(Side, rect!(0.0, 0.3, 5.9, 0.66), BLACK),
    ],
    ..Blueprint::PLAIN
};

/// Dodge Ram 2500 of 1994: a tall bonnet and grille like a lorry's, with the
/// front wings well below them.
#[rustfmt::skip]
const QUARRYMAN: Blueprint = Blueprint {
    long: 5.66,
    wide: 2.02,
    high: 1.93,
    axles: [0.92, 4.34],
    wheel: [0.395, 0.26],
    tuck: 0.03,
    ride: 0.5,
    deck: &[(0.0, 1.22), (0.12, 1.28), (0.6, 1.31), (1.56, 1.32), (3.04, 1.29), (3.06, 1.24), (5.66, 1.24)],
    haunch: &[(0.0, -0.2), (0.5, -0.19), (1.1, -0.15), (1.6, -0.02), (1.75, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.93), (0.4, 0.98), (1.3, 0.985), (5.4, 0.985), (5.66, 0.97)],
    section: &[(0.0, 0.05), (0.25, 0.01), (0.6, 0.0), (0.85, 0.02), (1.0, 0.09)],
    nose: &[(0.5, 0.1), (0.7, 0.04), (1.0, 0.03), (1.18, 0.0), (1.3, 0.05)],
    tail: &[(0.5, 0.05), (0.65, 0.0)],
    corners: [0.17, 0.03],
    arch: 0.45,
    flare: [0.03, 0.03],
    screens: [1.58, 3.03],
    roof: &[(2.12, 1.86), (2.3, 1.91), (2.65, 1.93), (2.88, 1.88)],
    roof_plan: &[(2.1, 0.68), (2.9, 0.67)],
    panes: &[
        [(1.73, 1.36), (2.0, 1.36), (2.13, 1.8), (2.1, 1.8)],
        [(2.03, 1.36), (2.74, 1.36), (2.7, 1.82), (2.16, 1.82)],
    ],
    frames: [0.045, 0.1],
    doors: &[1.64, 2.8],
    cabin: Cabin::Pickup,
    rims: Rims::Steel,
    paint: [0.3, 0.02, 0.035],
    accent: SILVER,
    lamps: (0.72, 0.9),
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.052, 0.13),
        helm: Helm { radius: 0.195, thick: 0.016, rim: [0.2, 0.15, 0.11], spokes: &[110.0, -110.0, 82.0, -82.0], spoke: 0.04, hub: 0.07, square: true },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.38, 0.29, 0.2],
        band: [0.32, 0.24, 0.165],
        lining: [0.55, 0.47, 0.37],
        seat: [0.42, 0.32, 0.23],
        bright: [0.22, 0.16, 0.11],
        tunnel: 0.0,
        inlays: &[
            Inlay::Vent((-0.06, 0.12), (0.12, 0.055)),
            Inlay::Vent((0.08, 0.12), (0.12, 0.055)),
            Inlay::Vent((0.62, 0.12), (0.13, 0.055)),
            Inlay::Vent((-0.62, 0.12), (0.13, 0.055)),
            Inlay::Plate((0.01, 0.19), (0.2, 0.055), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.01, 0.24), 4, 0.05),
            Inlay::Plate((0.42, 0.2), (0.36, 0.09), [0.34, 0.26, 0.18]),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // The grille: a bright frame and a cross, higher than the lamps.
        plate(FrontBumper, Front, &[(-0.5, 0.76), (0.5, 0.76), (0.47, 1.2), (-0.47, 1.2)], 0.02, Chrome),
        plate(FrontBumper, Front, &[(-0.44, 0.82), (0.44, 0.82), (0.41, 1.15), (-0.41, 1.15)], 0.035, Black),
        block(FrontBumper, [0.0, 0.985, -0.01], [0.88, 0.06, 0.09], 0.0, Chrome),
        block(FrontBumper, [0.0, 0.985, -0.01], [0.07, 0.35, 0.09], 0.0, Chrome),
        row!(2, [0.0, 0.16, 0.0], block(FrontBumper, [0.0, 0.905, 0.0], [0.84, 0.012, 0.09], 0.0, STEEL)),
        plate(FrontBumper, Front, rect!(0.54, 0.78, 0.92, 1.0), 0.014, Chrome),
        plate(FrontBumper, Front, rect!(0.56, 0.84, 0.82, 0.985), 0.026, HeadLamp),
        plate(FrontBumper, Front, rect!(0.83, 0.8, 0.91, 0.985), 0.026, AMBER),
        plate(FrontBumper, Front, rect!(0.56, 0.795, 0.82, 0.83), 0.026, AMBER),
        plate(FrontBumper, Side, rect!(0.18, 0.82, 0.34, 0.97), 0.008, AMBER),
        band(FrontBumper, Front, &[(0.48, 0.04), (0.5, 0.13), (0.68, 0.14), (0.72, 0.05)], 0.26, Chrome),
        plate(FrontBumper, Front, rect!(-0.36, 0.53, 0.36, 0.63), 0.15, Black),
        plate(FrontBumper, Front, rect!(0.5, 0.54, 0.7, 0.62), 0.15, HeadLamp),
        slab(FrontBumper, &[(0.02, 0.5), (0.3, 0.42), (0.3, 0.45), (0.02, 0.53)], (-0.6, 0.6), Black),
        plate(Shell, Top, rect!(-0.76, 1.48, 0.76, 1.56), 0.006, Black),
        slab(Shell, rect!(2.98, 0.6, 3.05, 1.295), (-0.9, 0.9), Paint),
        // Small lamps on the roof, and bright steps.
        row!(5, [0.26, 0.0, 0.0], block(LampPod, [-0.52, 1.925, 2.24], [0.12, 0.03, 0.08], 0.0, AMBER)),
        slab(Shell, rect!(1.5, 0.44, 3.0, 0.5), (0.84, 1.02), Chrome),
        // The tail.
        plate(Shell, Rear, rect!(-0.76, 0.66, 0.76, 0.675), 0.006, Black),
        plate(Shell, Rear, rect!(0.765, 0.66, 0.78, 1.22), 0.004, Black),
        plate(Shell, Rear, rect!(0.8, 0.74, 0.94, 1.2), 0.01, Black),
        plate(Shell, Rear, rect!(0.81, 0.98, 0.93, 1.19), 0.022, TailLamp),
        plate(Shell, Rear, rect!(0.81, 0.86, 0.93, 0.97), 0.022, PLATE),
        plate(Shell, Rear, rect!(0.81, 0.75, 0.93, 0.85), 0.022, TailLamp),
        block(Shell, [0.0, 1.1, 5.66], [0.24, 0.07, 0.03], 0.0, Black),
        band(RearBumper, Rear, &[(0.48, 0.03), (0.5, 0.14), (0.62, 0.14), (0.65, 0.03)], 0.16, Chrome),
        plate(RearBumper, Rear, rect!(-0.17, 0.51, 0.17, 0.61), 0.15, PLATE),
        block(Shell, [0.86, 0.42, 4.86], [0.28, 0.36, 0.015], 0.1, Black),
        drum(Shell, [0.62, 0.46, 4.8], [0.62, 0.46, 5.8], 0.045, Chrome),
        axle(0.92, 0.4, 0.8),
        axle(4.34, 0.4, 0.8),
        drum(Shell, [0.14, 0.4, 0.75], [0.14, 0.4, 1.1], 0.14, Black),
        drum(Shell, [-0.09, 0.4, 4.14], [-0.09, 0.4, 4.56], 0.16, Black),
    ],
    decals: &[
        painted(Side, rect!(0.0, 0.4, 5.7, 0.78), SILVER),
        painted(Side, rect!(0.0, 0.78, 5.7, 0.8), BLACK),
        painted(Side, rect!(3.045, 0.55, 3.065, 1.25), BLACK),
    ],
    ..Blueprint::PLAIN
};

/// Jeep Gladiator of 2020: seven slots between round lamps, and flat wings
/// that stand free of a narrow body.
#[rustfmt::skip]
const OUTRIGGER: Blueprint = Blueprint {
    long: 5.4,
    wide: 1.88,
    high: 1.88,
    axles: [0.78, 4.27],
    wheel: [0.415, 0.28],
    tuck: 0.0,
    ride: 0.56,
    deck: &[(0.0, 1.15), (0.06, 1.19), (1.5, 1.28), (3.62, 1.28), (3.64, 1.24), (5.4, 1.24)],
    haunch: &[(0.0, -0.03), (1.3, -0.03), (1.5, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.62), (1.2, 0.68), (1.42, 0.77), (1.6, 0.78), (5.4, 0.78)],
    section: &[(0.0, 0.02), (0.1, 0.0), (0.9, 0.0), (1.0, 0.015)],
    nose: &[(0.56, 0.05), (0.8, 0.0), (1.2, 0.05)],
    corners: [0.05, 0.02],
    arch: 0.48,
    flare: [0.0, 0.0],
    square: true,
    screens: [1.56, 3.6],
    roof: &[(1.86, 1.83), (2.0, 1.87), (2.6, 1.88), (3.54, 1.86)],
    roof_plan: &[(1.8, 0.64), (3.5, 0.64)],
    panes: &[
        [(1.76, 1.34), (2.5, 1.34), (2.5, 1.77), (1.96, 1.77)],
        [(2.62, 1.34), (3.24, 1.34), (3.24, 1.77), (2.62, 1.77)],
        [(3.32, 1.34), (3.5, 1.34), (3.46, 1.77), (3.32, 1.77)],
    ],
    frames: [0.055, 0.09],
    doors: &[1.68, 2.56, 3.34],
    cabin: Cabin::Pickup,
    rims: Rims::Spokes(5),
    paint: [0.62, 0.45, 0.22],
    accent: BLACK,
    lamps: (0.49, 1.0),
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.055, 0.15),
        helm: Helm { radius: 0.185, thick: 0.018, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 90.0, -90.0], spoke: 0.05, hub: 0.06, square: false },
        lever: Lever::Automatic,
        dash: [0.09, 0.09, 0.1],
        // A band in the car's own colour.
        band: [0.55, 0.4, 0.2],
        lining: [0.13, 0.13, 0.14],
        seat: [0.12, 0.12, 0.13],
        bright: [0.6, 0.45, 0.24],
        tunnel: 0.3,
        inlays: &[
            Inlay::RoundVent((-0.11, 0.13), 0.042),
            Inlay::RoundVent((0.19, 0.13), 0.042),
            Inlay::RoundVent((0.6, 0.13), 0.042),
            Inlay::RoundVent((-0.6, 0.13), 0.042),
            Inlay::Screen((0.04, 0.135), (0.18, 0.1), [0.06, 0.12, 0.22]),
            Inlay::Knobs((0.04, 0.215), 3, 0.075),
            Inlay::Grip((0.41, 0.13), 0.24),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // The seven slots and the lamps.
        row!(7, [0.098, 0.0, 0.0], plate(Shell, Front, rect!(-0.322, 0.8, -0.266, 1.1), 0.006, Black)),
        round(Shell, Front, (0.49, 0.99), 0.095, 0.035, HeadLamp, Black),
        // A bumper that stands well ahead, with hooks and fog lamps.
        slab(FrontBumper, &[(-0.18, 0.56), (0.05, 0.54), (0.05, 0.72), (-0.16, 0.74)], (-0.62, 0.62), Black),
        slab(FrontBumper, &[(-0.13, 0.62), (0.08, 0.6), (0.08, 0.72), (-0.1, 0.73)], (0.62, 0.86), Black),
        block(FrontBumper, [0.33, 0.77, -0.12], [0.05, 0.09, 0.12], 0.0, Plain([0.7, 0.05, 0.03])),
        drum(FrontBumper, [0.52, 0.645, -0.16], [0.52, 0.645, -0.18], 0.05, HeadLamp),
        block(FrontBumper, [0.0, 0.645, -0.17], [0.5, 0.1, 0.03], 0.0, STEEL),
        // Flat wings over the wheels.
        slab(Shell, &[(0.06, 0.86), (0.2, 1.02), (1.12, 1.04), (1.42, 0.72), (1.42, 0.6), (1.35, 0.6), (1.32, 0.7), (1.08, 0.95), (0.26, 0.94), (0.14, 0.82)], (0.55, 0.94), Black),
        block(Shell, [0.8, 0.94, 0.12], [0.18, 0.05, 0.03], 0.0, AMBER),
        slab(Shell, &[(3.6, 0.6), (3.62, 0.74), (3.9, 1.04), (4.66, 1.04), (4.92, 0.76), (4.94, 0.66), (4.87, 0.64), (4.84, 0.72), (4.62, 0.95), (3.94, 0.95), (3.7, 0.7), (3.67, 0.6)], (0.76, 0.94), Black),
        // Bonnet: latches, a raised middle and a vent.
        plate(Bonnet, Top, &[(-0.3, 0.2), (0.3, 0.2), (0.42, 1.4), (-0.42, 1.4)], 0.02, Paint),
        plate(Bonnet, Top, rect!(0.1, 0.8, 0.3, 0.95), 0.028, Black),
        block(Bonnet, [0.655, 1.13, 0.5], [0.03, 0.12, 0.05], 0.0, Black),
        plate(Shell, Side, &[(1.44, 0.96), (1.6, 0.96), (1.6, 1.14), (1.44, 1.14)], 0.008, Black),
        plate(Shell, Top, rect!(-0.6, 1.44, 0.6, 1.52), 0.006, Black),
        // Hinges and handles.
        row!(2, [0.0, 0.36, 0.0], block(Shell, [0.79, 0.8, 1.68], [0.03, 0.05, 0.12], 0.0, Paint)),
        row!(2, [0.0, 0.36, 0.0], block(Shell, [0.79, 0.8, 2.58], [0.03, 0.05, 0.12], 0.0, Paint)),
        block(Shell, [0.79, 1.17, 2.44], [0.03, 0.035, 0.14], 0.0, Black),
        block(Shell, [0.79, 1.17, 3.22], [0.03, 0.035, 0.14], 0.0, Black),
        drum(Shell, [0.82, 0.52, 1.5], [0.82, 0.52, 3.56], 0.045, Black),
        slab(Shell, rect!(3.56, 0.6, 3.62, 1.285), (-0.75, 0.75), Paint),
        // A bar of lamps over the screen.
        block(LampPod, [0.0, 1.9, 1.95], [1.1, 0.08, 0.07], 0.0, Black),
        block(LampPod, [0.0, 1.915, 1.91], [1.04, 0.045, 0.02], 0.0, HeadLamp),
        // The tail: square lamps in black frames.
        plate(Shell, Rear, rect!(-0.55, 0.76, 0.55, 0.775), 0.006, Black),
        plate(Shell, Rear, rect!(0.555, 0.76, 0.57, 1.22), 0.004, Black),
        block(Shell, [0.67, 1.0, 5.41], [0.17, 0.3, 0.05], 0.0, Black),
        block(Shell, [0.67, 1.0, 5.43], [0.14, 0.27, 0.03], 0.0, TailLamp),
        block(Shell, [0.67, 1.0, 5.44], [0.07, 0.12, 0.03], 0.0, PLATE),
        block(Shell, [0.0, 1.14, 5.41], [0.2, 0.05, 0.03], 0.0, Black),
        slab(RearBumper, &[(5.36, 0.56), (5.54, 0.58), (5.54, 0.72), (5.36, 0.72)], (-0.88, 0.88), Black),
        block(RearBumper, [0.0, 0.65, 5.545], [0.34, 0.1, 0.015], 0.0, PLATE),
        drum(Shell, [0.45, 0.5, 5.0], [0.45, 0.5, 5.5], 0.04, STEEL),
        axle(0.78, 0.415, 0.75),
        axle(4.27, 0.415, 0.75),
        drum(Shell, [0.18, 0.41, 0.6], [0.18, 0.41, 0.95], 0.13, Black),
        drum(Shell, [-0.09, 0.41, 4.08], [-0.09, 0.41, 4.48], 0.15, Black),
    ],
    decals: &[
        painted(Side, rect!(3.625, 0.6, 3.645, 1.25), BLACK),
        painted(Side, rect!(0.0, 0.3, 5.4, 0.62), BLACK),
        // The top is black.
        painted(Top, rect!(-0.9, 1.8, 0.9, 3.6), BLACK),
    ],
    ..Blueprint::PLAIN
};

/// Mercedes G-Class 4x4 squared, as the pickup that the six-wheeler is, but on
/// two axles: a flat-faced box high over huge wheels.
#[rustfmt::skip]
const STEPPE: Blueprint = Blueprint {
    long: 5.3,
    wide: 2.1,
    high: 2.2,
    axles: [0.8, 4.22],
    wheel: [0.475, 0.32],
    tuck: 0.02,
    ride: 0.72,
    deck: &[(0.0, 1.42), (0.08, 1.44), (1.38, 1.47), (3.36, 1.47), (3.38, 1.44), (5.3, 1.44)],
    crown: 0.0,
    plan: &[(0.0, 0.84), (0.2, 0.86), (5.3, 0.86)],
    section: &[(0.0, 0.01), (0.1, 0.0), (0.88, 0.0), (0.92, 0.015), (1.0, 0.03)],
    nose: &[(0.72, 0.04), (0.9, 0.0), (1.44, 0.02)],
    corners: [0.03, 0.01],
    arch: 0.54,
    flare: [0.0, 0.0],
    screens: [1.42, 3.34],
    roof: &[(1.7, 2.14), (1.8, 2.18), (2.4, 2.2), (3.24, 2.17)],
    roof_plan: &[(1.7, 0.7), (3.3, 0.7)],
    panes: &[
        [(1.6, 1.54), (2.28, 1.54), (2.28, 2.05), (1.79, 2.05)],
        [(2.38, 1.54), (2.98, 1.54), (2.98, 2.05), (2.38, 2.05)],
        [(3.04, 1.54), (3.2, 1.54), (3.16, 2.05), (3.04, 2.05)],
    ],
    frames: [0.05, 0.12],
    doors: &[1.5, 2.33, 3.1],
    cabin: Cabin::Pickup,
    rims: Rims::Spokes(10),
    paint: [0.17, 0.2, 0.1],
    accent: BLACK,
    lamps: (0.66, 1.17),
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.055, 0.16),
        helm: Helm { radius: 0.18, thick: 0.02, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 86.0, -86.0], spoke: 0.055, hub: 0.058, square: false },
        lever: Lever::Automatic,
        dash: [0.07, 0.07, 0.08],
        // Carbon fibre, and red leather.
        band: [0.11, 0.11, 0.125],
        lining: [0.1, 0.1, 0.11],
        seat: [0.42, 0.035, 0.03],
        leather: true,
        bright: [0.7, 0.7, 0.72],
        tunnel: 0.34,
        inlays: &[
            Inlay::Screen((0.03, 0.115), (0.2, 0.08), [0.05, 0.1, 0.24]),
            Inlay::Vent((-0.04, 0.185), (0.11, 0.045)),
            Inlay::Vent((0.1, 0.185), (0.11, 0.045)),
            Inlay::Vent((0.6, 0.12), (0.12, 0.05)),
            Inlay::Vent((-0.6, 0.12), (0.12, 0.05)),
            Inlay::Knobs((0.03, 0.235), 5, 0.045),
            Inlay::Grip((0.38, 0.13), 0.28),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // Round lamps beside a black grille with three bars and a ring.
        plate(FrontBumper, Front, rect!(-0.46, 1.03, 0.46, 1.31), 0.012, Black),
        row!(3, [0.0, 0.08, 0.0], block(FrontBumper, [0.0, 1.09, -0.01], [0.88, 0.028, 0.05], 0.0, Chrome)),
        drum(FrontBumper, [0.0, 1.17, 0.0], [0.0, 1.17, -0.05], 0.105, Chrome),
        drum(FrontBumper, [0.0, 1.17, -0.05], [0.0, 1.17, -0.056], 0.085, Black),
        round(FrontBumper, Front, (0.655, 1.17), 0.112, 0.025, HeadLamp, Black),
        plate(FrontBumper, Front, rect!(0.52, 0.99, 0.79, 1.015), 0.016, HeadLamp),
        // The bumper with its wide mouth, and a plate below.
        slab(FrontBumper, &[(-0.16, 0.76), (0.12, 0.72), (0.12, 0.97), (-0.12, 0.97)], (-0.9, 0.9), Paint),
        block(FrontBumper, [0.0, 0.86, -0.145], [0.8, 0.13, 0.03], 0.0, Black),
        block(FrontBumper, [0.66, 0.86, -0.145], [0.3, 0.13, 0.03], 0.0, Black),
        slab(FrontBumper, &[(-0.12, 0.74), (0.3, 0.54), (0.34, 0.57), (-0.08, 0.77)], (-0.42, 0.42), Chrome),
        // The lamps that stand on the wings, and the flat bonnet between them.
        block(Shell, [0.72, 1.475, 0.3], [0.13, 0.06, 0.2], 0.0, AMBER),
        plate(Bonnet, Top, rect!(-0.5, 0.12, 0.5, 1.3), 0.03, Paint),
        plate(Shell, Top, rect!(-0.62, 1.33, 0.62, 1.39), 0.006, Black),
        // Wide black arches.
        slab(Shell, &[(0.16, 0.74), (0.2, 0.98), (0.36, 1.13), (1.22, 1.13), (1.42, 0.92), (1.46, 0.72),
            (1.38, 0.7), (1.3, 0.86), (1.14, 1.04), (0.46, 1.04), (0.3, 0.88), (0.24, 0.72)], (0.84, 1.05), Black),
        slab(Shell, &[(3.56, 0.72), (3.62, 0.94), (3.8, 1.13), (4.64, 1.13), (4.84, 0.94), (4.88, 0.74),
            (4.8, 0.72), (4.72, 0.88), (4.56, 1.04), (3.88, 1.04), (3.72, 0.88), (3.64, 0.72)], (0.84, 1.05), Black),
        // The rubbing strip, hinges and handles.
        slab(Shell, rect!(1.46, 1.12, 3.6, 1.18), (0.85, 0.885), Black),
        slab(Shell, rect!(4.8, 1.12, 5.28, 1.18), (0.85, 0.885), Black),
        row!(2, [0.0, 0.3, 0.0], block(Shell, [0.865, 0.98, 1.5], [0.03, 0.07, 0.05], 0.0, Black)),
        row!(2, [0.0, 0.3, 0.0], block(Shell, [0.865, 0.98, 2.34], [0.03, 0.07, 0.05], 0.0, Black)),
        block(Shell, [0.87, 1.33, 2.2], [0.03, 0.04, 0.16], 0.0, Black),
        block(Shell, [0.87, 1.33, 2.97], [0.03, 0.04, 0.16], 0.0, Black),
        // Steps with the exhausts under them.
        slab(Shell, rect!(1.5, 0.62, 3.52, 0.68), (0.8, 1.02), Black),
        drum(Shell, [0.8, 0.57, 2.9], [0.98, 0.57, 3.4], 0.05, Chrome),
        slab(Shell, rect!(3.29, 0.8, 3.355, 1.475), (-0.83, 0.83), Paint),
        // A row of lamps along the roof's front edge.
        block(LampPod, [0.0, 2.21, 1.8], [1.36, 0.08, 0.16], 0.0, Black),
        row!(5, [0.26, 0.0, 0.0], block(LampPod, [-0.52, 2.21, 1.715], [0.2, 0.045, 0.02], 0.0, HeadLamp)),
        // Bright hoops in the bed.
        tube(Shell, &[[-0.7, 1.3, 3.5], [-0.68, 2.02, 3.5], [-0.6, 2.1, 3.5], [0.6, 2.1, 3.5], [0.68, 2.02, 3.5], [0.7, 1.3, 3.5]], 0.034, Chrome),
        tube(Shell, &[[0.68, 2.0, 3.5], [0.72, 1.64, 4.1], [0.74, 1.62, 5.0], [0.74, 1.42, 5.14]], 0.03, Chrome),
        // The tail.
        plate(Shell, Rear, rect!(-0.66, 0.98, 0.66, 0.995), 0.006, Black),
        plate(Shell, Rear, rect!(0.67, 0.98, 0.685, 1.43), 0.004, Black),
        block(RearBumper, [0.74, 0.88, 5.35], [0.24, 0.12, 0.06], 0.0, Black),
        block(RearBumper, [0.79, 0.88, 5.37], [0.12, 0.09, 0.05], 0.0, TailLamp),
        block(RearBumper, [0.67, 0.88, 5.37], [0.09, 0.09, 0.05], 0.0, AMBER),
        slab(RearBumper, &[(5.26, 0.74), (5.38, 0.76), (5.38, 0.96), (5.26, 0.96)], (-0.9, 0.9), Paint),
        block(RearBumper, [0.0, 0.87, 5.385], [0.4, 0.11, 0.02], 0.0, PLATE),
        // Axles that hang low, with their springs.
        axle(0.8, 0.55, 0.8),
        axle(4.22, 0.55, 0.8),
        drum(Shell, [-0.1, 0.55, 0.6], [-0.1, 0.55, 1.0], 0.15, Black),
        drum(Shell, [-0.1, 0.55, 4.02], [-0.1, 0.55, 4.44], 0.15, Black),
        drum(Shell, [0.6, 0.55, 0.96], [0.6, 0.95, 0.96], 0.05, Plain([0.75, 0.55, 0.05])),
        drum(Shell, [0.6, 0.55, 4.4], [0.6, 0.95, 4.4], 0.05, Plain([0.75, 0.55, 0.05])),
    ],
    decals: &[
        painted(Side, rect!(3.36, 0.74, 3.38, 1.45), BLACK),
        painted(Side, rect!(0.0, 0.3, 5.3, 0.74), BLACK),
    ],
    ..Blueprint::PLAIN
};

/// Meyers Manx: a beach buggy of one moulded tub, low at the sides and high
/// over its wheels, with lamps on stalks and the engine in the open.
#[rustfmt::skip]
const DUNEHOPPER: Blueprint = Blueprint {
    long: 3.25,
    wide: 1.68,
    high: 1.38,
    axles: [0.6, 2.63],
    wheel: [0.345, 0.27],
    tuck: 0.0,
    ride: 0.36,
    deck: &[(0.0, 0.76), (0.1, 0.84), (0.4, 0.92), (0.7, 0.95), (1.0, 0.96), (1.17, 0.7), (1.3, 0.62), (1.85, 0.62), (2.02, 0.7), (2.25, 0.88), (2.55, 0.95), (2.9, 0.93), (3.25, 0.82)],
    haunch: &[(0.0, -0.08), (0.6, -0.08), (1.0, -0.03), (1.2, 0.0), (2.0, 0.0), (2.4, -0.03)],
    crown: 0.04,
    plan: &[(0.0, 0.6), (0.3, 0.77), (0.65, 0.81), (1.1, 0.74), (1.9, 0.74), (2.3, 0.81), (2.7, 0.82), (3.25, 0.72)],
    section: &[(0.0, 0.05), (0.35, 0.0), (0.72, 0.01), (0.9, 0.06), (1.0, 0.13)],
    nose: &[(0.5, 0.1), (0.65, 0.0), (0.8, 0.06)],
    tail: &[(0.6, 0.0), (0.76, 0.05)],
    corners: [0.16, 0.14],
    under: &[(0.0, 0.58), (0.3, 0.5), (1.0, 0.36), (2.1, 0.36), (2.6, 0.5), (3.25, 0.62)],
    arch: 0.41,
    flare: [0.03, 0.03],
    screens: [1.0, 2.1],
    roof: &[(1.26, 1.36)],
    roof_plan: &[(0.0, 0.58)],
    doors: &[1.2, 1.66],
    cabin: Cabin::Open,
    mirrors: false,
    rims: Rims::Spokes(5),
    paint: [0.4, 0.62, 0.07],
    accent: BLACK,
    lamps: (0.4, 0.98),
    inside: Inside {
        // Bare plastic with two dials in it, white seats and a small wheel.
        cowl: Cowl::Flush,
        dials: (0.05, 0.13),
        helm: Helm { radius: 0.165, thick: 0.015, rim: [0.05, 0.05, 0.05], spokes: &[180.0, 65.0, -65.0], spoke: 0.026, hub: 0.036, square: false },
        seats: Seats::Low,
        lever: Lever::Long,
        dash: [0.34, 0.53, 0.06],
        band: [0.06, 0.06, 0.065],
        seat: [0.78, 0.75, 0.66],
        leather: true,
        bright: [0.85, 0.84, 0.8],
        thin: true,
        tunnel: 0.12,
        inlays: &[
            Inlay::Dial((-0.08, 0.13), 0.028),
            Inlay::Dial((0.0, 0.13), 0.028),
            Inlay::Knobs((0.13, 0.13), 3, 0.045),
            Inlay::Grip((0.38, 0.12), 0.26),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // Lamps that stand up from the wings.
        drum(FrontBumper, [0.42, 0.82, 0.36], [0.42, 0.96, 0.36], 0.025, Black),
        drum(FrontBumper, [0.42, 0.985, 0.46], [0.42, 0.985, 0.29], 0.098, Chrome),
        drum(FrontBumper, [0.42, 0.985, 0.292], [0.42, 0.985, 0.275], 0.084, HeadLamp),
        round(FrontBumper, Front, (0.44, 0.71), 0.036, 0.02, AMBER, Chrome),
        // The bent tube in front, and the beam that carries the wheels.
        tube(FrontBumper, &[[-0.5, 0.42, 0.24], [-0.46, 0.5, -0.06], [-0.3, 0.62, -0.1], [0.3, 0.62, -0.1], [0.46, 0.5, -0.06], [0.5, 0.42, 0.24]], 0.024, Chrome),
        tube(FrontBumper, &[[-0.46, 0.45, -0.05], [0.46, 0.45, -0.05]], 0.02, Chrome),
        drum(Shell, [-0.6, 0.31, 0.6], [0.6, 0.31, 0.6], 0.045, Black),
        drum(Shell, [-0.6, 0.42, 0.6], [0.6, 0.42, 0.6], 0.045, Black),
        // The lid of the boot, and the frame of the screen.
        plate(Bonnet, Top, &[(-0.24, 0.3), (0.24, 0.3), (0.36, 0.86), (-0.36, 0.86)], 0.014, Paint),
        plate(Bonnet, Top, rect!(-0.03, 0.34, 0.03, 0.4), 0.03, Chrome),
        tube(Shell, &[[-0.72, 0.92, 1.0], [-0.585, 1.375, 1.26], [0.585, 1.375, 1.26], [0.72, 0.92, 1.0]], 0.02, Chrome),
        // No doors: the sides are smooth.
        plate(Shell, Side, rect!(1.1, 0.38, 2.06, 0.6), 0.024, Paint),
        drum(Shell, [0.74, 0.35, 1.08], [0.74, 0.35, 2.14], 0.035, Chrome),
        // The hoop behind the seats.
        tube(Shell, &[[-0.6, 0.6, 2.08], [-0.57, 1.26, 2.1], [-0.46, 1.4, 2.1], [0.46, 1.4, 2.1], [0.57, 1.26, 2.1], [0.6, 0.6, 2.08]], 0.027, Chrome),
        tube(Shell, &[[0.5, 1.34, 2.1], [0.5, 0.92, 2.72]], 0.023, Chrome),
        // The engine behind, with its fan, cans and pipes.
        block(Shell, [0.0, 0.5, 3.12], [0.62, 0.26, 0.36], 0.0, STEEL),
        block(Shell, [0.0, 0.74, 3.27], [0.62, 0.2, 0.05], 0.0, Black),
        drum(Shell, [0.0, 0.76, 3.28], [0.0, 0.76, 3.42], 0.14, Chrome),
        drum(Shell, [0.0, 0.52, 3.3], [0.0, 0.52, 3.4], 0.085, Black),
        block(Shell, [0.38, 0.5, 3.12], [0.2, 0.11, 0.3], 0.0, Black),
        tube(Shell, &[[0.42, 0.46, 3.05], [0.4, 0.38, 3.36], [0.1, 0.4, 3.46]], 0.026, Chrome),
        drum(Shell, [0.0, 0.4, 3.44], [0.0, 0.62, 3.66], 0.045, Chrome),
        tube(RearBumper, &[[0.3, 0.42, 3.0], [0.34, 0.4, 3.5], [0.34, 0.68, 3.54], [0.3, 0.8, 3.3]], 0.02, Chrome),
        // Lamps and plate.
        round(Shell, Rear, (0.55, 0.7), 0.05, 0.03, TailLamp, Chrome),
        block(Shell, [-0.5, 0.86, 3.2], [0.32, 0.12, 0.015], 0.0, PLATE),
        axle(2.63, 0.345, 0.66),
        drum(Shell, [0.0, 0.36, 2.4], [0.0, 0.36, 2.95], 0.15, Black),
    ],
    ..Blueprint::PLAIN
};

/// Ariel Nomad: a cage of tubes with a small body inside, and wheels on long
/// arms in the open.
#[rustfmt::skip]
const TUMBLEWEED: Blueprint = Blueprint {
    long: 3.2,
    wide: 1.85,
    high: 1.46,
    axles: [0.47, 2.82],
    wheel: [0.37, 0.24],
    tuck: 0.0,
    ride: 0.3,
    arch: 0.42,
    // The view over the bonnet starts here, ahead of the cage.
    roof: &[(1.2, 1.44), (2.1, 1.44)],
    cabin: Cabin::Single,
    tub: &[
        (0.02, 0.2, 0.46, 0.6),
        (0.2, 0.27, 0.4, 0.68),
        (0.7, 0.34, 0.33, 0.72),
        (1.3, 0.46, 0.3, 0.67),
        (2.1, 0.46, 0.3, 0.67),
        (2.16, 0.42, 0.32, 0.95),
        (2.4, 0.4, 0.34, 0.92),
        (2.9, 0.34, 0.4, 0.78),
        (3.1, 0.28, 0.46, 0.7),
    ],
    mirrors: false,
    rims: Rims::Spokes(6),
    paint: [0.9, 0.6, 0.04],
    accent: BLACK,
    lamps: (0.34, 0.74),
    inside: Inside {
        dash: [0.07, 0.07, 0.08],
        band: [0.7, 0.47, 0.03],
        seat: [0.1, 0.1, 0.11],
        bright: [0.9, 0.6, 0.04],
        ..Inside::PLAIN
    },
    details: &[
        // The cage: from the nose up the screen, over the roof and down behind.
        tube(Shell, &[[0.27, 0.66, 0.1], [0.5, 0.86, 0.95], [0.54, 1.38, 1.5], [0.53, 1.43, 2.06], [0.44, 0.94, 2.95], [0.36, 0.6, 3.12]], 0.03, Black),
        tube(Shell, &[[0.26, 0.42, 0.12], [0.6, 0.36, 0.98], [0.62, 0.34, 2.1], [0.4, 0.44, 2.95], [0.36, 0.6, 3.12]], 0.03, Black),
        tube(Shell, &[[0.5, 0.86, 0.95], [0.61, 0.8, 1.5], [0.61, 0.82, 2.08], [0.44, 0.94, 2.95]], 0.026, Black),
        tube(Shell, &[[0.5, 0.86, 0.95], [0.6, 0.36, 0.98]], 0.024, Black),
        tube(Shell, &[[0.6, 0.36, 0.98], [0.61, 0.8, 1.5], [0.62, 0.34, 2.1]], 0.02, Black),
        tube(Shell, &[[0.61, 0.82, 2.08], [0.4, 0.44, 2.95]], 0.02, Black),
        tube(Shell, &[[-0.62, 0.34, 2.1], [-0.61, 0.82, 2.08], [-0.53, 1.43, 2.06], [0.53, 1.43, 2.06], [0.61, 0.82, 2.08], [0.62, 0.34, 2.1]], 0.03, Black),
        tube(Shell, &[[-0.54, 1.38, 1.5], [0.54, 1.38, 1.5]], 0.026, Black),
        tube(Shell, &[[-0.53, 1.41, 2.06], [0.44, 0.94, 2.95]], 0.02, Black),
        tube(Shell, &[[0.53, 1.41, 2.06], [-0.44, 0.94, 2.95]], 0.02, Black),
        tube(Shell, &[[-0.36, 0.6, 3.12], [0.36, 0.6, 3.12]], 0.026, Black),
        // Panels: the roof with its scoop, and low sides.
        slab(Shell, &[(1.52, 1.395), (2.04, 1.445), (2.04, 1.46), (1.52, 1.41)], (-0.5, 0.5), Paint),
        slab(Shell, &[(1.84, 1.44), (1.9, 1.56), (2.2, 1.55), (2.5, 1.3), (2.5, 1.2), (2.1, 1.42)], (-0.16, 0.16), Paint),
        block(Shell, [0.0, 1.5, 1.87], [0.28, 0.08, 0.06], 0.0, Black),
        slab(Shell, &[(1.02, 0.38), (2.04, 0.37), (1.98, 0.6), (1.5, 0.72), (1.1, 0.62)], (0.575, 0.595), Paint),
        // Two seats' backs on each side of the engine's intake.
        slab(Shell, &[(1.96, 0.6), (2.06, 0.6), (2.12, 1.1), (2.05, 1.12)], (0.16, 0.44), Accent),
        // Lamps: two pairs at the nose and four on the roof.
        drum(FrontBumper, [0.34, 0.76, 0.2], [0.34, 0.76, 0.03], 0.098, Black),
        drum(FrontBumper, [0.34, 0.76, 0.032], [0.34, 0.76, 0.018], 0.084, HeadLamp),
        drum(FrontBumper, [0.14, 0.76, 0.2], [0.14, 0.76, 0.05], 0.078, Black),
        drum(FrontBumper, [0.14, 0.76, 0.052], [0.14, 0.76, 0.038], 0.066, HeadLamp),
        block(LampPod, [0.0, 1.41, 1.5], [0.96, 0.04, 0.05], 0.0, Black),
        row!(4, [0.24, 0.0, 0.0], drum(LampPod, [-0.36, 1.48, 1.52], [-0.36, 1.48, 1.43], 0.085, Black)),
        row!(4, [0.24, 0.0, 0.0], drum(LampPod, [-0.36, 1.48, 1.432], [-0.36, 1.48, 1.42], 0.072, HeadLamp)),
        block(FrontBumper, [0.46, 0.76, 0.14], [0.07, 0.05, 0.04], 0.0, AMBER),
        // A bar and a plate at the nose.
        tube(FrontBumper, &[[-0.3, 0.42, 0.1], [-0.36, 0.5, -0.06], [0.36, 0.5, -0.06], [0.3, 0.42, 0.1]], 0.028, Black),
        tube(FrontBumper, &[[-0.27, 0.64, 0.08], [-0.26, 0.62, -0.05], [0.26, 0.62, -0.05], [0.27, 0.64, 0.08]], 0.022, Black),
        slab(FrontBumper, &[(-0.02, 0.46), (0.5, 0.26), (0.54, 0.29), (0.02, 0.5)], (-0.26, 0.26), Chrome),
        // Guards over the wheels.
        slab(Shell, &[(0.08, 0.62), (0.22, 0.77), (0.47, 0.83), (0.74, 0.77), (0.9, 0.58), (0.92, 0.6), (0.76, 0.8), (0.47, 0.86), (0.2, 0.8), (0.06, 0.64)], (0.69, 0.925), Black),
        slab(Shell, &[(2.43, 0.62), (2.57, 0.77), (2.82, 0.83), (3.09, 0.77), (3.26, 0.58), (3.28, 0.6), (3.11, 0.8), (2.82, 0.86), (2.55, 0.8), (2.41, 0.64)], (0.69, 0.925), Black),
        // Springs in yellow round their dampers.
        drum(Shell, [0.62, 0.4, 0.47], [0.4, 0.84, 0.62], 0.05, Plain([0.75, 0.08, 0.05])),
        drum(Shell, [0.62, 0.4, 2.82], [0.46, 0.9, 2.74], 0.05, Plain([0.75, 0.08, 0.05])),
        // The engine and its exhaust.
        block(Shell, [0.0, 0.88, 2.62], [0.46, 0.2, 0.4], 0.0, STEEL),
        block(Shell, [0.0, 0.99, 2.62], [0.3, 0.05, 0.34], 0.0, Plain([0.6, 0.06, 0.04])),
        drum(Shell, [-0.26, 0.8, 3.16], [0.26, 0.8, 3.16], 0.085, Chrome),
        drum(Shell, [0.3, 0.8, 3.12], [0.3, 0.8, 3.28], 0.04, Chrome),
        drum(Shell, [0.38, 0.68, 3.1], [0.38, 0.68, 3.17], 0.05, TailLamp),
        block(Shell, [0.0, 0.6, 3.17], [0.34, 0.11, 0.015], 0.0, PLATE),
    ],
    ..Blueprint::PLAIN
};

/// A trophy truck of the Baja desert races: a light shell high over huge
/// wheels, cut away behind, with two spare wheels standing in its bed.
#[rustfmt::skip]
const TROPHY: Blueprint = Blueprint {
    long: 5.5,
    wide: 2.3,
    high: 1.98,
    axles: [0.92, 4.1],
    wheel: [0.5, 0.36],
    tuck: 0.0,
    ride: 0.66,
    deck: &[(0.0, 1.06), (0.15, 1.12), (1.0, 1.22), (1.75, 1.34), (3.06, 1.36), (4.1, 1.4), (5.5, 1.42)],
    haunch: &[(0.0, 0.0), (0.5, 0.04), (1.3, 0.04), (1.7, 0.0)],
    crown: 0.05,
    plan: &[(0.0, 0.86), (0.4, 1.04), (0.9, 1.08), (1.5, 1.04), (1.8, 0.98), (3.0, 0.98), (3.6, 1.07), (4.1, 1.09), (5.0, 1.07), (5.5, 1.0)],
    section: &[(0.0, 0.06), (0.3, 0.01), (0.7, 0.0), (1.0, 0.07)],
    nose: &[(0.7, 0.14), (0.9, 0.02), (1.0, 0.0), (1.14, 0.08)],
    tail: &[(1.0, 0.0), (1.42, 0.04)],
    corners: [0.22, 0.05],
    under: &[(0.0, 0.84), (0.3, 0.8), (1.6, 0.66), (3.4, 0.66), (4.75, 0.98), (5.5, 1.1)],
    arch: 0.61,
    flare: [0.06, 0.05],
    screens: [1.78, 3.06],
    roof: &[(2.28, 1.91), (2.5, 1.96), (2.8, 1.97), (2.98, 1.93)],
    roof_plan: &[(2.2, 0.68), (3.0, 0.66)],
    panes: &[[(2.04, 1.42), (2.88, 1.42), (2.86, 1.85), (2.36, 1.85)]],
    frames: [0.05, 0.08],
    doors: &[1.92, 2.94],
    cabin: Cabin::Pickup,
    mirrors: false,
    rims: Rims::Spokes(8),
    number: Some((99, 2.44, 1.0)),
    paint: [0.2, 0.05, 0.36],
    accent: [0.88, 0.42, 0.03],
    lamps: (0.62, 0.98),
    inside: Inside {
        // Bare metal, screens for the way and rows of switches.
        cowl: Cowl::Box,
        dials: (0.05, 0.12),
        helm: Helm { radius: 0.17, thick: 0.018, rim: [0.06, 0.06, 0.065], spokes: &[180.0, 90.0, -90.0], spoke: 0.028, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.1, 0.1, 0.11],
        band: [0.06, 0.06, 0.065],
        lining: [0.3, 0.3, 0.32],
        seat: [0.16, 0.05, 0.27],
        bright: [0.88, 0.42, 0.03],
        tunnel: 0.16,
        inlays: &[
            Inlay::Screen((-0.02, 0.13), (0.17, 0.1), [0.05, 0.22, 0.3]),
            Inlay::Screen((0.36, 0.13), (0.24, 0.12), [0.06, 0.24, 0.12]),
            Inlay::Knobs((0.0, 0.215), 5, 0.045),
            Inlay::Knobs((0.36, 0.225), 6, 0.045),
        ],
        ..Inside::PLAIN
    },
    details: &[
        // A narrow mouth, lamps drawn out to the sides, a bar of light.
        plate(FrontBumper, Front, &[(-0.42, 0.9), (0.42, 0.9), (0.5, 1.05), (-0.5, 1.05)], 0.012, Black),
        row!(2, [0.0, 0.05, 0.0], block(FrontBumper, [0.0, 0.935, 0.02], [0.8, 0.01, 0.06], 0.0, STEEL)),
        plate(FrontBumper, Front, &[(0.52, 0.92), (0.8, 0.95), (0.82, 1.04), (0.55, 1.05)], 0.012, Black),
        plate(FrontBumper, Front, &[(0.55, 0.94), (0.78, 0.965), (0.79, 1.025), (0.57, 1.03)], 0.024, HeadLamp),
        block(FrontBumper, [0.0, 0.84, -0.07], [0.96, 0.06, 0.05], 0.0, Black),
        block(FrontBumper, [0.0, 0.84, -0.1], [0.92, 0.04, 0.02], 0.0, HeadLamp),
        // The plate that takes the stones, and a tube over it.
        slab(FrontBumper, &[(-0.06, 0.8), (0.1, 0.62), (0.7, 0.42), (0.74, 0.46), (0.16, 0.68), (-0.02, 0.84)], (-0.44, 0.44), Chrome),
        tube(FrontBumper, &[[-0.46, 0.6, 0.2], [-0.5, 0.78, -0.08], [0.5, 0.78, -0.08], [0.46, 0.6, 0.2]], 0.03, Black),
        // Vents over the front wheels and in the bonnet.
        plate(Bonnet, Top, rect!(-0.28, 0.7, 0.28, 1.0), 0.012, Black),
        plate(Bonnet, Top, rect!(0.42, 1.05, 0.62, 1.4), 0.012, Black),
        plate(Shell, Top, rect!(-0.7, 1.66, 0.7, 1.73), 0.006, Black),
        slab(Shell, rect!(3.0, 0.8, 3.07, 1.365), (-0.92, 0.92), Paint),
        // Round lamps on the roof.
        block(LampPod, [0.0, 1.98, 2.44], [1.2, 0.04, 0.1], 0.0, Black),
        row!(4, [0.32, 0.0, 0.0], drum(LampPod, [-0.48, 2.06, 2.5], [-0.48, 2.06, 2.38], 0.105, Black)),
        row!(4, [0.32, 0.0, 0.0], drum(LampPod, [-0.48, 2.06, 2.382], [-0.48, 2.06, 2.37], 0.09, HeadLamp)),
        // The scoop behind them, and the cage over the bed.
        slab(Shell, &[(2.62, 1.94), (2.66, 2.06), (3.0, 2.06), (3.3, 1.86), (3.0, 1.9)], (-0.2, 0.2), Accent),
        tube(Shell, &[[-0.74, 1.2, 3.18], [-0.68, 1.86, 3.18], [0.68, 1.86, 3.18], [0.74, 1.2, 3.18]], 0.032, Accent),
        tube(Shell, &[[0.68, 1.84, 3.18], [0.72, 1.5, 4.5], [0.72, 1.3, 5.3]], 0.032, Accent),
        tube(Shell, &[[-0.68, 1.84, 3.18], [0.72, 1.5, 4.5]], 0.024, Accent),
        // Spare wheels, side by side.
        drum(Shell, [0.12, 1.42, 4.86], [0.46, 1.42, 4.86], 0.48, Black),
        drum(Shell, [0.1, 1.42, 4.86], [0.48, 1.42, 4.86], 0.3, Plain([0.7, 0.7, 0.7])),
        // The tail is open: tubes, lamps and a lit bar.
        plate(Shell, Rear, rect!(-0.86, 1.14, 0.86, 1.36), 0.012, Black),
        plate(Shell, Rear, rect!(0.62, 1.18, 0.84, 1.32), 0.024, TailLamp),
        plate(Shell, Rear, rect!(-0.17, 1.2, 0.17, 1.31), 0.024, PLATE),
        block(LampPod, [0.0, 2.0, 3.2], [0.3, 0.05, 0.04], 0.0, AMBER),
        tube(RearBumper, &[[-0.6, 1.1, 5.3], [-0.56, 0.86, 5.5], [0.56, 0.86, 5.5], [0.6, 1.1, 5.3]], 0.034, Accent),
        // Long arms, axle and dampers.
        drum(Shell, [0.62, 0.62, 2.9], [0.74, 0.5, 4.1], 0.065, Plain([0.7, 0.7, 0.7])),
        axle(4.1, 0.5, 0.86),
        drum(Shell, [0.0, 0.5, 3.86], [0.0, 0.5, 4.34], 0.2, Black),
        drum(Shell, [0.68, 0.56, 3.75], [0.62, 1.3, 3.55], 0.07, Accent),
        drum(Shell, [0.7, 0.5, 0.92], [0.34, 0.6, 1.0], 0.05, Plain([0.7, 0.7, 0.7])),
        drum(Shell, [0.7, 0.56, 1.0], [0.52, 0.98, 1.1], 0.07, Accent),
        drum(Shell, [0.4, 0.72, 4.6], [0.4, 0.8, 5.5], 0.05, Chrome),
    ],
    decals: &[
        // Bands that climb from the nose to the tail.
        painted(Side, &[(0.0, 0.9), (1.8, 0.78), (3.3, 0.9), (5.5, 1.3), (5.5, 1.5), (3.2, 1.12), (1.7, 0.94), (0.0, 1.02)], [0.88, 0.42, 0.03]),
        painted(Side, &[(0.0, 1.03), (1.7, 0.96), (3.2, 1.14), (4.9, 1.44), (4.6, 1.44), (3.1, 1.2), (1.6, 1.01), (0.0, 1.06)], [0.88, 0.88, 0.85]),
        painted(Side, rect!(0.0, 0.3, 5.5, 0.72), BLACK),
        painted(Top, &[(-0.5, 0.0), (0.5, 0.0), (0.24, 1.8), (-0.24, 1.8)], [0.88, 0.42, 0.03]),
        painted(Top, rect!(-0.9, 1.9, 0.9, 3.1), [0.88, 0.88, 0.85]),
    ],
    ..Blueprint::PLAIN
};
