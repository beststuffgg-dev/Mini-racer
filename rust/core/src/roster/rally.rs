//! Rally specials: long springs, lamps for the night, and most with four driven wheels.

use super::*;
use crate::blueprint::{Cowl, Helm, Inlay, Inside, Lever, Line, Seats};

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    built("ridgeback", "Ridgeback", Class::Rally, &RIDGEBACK,
        Drive { mass: 960.0, horsepower: 260.0, redline: 8000.0, pull: Pull::High, front: 0.0, slip: 1.9, grip: 1.47, downforce: 0.4, brakes: 14.4, top: 215.0, ..RALLY_DRIVE }),
    built("gravelhound", "Gravelhound", Class::Rally, &GRAVELHOUND,
        Drive { mass: 1230.0, horsepower: 340.0, redline: 7600.0, pull: Pull::Even, front: 0.45, grip: 1.54, downforce: 1.5, slip: 1.3, top: 235.0, ..RALLY_DRIVE }),
    built("timberline", "Timberline", Class::Rally, &TIMBERLINE,
        Drive { mass: 900.0, horsepower: 280.0, redline: 8000.0, pull: Pull::High, front: 0.0, slip: 1.9, grip: 1.47, downforce: 0.4, brakes: 14.6, top: 230.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
    built("mudlark", "Mudlark", Class::Rally, &MUDLARK,
        Drive { mass: 940.0, horsepower: 450.0, redline: 7800.0, pull: Pull::High, front: 0.34, slip: 1.4, grip: 1.53, downforce: 1.6, brakes: 15.8, top: 230.0, ..RALLY_DRIVE }),
    built("frostbite", "Frostbite", Class::Rally, &FROSTBITE,
        Drive { mass: 960.0, horsepower: 185.0, redline: 7200.0, pull: Pull::Even, front: 1.0, grip: 1.47, downforce: 0.3, brakes: 14.0, travel: 0.3, top: 195.0, ..RALLY_DRIVE }),
    built("quatrain", "Quatrain S4", Class::Rally, &QUATRAIN,
        Drive { mass: 1090.0, horsepower: 490.0, redline: 8000.0, pull: Pull::High, front: 0.5, slip: 1.5, grip: 1.56, downforce: 1.9, brakes: 16.2, top: 250.0, voice: EngineVoice::FIVE, ..RALLY_DRIVE }),
    built("sisu", "Sisu", Class::Rally, &SISU,
        Drive { mass: 1200.0, horsepower: 300.0, redline: 7200.0, front: 0.4, slip: 1.3, grip: 1.51, downforce: 0.9, brakes: 15.2, top: 230.0, ..RALLY_DRIVE }),
    built("larkspur", "Larkspur WR", Class::Rally, &LARKSPUR,
        Drive { mass: 1230.0, horsepower: 380.0, redline: 7000.0, pull: Pull::Low, front: 0.5, grip: 1.61, downforce: 2.0, brakes: 17.0, stiff: 1.15, top: 235.0, ..RALLY_DRIVE }),
    built("ternary", "Ternary Raid", Class::Rally, &TERNARY,
        Drive { mass: 1820.0, horsepower: 400.0, redline: 6800.0, pull: Pull::Low, front: 0.4, grip: 1.47, travel: 0.42, drag: 0.9, top: 215.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
    built("pikebreaker", "Pikebreaker", Class::Rally, &PIKEBREAKER,
        Drive { mass: 960.0, horsepower: 600.0, redline: 7800.0, pull: Pull::Even, front: 0.4, grip: 1.68, downforce: 3.2, brakes: 18.4, stiff: 1.35, travel: 0.22, drag: 0.84, top: 250.0, ..RALLY_DRIVE }),
];

const PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const AMBER: Finish = Finish::Plain([0.8, 0.33, 0.03]);
const STEEL: Finish = Finish::Plain([0.3, 0.3, 0.31]);

type Fit = (Part, Detail);

const fn plate(part: Part, view: View, outline: Line, raise: f32, finish: Finish) -> Fit {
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

/// A round lamp or cap that faces straight out.
const fn round(
    part: Part,
    view: View,
    at: (f32, f32),
    radius: f32,
    raise: f32,
    finish: Finish,
    rim: Finish,
) -> Fit {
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

const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> Fit {
    (
        part,
        Detail::Slab {
            outline,
            across,
            finish,
        },
    )
}

const fn bumper(part: Part, view: View, profile: Line, wrap: f32, finish: Finish) -> Fit {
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

const fn drum(part: Part, from: [f32; 3], to: [f32; 3], radius: f32, finish: Finish) -> Fit {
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

const fn row(part: Part, count: u8, step: [f32; 3], of: &'static Detail) -> Fit {
    (part, Detail::Row { count, step, of })
}

/// The housing of an extra lamp, with its glass at `at`.
const fn case(at: [f32; 3], radius: f32) -> Fit {
    let [x, y, z] = at;
    drum(
        Part::LampPod,
        [x, y, z + 0.1],
        [x, y, z + 0.008],
        radius,
        Finish::Black,
    )
}

/// The glass of that lamp.
const fn beam(at: [f32; 3], radius: f32) -> Fit {
    let [x, y, z] = at;
    drum(
        Part::LampPod,
        [x, y, z + 0.009],
        [x, y, z],
        radius * 0.88,
        Finish::HeadLamp,
    )
}

/// A flap behind a wheel.
const fn flap(across: f32, along: f32, finish: Finish) -> Fit {
    (
        Part::Shell,
        Detail::Block {
            at: [across, 0.25, along],
            size: [0.22, 0.26, 0.015],
            tip: 0.12,
            finish,
        },
    )
}

/// After the Ford Escort RS1800 (second generation) in works form.
#[rustfmt::skip]
const RIDGEBACK: Blueprint = Blueprint {
    long: 3.98,
    wide: 1.71,
    high: 1.4,
    axles: [0.74, 3.145],
    wheel: [0.3, 0.21],
    tuck: 0.0,
    ride: 0.25,
    deck: &[(0.0, 0.8), (0.05, 0.845), (0.6, 0.9), (1.2, 0.94), (3.2, 0.95), (3.9, 0.92), (3.98, 0.89)],
    crown: 0.02,
    plan: &[(0.0, 0.76), (0.4, 0.785), (3.5, 0.785), (3.98, 0.75)],
    section: &[(0.0, 0.05), (0.25, 0.01), (0.6, 0.0), (0.74, 0.0), (0.78, 0.014), (1.0, 0.05)],
    nose: &[(0.25, 0.1), (0.4, 0.05), (0.55, 0.02), (0.8, 0.0)],
    tail: &[(0.25, 0.12), (0.45, 0.02), (0.6, 0.0), (0.9, 0.05)],
    corners: [0.05, 0.04],
    arch: 0.36,
    flare: [0.07, 0.07],
    boxy: true,
    screens: [1.2, 3.22],
    roof: &[(1.68, 1.35), (1.95, 1.39), (2.5, 1.4), (2.8, 1.36)],
    roof_plan: &[(1.6, 0.56), (2.8, 0.54)],
    panes: &[
        [(1.45, 0.98), (2.28, 0.98), (2.28, 1.31), (1.76, 1.3)],
        [(2.35, 0.98), (2.84, 1.02), (2.72, 1.29), (2.35, 1.31)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.22, 2.31],
    rims: Rims::Spokes(8),
    number: Some((3, 1.78, 0.62)),
    paint: [0.78, 0.2, 0.02],
    accent: BLACK,
    lamps: (0.55, 0.69),
    details: &[
        // Round lamps in a black grille from side to side.
        plate(Part::FrontBumper, View::Front, &[(-0.7, 0.585), (0.7, 0.585), (0.69, 0.785), (-0.69, 0.785)], 0.01, Finish::Black),
        row(Part::FrontBumper, 5, [0.0, 0.033, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.42, 0.61), (0.42, 0.61), (0.42, 0.62), (-0.42, 0.62)], raise: 0.018, finish: STEEL,
        }),
        round(Part::FrontBumper, View::Front, (0.55, 0.685), 0.085, 0.03, Finish::HeadLamp, Finish::Chrome),
        // Short bumpers at the corners.
        plate(Part::FrontBumper, View::Front, &[(0.36, 0.49), (0.76, 0.49), (0.76, 0.56), (0.36, 0.56)], 0.05, Finish::Chrome),
        slab(Part::FrontBumper, &[(-0.01, 0.49), (0.32, 0.49), (0.32, 0.56), (-0.01, 0.56)], (0.72, 0.8), Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(0.56, 0.42), (0.71, 0.42), (0.71, 0.47), (0.56, 0.47)], 0.03, AMBER),
        // The deep spoiler, with its opening.
        slab(Part::FrontBumper, &[(0.0, 0.2), (0.12, 0.2), (0.2, 0.41), (0.05, 0.41)], (-0.74, 0.74), Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.42), (0.3, 0.42), (0.3, 0.5), (-0.3, 0.5)], 0.012, Finish::Black),
        slab(Part::FrontBumper, &[(0.6, 0.18), (1.2, 0.18), (1.2, 0.22), (0.6, 0.22)], (-0.4, 0.4), STEEL),
        plate(Part::Shell, View::Top, &[(-0.62, 1.13), (0.62, 1.13), (0.64, 1.19), (-0.64, 1.19)], 0.005, Finish::Black),
        // Vents in the rear pillars.
        row(Part::Shell, 3, [0.0, 0.045, 0.0], &Detail::Plate {
            view: View::Side, outline: &[(2.9, 1.04), (3.03, 1.04), (3.02, 1.06), (2.89, 1.06)], raise: 0.008, finish: Finish::Black,
        }),
        slab(Part::Shell, &[(1.14, 0.23), (2.76, 0.23), (2.76, 0.29), (1.14, 0.29)], (0.7, 0.785), Finish::Black),
        round(Part::Shell, View::Side, (3.55, 0.79), 0.045, 0.012, Finish::Black, Finish::Black),
        // The tail.
        plate(Part::Shell, View::Rear, &[(0.36, 0.61), (0.72, 0.61), (0.72, 0.78), (0.36, 0.78)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.38, 0.63), (0.58, 0.63), (0.58, 0.76), (0.38, 0.76)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.595, 0.63), (0.705, 0.63), (0.705, 0.76), (0.595, 0.76)], 0.02, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.62), (0.26, 0.62), (0.26, 0.74), (-0.26, 0.74)], 0.012, PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.46, 0.01), (0.47, 0.05), (0.545, 0.05), (0.555, 0.01)], 0.35, Finish::Chrome),
        slab(Part::Wing, &[(3.72, 0.93), (3.94, 0.9), (4.03, 0.98), (4.0, 1.0), (3.88, 0.945)], (-0.7, 0.7), Finish::Black),
        drum(Part::Shell, [0.42, 0.25, 3.6], [0.42, 0.25, 4.02], 0.045, Finish::Chrome),
        // Four big lamps on a bar.
        slab(Part::LampPod, &[(-0.02, 0.555), (0.04, 0.555), (0.04, 0.585), (-0.02, 0.585)], (-0.5, 0.5), Finish::Black),
        case([0.112, 0.65, -0.13], 0.1),
        beam([0.112, 0.65, -0.13], 0.1),
        case([0.335, 0.65, -0.13], 0.1),
        beam([0.335, 0.65, -0.13], 0.1),
        flap(0.75, 1.17, Finish::Black),
        flap(0.75, 3.57, Finish::Black),
    ],
    decals: &[
        Decal { view: View::Side, outline: &[(0.0, 0.68), (3.98, 0.68), (3.98, 0.74), (0.0, 0.74)], colour: WHITE },
        Decal { view: View::Side, outline: &[(0.0, 0.64), (3.98, 0.64), (3.98, 0.66), (0.0, 0.66)], colour: WHITE },
        Decal { view: View::Top, outline: &[(-0.45, 0.0), (0.45, 0.0), (0.5, 1.2), (-0.5, 1.2)], colour: BLACK },
    ],
    // A flat black board with six round dials, and a small deep wheel.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.053, 0.125),
        helm: Helm { radius: 0.172, thick: 0.017, rim: [0.06, 0.06, 0.065], spokes: &[180.0, 90.0, -90.0], spoke: 0.034, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.07, 0.07, 0.075],
        band: [0.11, 0.11, 0.115],
        lining: [0.6, 0.59, 0.55],
        seat: [0.09, 0.09, 0.1],
        bright: [0.7, 0.18, 0.03],
        tunnel: 0.17,
        inlays: &[
            Inlay::RoundVent((0.0, 0.112), 0.034),
            Inlay::RoundVent((0.58, 0.112), 0.034),
            Inlay::Plate((0.02, 0.19), (0.2, 0.06), [0.4, 0.4, 0.41]),
            Inlay::Knobs((0.02, 0.19), 4, 0.045),
            Inlay::Plate((0.38, 0.19), (0.32, 0.08), [0.09, 0.09, 0.095]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the two-door Subaru Impreza 22B and the world rally car of 1997.
#[rustfmt::skip]
const GRAVELHOUND: Blueprint = Blueprint {
    long: 4.365,
    wide: 1.79,
    high: 1.39,
    axles: [0.86, 3.38],
    wheel: [0.325, 0.225],
    tuck: 0.0,
    ride: 0.24,
    deck: &[(0.0, 0.7), (0.12, 0.75), (0.5, 0.82), (1.0, 0.89), (1.38, 0.94), (3.0, 0.97), (3.6, 0.98), (4.25, 0.97), (4.365, 0.93)],
    haunch: &[(0.0, 0.0), (0.5, 0.02), (0.9, 0.03), (1.4, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.72), (0.3, 0.79), (0.86, 0.83), (1.6, 0.82), (2.6, 0.82), (3.38, 0.84), (4.0, 0.8), (4.365, 0.74)],
    section: &[(0.0, 0.05), (0.22, 0.015), (0.5, 0.0), (0.72, 0.004), (0.9, 0.03), (1.0, 0.07)],
    nose: &[(0.24, 0.05), (0.32, 0.0), (0.5, 0.0), (0.72, 0.1)],
    tail: &[(0.24, 0.1), (0.42, 0.0), (0.6, 0.01), (0.94, 0.06)],
    corners: [0.17, 0.12],
    arch: 0.385,
    flare: [0.05, 0.055],
    screens: [1.36, 3.66],
    roof: &[(2.06, 1.33), (2.35, 1.38), (2.7, 1.39), (3.02, 1.34)],
    roof_plan: &[(2.0, 0.55), (3.0, 0.52)],
    waist: &[(1.3, 0.72), (2.5, 0.745), (3.7, 0.68)],
    panes: &[
        [(1.66, 0.985), (2.62, 1.0), (2.6, 1.31), (2.13, 1.28)],
        [(2.68, 1.0), (3.24, 1.03), (3.0, 1.27), (2.66, 1.31)],
    ],
    frames: [0.04, 0.055],
    doors: &[1.42, 2.66],
    rims: Rims::Spokes(6),
    number: Some((1, 2.0, 0.63)),
    paint: [0.015, 0.09, 0.42],
    accent: YELLOW,
    lamps: (0.56, 0.66),
    details: &[
        bumper(Part::FrontBumper, View::Front, &[(0.24, 0.02), (0.28, 0.045), (0.5, 0.045), (0.56, 0.005)], 0.4, Finish::Paint),
        // The slim grille, and lamps that reach round the corners.
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.6), (0.3, 0.6), (0.34, 0.7), (-0.34, 0.7)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.64), (0.3, 0.64), (0.31, 0.658), (-0.31, 0.658)], 0.024, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(0.35, 0.585), (0.74, 0.6), (0.74, 0.7), (0.39, 0.715)], 0.008, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.37, 0.6), (0.61, 0.61), (0.61, 0.7), (0.405, 0.703)], 0.018, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.625, 0.61), (0.73, 0.615), (0.73, 0.69), (0.625, 0.698)], 0.018, AMBER),
        // Huge fog lamps on both sides of the mouth.
        plate(Part::FrontBumper, View::Front, &[(-0.32, 0.29), (0.32, 0.29), (0.36, 0.47), (-0.36, 0.47)], 0.052, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.32, 0.385), (0.32, 0.385), (0.32, 0.405), (-0.32, 0.405)], 0.062, Finish::Paint),
        round(Part::FrontBumper, View::Front, (0.53, 0.395), 0.105, 0.06, Finish::HeadLamp, Finish::Black),
        slab(Part::FrontBumper, &[(-0.05, 0.215), (0.25, 0.215), (0.25, 0.245), (-0.05, 0.245)], (-0.66, 0.66), Finish::Black),
        // The scoop for the cooler, and slots beside it.
        slab(Part::Bonnet, &[(0.7, 0.87), (0.76, 1.01), (1.18, 0.995), (1.34, 0.93)], (-0.3, 0.3), Finish::Paint),
        slab(Part::Bonnet, &[(0.695, 0.89), (0.742, 0.99), (0.77, 0.99), (0.77, 0.89)], (-0.265, 0.265), Finish::Black),
        plate(Part::Bonnet, View::Top, &[(0.36, 0.62), (0.58, 0.62), (0.58, 0.76), (0.36, 0.76)], 0.01, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.64, 1.28), (0.64, 1.28), (0.67, 1.35), (-0.67, 1.35)], 0.006, Finish::Black),
        // A vent on the roof.
        slab(Part::Shell, &[(2.14, 1.33), (2.16, 1.44), (2.4, 1.4), (2.4, 1.36)], (-0.14, 0.14), Finish::Paint),
        slab(Part::Shell, &[(2.135, 1.375), (2.153, 1.428), (2.17, 1.428), (2.17, 1.375)], (-0.115, 0.115), Finish::Black),
        slab(Part::Shell, &[(1.3, 0.21), (2.94, 0.21), (2.94, 0.28), (1.3, 0.28)], (0.74, 0.835), Finish::Paint),
        // The tail.
        bumper(Part::RearBumper, View::Rear, &[(0.25, 0.01), (0.3, 0.04), (0.55, 0.05), (0.6, 0.005)], 0.4, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.5, 0.26), (0.5, 0.26), (0.46, 0.35), (-0.46, 0.35)], 0.05, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.38, 0.68), (0.75, 0.7), (0.74, 0.88), (0.4, 0.87)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.4, 0.775), (0.735, 0.785), (0.725, 0.865), (0.415, 0.855)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.395, 0.695), (0.55, 0.7), (0.55, 0.762), (0.4, 0.76)], 0.02, PLATE),
        plate(Part::Shell, View::Rear, &[(0.56, 0.705), (0.738, 0.712), (0.735, 0.77), (0.56, 0.762)], 0.02, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.68), (0.26, 0.68), (0.26, 0.8), (-0.26, 0.8)], 0.012, PLATE),
        drum(Part::Shell, [0.5, 0.26, 4.0], [0.5, 0.26, 4.42], 0.055, Finish::Chrome),
        // The wing stands on the edges of the boot lid.
        slab(Part::Wing, &[(3.98, 1.215), (4.05, 1.255), (4.4, 1.285), (4.4, 1.27), (4.06, 1.225)], (-0.66, 0.66), Finish::Paint),
        slab(Part::Wing, &[(3.92, 0.96), (4.28, 0.96), (4.42, 1.3), (3.98, 1.24)], (0.655, 0.695), Finish::Paint),
        slab(Part::Wing, &[(4.27, 0.96), (4.34, 1.0), (4.36, 0.985), (4.33, 0.95)], (-0.62, 0.62), Finish::Paint),
        // Lamps for the night.
        slab(Part::LampPod, &[(0.06, 0.73), (0.2, 0.75), (0.2, 0.78), (0.06, 0.76)], (-0.5, 0.5), Finish::Black),
        case([0.13, 0.85, 0.05], 0.095),
        beam([0.13, 0.85, 0.05], 0.095),
        case([0.37, 0.85, 0.07], 0.095),
        beam([0.37, 0.85, 0.07], 0.095),
        flap(0.79, 1.31, Finish::Accent),
        flap(0.79, 3.83, Finish::Accent),
    ],
    decals: &[
        // Three darts that rise towards the tail.
        Decal { view: View::Side, outline: &[(2.45, 0.3), (2.8, 0.3), (3.9, 1.0), (3.4, 1.0)], colour: YELLOW },
        Decal { view: View::Side, outline: &[(2.95, 0.3), (3.1, 0.3), (4.2, 1.0), (4.0, 1.0)], colour: YELLOW },
        Decal { view: View::Top, outline: &[(0.3, 0.0), (0.42, 0.0), (0.56, 1.4), (0.42, 1.4)], colour: YELLOW },
    ],
    // Soft grey-blue curves, with blue shells.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.057, 0.14),
        helm: Helm { radius: 0.176, thick: 0.019, rim: [0.06, 0.06, 0.07], spokes: &[180.0, 80.0, -80.0], spoke: 0.044, hub: 0.05, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.16, 0.17, 0.2],
        band: [0.06, 0.06, 0.07],
        lining: [0.48, 0.49, 0.52],
        seat: [0.03, 0.09, 0.38],
        bright: [0.8, 0.55, 0.05],
        tunnel: 0.18,
        inlays: &[
            Inlay::Vent((-0.05, 0.108), (0.11, 0.045)),
            Inlay::Vent((0.08, 0.108), (0.11, 0.045)),
            Inlay::Vent((0.59, 0.108), (0.1, 0.045)),
            Inlay::Dial((-0.04, 0.185), 0.03),
            Inlay::Dial((0.04, 0.185), 0.03),
            Inlay::Knobs((0.02, 0.228), 4, 0.045),
            Inlay::Screen((0.36, 0.14), (0.14, 0.045), [0.04, 0.2, 0.12]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Lancia Stratos HF with the wide arches of group 4.
#[rustfmt::skip]
const TIMBERLINE: Blueprint = Blueprint {
    long: 3.71,
    wide: 1.79,
    high: 1.14,
    axles: [0.84, 3.02],
    wheel: [0.31, 0.25],
    tuck: 0.0,
    ride: 0.2,
    deck: &[(0.0, 0.48), (0.06, 0.53), (0.5, 0.645), (0.9, 0.725), (1.15, 0.755), (1.7, 0.8), (2.4, 0.87), (3.2, 0.9), (3.55, 0.92), (3.71, 0.94)],
    haunch: &[(0.0, 0.0), (0.4, 0.02), (0.85, 0.02), (1.3, 0.0), (2.5, 0.0), (3.0, 0.02), (3.7, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.66), (0.25, 0.75), (0.84, 0.81), (1.5, 0.8), (2.3, 0.8), (3.0, 0.82), (3.71, 0.77)],
    section: &[(0.0, 0.07), (0.25, 0.02), (0.55, 0.0), (0.8, 0.015), (1.0, 0.08)],
    nose: &[(0.2, 0.14), (0.3, 0.03), (0.38, 0.0), (0.5, 0.06)],
    tail: &[(0.2, 0.25), (0.4, 0.12), (0.6, 0.06), (0.92, 0.0)],
    corners: [0.16, 0.08],
    arch: 0.36,
    flare: [0.075, 0.075],
    boxy: true,
    screens: [1.06, 3.1],
    roof: &[(1.66, 1.1), (1.9, 1.135), (2.15, 1.14), (2.35, 1.12)],
    roof_plan: &[(1.7, 0.5), (2.35, 0.5)],
    waist: &[(1.1, 0.7), (2.4, 0.7), (3.1, 0.66)],
    panes: &[[(1.26, 0.79), (2.34, 0.955), (2.18, 1.085), (1.7, 1.065)]],
    frames: [0.03, 0.05],
    doors: &[1.3, 2.3],
    rims: Rims::Spokes(5),
    number: Some((14, 1.8, 0.52)),
    paint: [0.13, 0.5, 0.07],
    accent: BLACK,
    lamps: (0.5, 0.42),
    details: &[
        // A slot across the nose, with small lamps at its ends.
        plate(Part::FrontBumper, View::Front, &[(-0.62, 0.35), (0.62, 0.35), (0.6, 0.455), (-0.6, 0.455)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.365), (0.59, 0.365), (0.58, 0.44), (0.42, 0.44)], 0.022, Finish::HeadLamp),
        row(Part::FrontBumper, 3, [0.0, 0.03, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.38, 0.37), (0.38, 0.37), (0.38, 0.378), (-0.38, 0.378)], raise: 0.02, finish: STEEL,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.285), (0.62, 0.285), (0.62, 0.33), (0.5, 0.33)], 0.02, AMBER),
        slab(Part::FrontBumper, &[(0.02, 0.17), (0.25, 0.17), (0.25, 0.2), (0.05, 0.24)], (-0.68, 0.68), Finish::Black),
        // Covers of the lamps that rise out of the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.33, 0.28), (0.66, 0.32), (0.66, 0.56), (0.36, 0.56)], 0.012, Finish::Black),
        plate(Part::Bonnet, View::Top, &[(0.345, 0.295), (0.645, 0.335), (0.645, 0.545), (0.375, 0.545)], 0.02, Finish::Paint),
        // The outlet of the radiator.
        plate(Part::Bonnet, View::Top, &[(-0.26, 0.62), (0.26, 0.62), (0.3, 0.9), (-0.3, 0.9)], 0.008, Finish::Black),
        row(Part::Bonnet, 4, [0.0, 0.07, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(-0.27, 0.65), (0.27, 0.65), (0.27, 0.685), (-0.27, 0.685)], raise: 0.022, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.64, 0.97), (0.64, 0.97), (0.66, 1.05), (-0.66, 1.05)], 0.005, Finish::Black),
        // Black posts, so that the glass looks like one long visor.
        plate(Part::Shell, View::Side, &[(1.13, 0.785), (1.23, 0.79), (1.68, 1.065), (1.61, 1.065)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.37, 0.965), (2.64, 0.985), (2.3, 1.085), (2.21, 1.085)], 0.006, Finish::Black),
        // The spoiler at the end of the roof, and slats over the engine.
        slab(Part::Wing, &[(2.16, 1.13), (2.38, 1.2), (2.46, 1.2), (2.4, 1.12)], (-0.5, 0.5), Finish::Paint),
        slab(Part::Shell, &[(2.44, 1.06), (2.62, 1.06), (2.62, 1.085), (2.44, 1.085)], (-0.5, 0.5), Finish::Black),
        slab(Part::Shell, &[(2.6, 1.01), (2.78, 1.01), (2.78, 1.035), (2.6, 1.035)], (-0.52, 0.52), Finish::Black),
        slab(Part::Shell, &[(2.76, 0.96), (2.94, 0.96), (2.94, 0.985), (2.76, 0.985)], (-0.54, 0.54), Finish::Black),
        slab(Part::Shell, &[(2.92, 0.92), (3.1, 0.92), (3.1, 0.945), (2.92, 0.945)], (-0.56, 0.56), Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.5, 3.18), (0.5, 3.18), (0.5, 3.4), (-0.5, 3.4)], 0.006, Finish::Black),
        // Inlets behind the doors.
        plate(Part::Shell, View::Side, &[(2.38, 0.72), (2.6, 0.76), (2.6, 0.84), (2.38, 0.82)], 0.006, Finish::Black),
        slab(Part::Shell, &[(1.24, 0.17), (2.62, 0.17), (2.62, 0.25), (1.24, 0.25)], (0.7, 0.8), Finish::Black),
        // The upturned tail and its two round lamps on each side.
        slab(Part::Wing, &[(3.46, 0.92), (3.72, 0.9), (3.76, 1.0), (3.71, 1.0)], (-0.72, 0.72), Finish::Paint),
        plate(Part::Shell, View::Rear, &[(-0.74, 0.62), (0.74, 0.62), (0.72, 0.85), (-0.72, 0.85)], 0.008, Finish::Black),
        round(Part::Shell, View::Rear, (0.6, 0.735), 0.083, 0.03, Finish::TailLamp, Finish::Black),
        round(Part::Shell, View::Rear, (0.4, 0.735), 0.083, 0.03, AMBER, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.67), (0.26, 0.67), (0.26, 0.79), (-0.26, 0.79)], 0.02, PLATE),
        plate(Part::RearBumper, View::Rear, &[(-0.7, 0.25), (0.7, 0.25), (0.72, 0.5), (-0.72, 0.5)], 0.02, Finish::Black),
        drum(Part::Shell, [0.13, 0.36, 3.3], [0.13, 0.36, 3.74], 0.05, Finish::Chrome),
        // The lamps for the night stand on the nose.
        slab(Part::LampPod, &[(0.0, 0.5), (0.2, 0.55), (0.2, 0.58), (0.0, 0.53)], (-0.52, 0.52), Finish::Black),
        case([0.13, 0.65, 0.02], 0.1),
        beam([0.13, 0.65, 0.02], 0.1),
        case([0.38, 0.65, 0.04], 0.1),
        beam([0.38, 0.65, 0.04], 0.1),
        flap(0.78, 1.27, Finish::Black),
        flap(0.78, 3.44, Finish::Black),
    ],
    decals: &[
        Decal { view: View::Side, outline: &[(0.0, 0.2), (3.71, 0.2), (3.71, 0.3), (0.0, 0.3)], colour: BLACK },
        Decal { view: View::Side, outline: &[(0.0, 0.4), (3.71, 0.62), (3.71, 0.68), (0.0, 0.44)], colour: WHITE },
    ],
    // A straight board of brushed metal full of dials, and tan suede.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.055, 0.13),
        helm: Helm { radius: 0.17, thick: 0.015, rim: [0.07, 0.06, 0.055], spokes: &[180.0, 90.0, -90.0], spoke: 0.02, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.08, 0.075, 0.07],
        band: [0.46, 0.46, 0.47],
        lining: [0.3, 0.17, 0.08],
        seat: [0.42, 0.22, 0.08],
        bright: [0.12, 0.12, 0.13],
        tunnel: 0.1,
        inlays: &[
            Inlay::Dial((-0.14, 0.118), 0.031),
            Inlay::Dial((-0.05, 0.118), 0.031),
            Inlay::Dial((0.04, 0.118), 0.031),
            Inlay::Dial((0.13, 0.118), 0.031),
            Inlay::Knobs((-0.02, 0.2), 6, 0.045),
            Inlay::Grip((0.42, 0.14), 0.26),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Peugeot 205 Turbo 16 in its second evolution.
#[rustfmt::skip]
const MUDLARK: Blueprint = Blueprint {
    long: 3.825,
    wide: 1.72,
    high: 1.37,
    axles: [0.68, 3.22],
    wheel: [0.31, 0.23],
    tuck: 0.0,
    ride: 0.23,
    deck: &[(0.0, 0.7), (0.05, 0.74), (0.5, 0.84), (1.0, 0.92), (2.4, 0.94), (3.6, 0.96), (3.825, 0.92)],
    crown: 0.03,
    plan: &[(0.0, 0.73), (0.3, 0.77), (2.2, 0.785), (2.9, 0.8), (3.5, 0.8), (3.825, 0.76)],
    section: &[(0.0, 0.04), (0.2, 0.005), (0.6, 0.0), (0.8, 0.01), (1.0, 0.05)],
    nose: &[(0.23, 0.07), (0.35, 0.0), (0.5, 0.0), (0.7, 0.07)],
    tail: &[(0.23, 0.08), (0.4, 0.0), (0.6, 0.02), (0.96, 0.1)],
    corners: [0.09, 0.06],
    arch: 0.375,
    flare: [0.055, 0.06],
    screens: [1.0, 3.68],
    roof: &[(1.6, 1.315), (1.9, 1.36), (2.5, 1.37), (3.28, 1.31)],
    roof_plan: &[(1.6, 0.57), (3.1, 0.55)],
    panes: &[
        [(1.27, 0.965), (2.2, 0.975), (2.2, 1.275), (1.66, 1.265)],
        [(2.29, 0.975), (3.16, 0.99), (3.05, 1.235), (2.29, 1.275)],
    ],
    frames: [0.04, 0.06],
    doors: &[1.09, 2.24],
    rims: Rims::Spokes(8),
    number: Some((56, 1.66, 0.6)),
    paint: [0.2, 0.21, 0.23],
    accent: RED,
    lamps: (0.56, 0.65),
    details: &[
        bumper(Part::FrontBumper, View::Front, &[(0.23, 0.02), (0.27, 0.05), (0.5, 0.05), (0.54, 0.01)], 0.24, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.36, 0.28), (0.36, 0.28), (0.36, 0.44), (-0.36, 0.44)], 0.058, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.3), (0.66, 0.3), (0.66, 0.42), (0.42, 0.42)], 0.058, Finish::Black),
        slab(Part::FrontBumper, &[(-0.1, 0.2), (0.12, 0.2), (0.12, 0.23), (-0.1, 0.23)], (-0.72, 0.72), Finish::Black),
        // Lamps that lean inwards, and three slats between them.
        plate(Part::FrontBumper, View::Front, &[(-0.39, 0.565), (0.39, 0.565), (0.34, 0.72), (-0.34, 0.72)], 0.008, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.048, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.34, 0.585), (0.34, 0.585), (0.335, 0.605), (-0.335, 0.605)], raise: 0.018, finish: Finish::Paint,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.4, 0.56), (0.74, 0.56), (0.73, 0.725), (0.35, 0.725)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.425, 0.58), (0.66, 0.58), (0.655, 0.705), (0.38, 0.705)], 0.02, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.67, 0.58), (0.735, 0.58), (0.73, 0.705), (0.67, 0.705)], 0.02, AMBER),
        // Outlets in the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.08, 0.36), (0.42, 0.36), (0.48, 0.66), (0.08, 0.66)], 0.01, Finish::Black),
        row(Part::Bonnet, 3, [0.0, 0.09, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(0.09, 0.42), (0.44, 0.42), (0.44, 0.445), (0.09, 0.445)], raise: 0.02, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.62, 0.93), (0.62, 0.93), (0.65, 0.99), (-0.65, 0.99)], 0.005, Finish::Black),
        // Inlets for the engine behind the doors.
        slab(Part::Shell, &[(2.5, 1.0), (3.02, 1.02), (2.94, 1.22), (2.56, 1.25)], (0.6, 0.76), Finish::Paint),
        slab(Part::Shell, &[(2.492, 1.02), (2.54, 1.02), (2.57, 1.23), (2.55, 1.23)], (0.62, 0.745), Finish::Black),
        plate(Part::Shell, View::Side, &[(2.42, 0.48), (2.72, 0.48), (2.76, 0.66), (2.42, 0.66)], 0.006, Finish::Black),
        row(Part::Shell, 3, [0.0, 0.055, 0.0], &Detail::Plate {
            view: View::Side, outline: &[(2.42, 0.51), (2.74, 0.51), (2.74, 0.53), (2.42, 0.53)], raise: 0.014, finish: Finish::Paint,
        }),
        slab(Part::Shell, &[(1.1, 0.2), (2.8, 0.2), (2.8, 0.28), (1.1, 0.28)], (0.7, 0.81), Finish::Black),
        // The tail.
        bumper(Part::RearBumper, View::Rear, &[(0.24, 0.02), (0.28, 0.05), (0.5, 0.05), (0.54, 0.01)], 0.2, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.62, 0.26), (0.62, 0.26), (0.62, 0.38), (-0.62, 0.38)], 0.056, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.76, 0.6), (0.76, 0.6), (0.74, 0.82), (-0.74, 0.82)], 0.008, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.5, 0.62), (0.74, 0.62), (0.725, 0.8), (0.5, 0.8)], 0.018, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.62, 0.62), (0.74, 0.62), (0.735, 0.68), (0.62, 0.68)], 0.026, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.65), (0.26, 0.65), (0.26, 0.77), (-0.26, 0.77)], 0.018, PLATE),
        drum(Part::Shell, [0.12, 0.3, 3.5], [0.12, 0.3, 3.92], 0.05, Finish::Chrome),
        // The wide wing over the rear window.
        slab(Part::Wing, &[(3.2, 1.35), (3.42, 1.42), (3.82, 1.5), (3.82, 1.47), (3.46, 1.38)], (-0.7, 0.7), Finish::Paint),
        slab(Part::Wing, &[(3.2, 1.3), (3.3, 1.42), (3.88, 1.54), (3.88, 1.36), (3.6, 1.2)], (0.7, 0.725), Finish::Paint),
        slab(Part::Wing, &[(3.4, 1.24), (3.58, 1.12), (3.7, 1.47), (3.5, 1.42)], (0.38, 0.405), Finish::Black),
        // Lamps for the night.
        slab(Part::LampPod, &[(-0.02, 0.73), (0.08, 0.74), (0.08, 0.77), (-0.02, 0.76)], (-0.5, 0.5), Finish::Black),
        case([0.13, 0.86, -0.02], 0.1),
        beam([0.13, 0.86, -0.02], 0.1),
        case([0.38, 0.86, -0.02], 0.1),
        beam([0.38, 0.86, -0.02], 0.1),
        flap(0.76, 1.12, Finish::Accent),
        flap(0.76, 3.66, Finish::Accent),
    ],
    decals: &[
        Decal { view: View::Side, outline: &[(0.0, 0.42), (3.825, 0.42), (3.825, 0.47), (0.0, 0.47)], colour: RED },
        Decal { view: View::Side, outline: &[(0.0, 0.36), (3.825, 0.36), (3.825, 0.4), (0.0, 0.4)], colour: WHITE },
        Decal { view: View::Top, outline: &[(0.5, 0.0), (0.58, 0.0), (0.58, 4.0), (0.5, 4.0)], colour: RED },
    ],
    // Square and grey, with red seats and a panel of fuses for the co-driver.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.054, 0.13),
        helm: Helm { radius: 0.174, thick: 0.018, rim: [0.07, 0.07, 0.075], spokes: &[130.0, -130.0], spoke: 0.045, hub: 0.052, square: true },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.24, 0.24, 0.25],
        band: [0.15, 0.15, 0.16],
        lining: [0.44, 0.44, 0.45],
        seat: [0.36, 0.035, 0.03],
        bright: [0.6, 0.05, 0.04],
        tunnel: 0.08,
        inlays: &[
            Inlay::Vent((0.0, 0.108), (0.2, 0.04)),
            Inlay::Dial((-0.05, 0.185), 0.031),
            Inlay::Dial((0.04, 0.185), 0.031),
            Inlay::Plate((0.4, 0.165), (0.3, 0.1), [0.42, 0.42, 0.43]),
            Inlay::Knobs((0.4, 0.145), 6, 0.042),
            Inlay::Knobs((0.4, 0.185), 6, 0.042),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Saab 96 V4.
#[rustfmt::skip]
const FROSTBITE: Blueprint = Blueprint {
    long: 4.17,
    wide: 1.6,
    high: 1.47,
    axles: [0.83, 3.325],
    wheel: [0.31, 0.17],
    tuck: 0.04,
    ride: 0.26,
    deck: &[(0.0, 0.72), (0.06, 0.8), (0.2, 0.87), (0.5, 0.94), (1.0, 0.985), (1.35, 1.0), (3.3, 0.97), (3.6, 0.92), (3.9, 0.82), (4.1, 0.71), (4.17, 0.64)],
    haunch: &[(0.0, -0.03), (0.4, -0.05), (1.2, -0.03), (1.6, 0.0)],
    crown: 0.05,
    plan: &[(0.0, 0.66), (0.3, 0.74), (0.8, 0.775), (3.0, 0.775), (3.7, 0.73), (4.17, 0.62)],
    section: &[(0.0, 0.07), (0.2, 0.025), (0.45, 0.0), (0.66, 0.006), (0.86, 0.035), (1.0, 0.085)],
    nose: &[(0.26, 0.14), (0.42, 0.04), (0.56, 0.0), (0.74, 0.04)],
    tail: &[(0.26, 0.14), (0.42, 0.02), (0.55, 0.0), (0.66, 0.02)],
    corners: [0.2, 0.26],
    arch: 0.355,
    flare: [0.012, 0.012],
    screens: [1.36, 3.66],
    roof: &[(1.76, 1.39), (1.95, 1.44), (2.35, 1.47), (2.75, 1.44), (3.22, 1.3)],
    roof_plan: &[(1.7, 0.54), (2.5, 0.55), (3.22, 0.47)],
    waist: &[(1.3, 0.68), (2.3, 0.7), (3.1, 0.65), (3.6, 0.54)],
    panes: &[
        [(1.56, 1.03), (2.38, 1.025), (2.4, 1.38), (1.84, 1.35)],
        [(2.45, 1.025), (3.24, 1.02), (3.1, 1.22), (2.47, 1.38)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.4, 2.41],
    rims: Rims::Steel,
    classic: true,
    number: Some((20, 1.92, 0.67)),
    paint: [0.52, 0.03, 0.025],
    accent: BLACK,
    lamps: (0.56, 0.69),
    details: &[
        // A wide grille in chrome, with a round lamp at each end.
        plate(Part::FrontBumper, View::Front, &[(-0.41, 0.56), (0.41, 0.56), (0.46, 0.75), (-0.46, 0.75)], 0.012, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.39, 0.575), (0.39, 0.575), (0.44, 0.735), (-0.44, 0.735)], 0.022, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.048, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.39, 0.592), (0.39, 0.592), (0.39, 0.602), (-0.39, 0.602)], raise: 0.03, finish: Finish::Chrome,
        }),
        round(Part::FrontBumper, View::Front, (0.565, 0.675), 0.088, 0.05, Finish::HeadLamp, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.52), (0.62, 0.52), (0.62, 0.56), (0.5, 0.56)], 0.02, AMBER),
        bumper(Part::FrontBumper, View::Front, &[(0.4, 0.02), (0.41, 0.075), (0.49, 0.08), (0.5, 0.02)], 0.34, Finish::Chrome),
        slab(Part::FrontBumper, &[(0.06, 0.24), (0.9, 0.18), (0.9, 0.2), (0.06, 0.28)], (-0.4, 0.4), STEEL),
        // The bonnet's bulge, and its straps.
        plate(Part::Bonnet, View::Top, &[(-0.2, 0.2), (0.2, 0.2), (0.27, 1.22), (-0.27, 1.22)], 0.02, Finish::Paint),
        plate(Part::Bonnet, View::Top, &[(0.4, 0.16), (0.44, 0.16), (0.44, 0.42), (0.4, 0.42)], 0.012, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.5, 1.28), (0.5, 1.28), (0.52, 1.33), (-0.52, 1.33)], 0.006, Finish::Black),
        // Bright strips along the sills.
        plate(Part::Shell, View::Side, &[(1.22, 0.3), (2.94, 0.3), (2.94, 0.325), (1.22, 0.325)], 0.01, Finish::Chrome),
        // Slots in the pillars.
        row(Part::Shell, 3, [0.05, -0.012, 0.0], &Detail::Plate {
            view: View::Side, outline: &[(3.3, 1.03), (3.325, 1.03), (3.26, 1.13), (3.235, 1.13)], raise: 0.008, finish: Finish::Black,
        }),
        // Tall lamps on the ends of the rear wings.
        plate(Part::Shell, View::Rear, &[(0.44, 0.5), (0.55, 0.5), (0.54, 0.67), (0.44, 0.68)], 0.02, Finish::Chrome),
        plate(Part::Shell, View::Rear, &[(0.45, 0.555), (0.54, 0.555), (0.53, 0.66), (0.45, 0.67)], 0.045, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.45, 0.51), (0.54, 0.51), (0.54, 0.55), (0.45, 0.55)], 0.045, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.51), (0.26, 0.51), (0.26, 0.62), (-0.26, 0.62)], 0.014, PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.38, 0.02), (0.39, 0.07), (0.47, 0.075), (0.48, 0.02)], 0.36, Finish::Chrome),
        drum(Part::Shell, [0.4, 0.26, 3.7], [0.4, 0.26, 4.16], 0.035, Finish::Chrome),
        // Two huge lamps, and two lower ones between them.
        slab(Part::LampPod, &[(-0.13, 0.49), (0.0, 0.49), (0.0, 0.515), (-0.13, 0.515)], (-0.42, 0.42), Finish::Black),
        case([0.32, 0.62, -0.16], 0.115),
        beam([0.32, 0.62, -0.16], 0.115),
        case([0.1, 0.6, -0.16], 0.09),
        beam([0.1, 0.6, -0.16], 0.09),
        flap(0.68, 1.25, Finish::Black),
        flap(0.68, 3.74, Finish::Black),
    ],
    decals: &[
        Decal { view: View::Top, outline: &[(-0.5, 1.6), (0.5, 1.6), (0.5, 3.2), (-0.5, 3.2)], colour: WHITE },
    ],
    // A thin padded board with two round dials, a big thin wheel, and the lever on its column.
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.056, 0.15),
        helm: Helm { radius: 0.19, thick: 0.013, rim: [0.05, 0.05, 0.05], spokes: &[90.0, -90.0], spoke: 0.03, hub: 0.05, square: false },
        seats: Seats::Shell,
        lever: Lever::Column,
        dash: [0.06, 0.055, 0.05],
        band: [0.42, 0.03, 0.025],
        lining: [0.66, 0.62, 0.53],
        seat: [0.23, 0.12, 0.06],
        leather: true,
        bright: [0.62, 0.58, 0.48],
        thin: true,
        tunnel: 0.0,
        inlays: &[
            Inlay::Dial((-0.08, 0.115), 0.03),
            Inlay::Dial((0.0, 0.115), 0.03),
            Inlay::Knobs((0.14, 0.115), 3, 0.05),
            Inlay::Grip((0.42, 0.115), 0.26),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Audi Sport Quattro S1 E2, with its wings at both ends.
#[rustfmt::skip]
const QUATRAIN: Blueprint = Blueprint {
    long: 4.24,
    wide: 1.86,
    high: 1.35,
    axles: [0.93, 3.155],
    wheel: [0.325, 0.255],
    tuck: 0.0,
    ride: 0.22,
    deck: &[(0.0, 0.76), (0.04, 0.8), (1.52, 0.93), (3.7, 0.95), (4.24, 0.92)],
    crown: 0.02,
    plan: &[(0.0, 0.78), (0.3, 0.8), (3.7, 0.8), (4.24, 0.77)],
    section: &[(0.0, 0.03), (0.2, 0.0), (0.62, 0.0), (0.68, 0.014), (1.0, 0.045)],
    nose: &[(0.22, 0.04), (0.4, 0.0), (0.6, 0.0), (0.78, 0.03)],
    tail: &[(0.22, 0.08), (0.45, 0.0), (0.9, 0.05)],
    corners: [0.05, 0.05],
    arch: 0.4,
    flare: [0.12, 0.12],
    boxy: true,
    screens: [1.52, 3.74],
    roof: &[(1.98, 1.295), (2.25, 1.34), (2.7, 1.35), (3.12, 1.3)],
    roof_plan: &[(1.9, 0.57), (3.1, 0.55)],
    panes: &[
        [(1.76, 0.97), (2.56, 0.975), (2.56, 1.255), (2.06, 1.25)],
        [(2.63, 0.975), (3.24, 0.985), (3.06, 1.23), (2.63, 1.255)],
    ],
    frames: [0.04, 0.06],
    doors: &[1.5, 2.6],
    rims: Rims::Spokes(5),
    number: Some((4, 2.04, 0.61)),
    paint: WHITE,
    accent: RED,
    lamps: (0.6, 0.675),
    details: &[
        // Two oblong lamps on each side of a black grille.
        plate(Part::FrontBumper, View::Front, &[(-0.76, 0.595), (0.76, 0.595), (0.75, 0.755), (-0.75, 0.755)], 0.01, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.045, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.28, 0.615), (0.28, 0.615), (0.28, 0.626), (-0.28, 0.626)], raise: 0.018, finish: STEEL,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.53, 0.612), (0.735, 0.612), (0.73, 0.738), (0.53, 0.738)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.31, 0.612), (0.515, 0.612), (0.515, 0.738), (0.31, 0.738)], 0.022, Finish::HeadLamp),
        // The great air dam with its openings, winglets, and the plough below.
        bumper(Part::FrontBumper, View::Front, &[(0.22, 0.05), (0.26, 0.09), (0.52, 0.08), (0.57, 0.01)], 0.3, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.4, 0.29), (0.4, 0.29), (0.4, 0.5), (-0.4, 0.5)], 0.092, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.47, 0.32), (0.7, 0.32), (0.7, 0.48), (0.47, 0.48)], 0.094, Finish::Black),
        slab(Part::FrontBumper, &[(-0.27, 0.19), (0.3, 0.19), (0.3, 0.215), (-0.24, 0.225)], (-0.9, 0.9), Finish::Black),
        slab(Part::FrontBumper, &[(-0.26, 0.19), (0.36, 0.19), (0.36, 0.52), (0.1, 0.52), (-0.24, 0.3)], (0.9, 0.93), Finish::Paint),
        slab(Part::FrontBumper, &[(-0.2, 0.31), (0.2, 0.42), (0.2, 0.445), (-0.2, 0.33)], (0.77, 0.91), Finish::Paint),
        // Outlets all over the bonnet.
        plate(Part::Bonnet, View::Top, &[(-0.5, 0.3), (0.5, 0.3), (0.5, 0.62), (-0.5, 0.62)], 0.008, Finish::Black),
        row(Part::Bonnet, 3, [0.0, 0.1, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(-0.48, 0.33), (0.48, 0.33), (0.48, 0.365), (-0.48, 0.365)], raise: 0.022, finish: Finish::Paint,
        }),
        plate(Part::Bonnet, View::Top, &[(0.26, 0.86), (0.56, 0.86), (0.56, 1.16), (0.26, 1.16)], 0.01, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.64, 1.42), (0.64, 1.42), (0.66, 1.5), (-0.66, 1.5)], 0.005, Finish::Black),
        // Wider sills, inlets behind the doors, and a vent on the roof.
        slab(Part::Shell, &[(1.34, 0.19), (2.74, 0.19), (2.74, 0.31), (1.34, 0.31)], (0.74, 0.88), Finish::Black),
        plate(Part::Shell, View::Side, &[(2.66, 0.6), (2.76, 0.6), (2.8, 0.76), (2.66, 0.76)], 0.02, Finish::Black),
        slab(Part::Shell, &[(2.2, 1.33), (2.22, 1.42), (2.5, 1.38), (2.5, 1.33)], (-0.16, 0.16), Finish::Paint),
        slab(Part::Shell, &[(2.193, 1.36), (2.213, 1.41), (2.23, 1.41), (2.23, 1.36)], (-0.14, 0.14), Finish::Black),
        // The tail lets the air of the coolers out.
        plate(Part::Shell, View::Rear, &[(-0.75, 0.62), (0.75, 0.62), (0.73, 0.82), (-0.73, 0.82)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.44, 0.64), (0.73, 0.64), (0.715, 0.8), (0.44, 0.8)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.63, 0.64), (0.73, 0.64), (0.725, 0.7), (0.63, 0.7)], 0.028, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.66), (0.26, 0.66), (0.26, 0.78), (-0.26, 0.78)], 0.02, PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.3, 0.02), (0.33, 0.07), (0.54, 0.07), (0.57, 0.01)], 0.25, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.62, 0.34), (0.62, 0.34), (0.62, 0.52), (-0.62, 0.52)], 0.076, Finish::Black),
        row(Part::RearBumper, 2, [0.0, 0.07, 0.0], &Detail::Plate {
            view: View::Rear, outline: &[(-0.6, 0.365), (0.6, 0.365), (0.6, 0.38), (-0.6, 0.38)], raise: 0.086, finish: STEEL,
        }),
        drum(Part::Shell, [-0.42, 0.27, 3.9], [-0.42, 0.27, 4.36], 0.055, Finish::Chrome),
        // The rear wing: a deep box of two planes between its sides.
        slab(Part::Wing, &[(3.52, 1.15), (3.8, 1.2), (4.42, 1.33), (4.42, 1.3), (3.84, 1.16)], (-0.76, 0.76), Finish::Paint),
        slab(Part::Wing, &[(3.86, 0.97), (4.1, 0.98), (4.4, 1.09), (4.4, 1.065), (4.1, 0.95)], (-0.76, 0.76), Finish::Paint),
        slab(Part::Wing, &[(3.72, 0.9), (4.3, 0.86), (4.48, 1.05), (4.48, 1.36), (4.3, 1.36), (3.6, 1.2)], (0.76, 0.79), Finish::Paint),
        slab(Part::Wing, &[(3.9, 0.96), (4.3, 1.04), (4.36, 1.3), (3.9, 1.2)], (0.24, 0.26), Finish::Black),
        // Lamps for the night.
        slab(Part::LampPod, &[(-0.02, 0.78), (0.08, 0.79), (0.08, 0.82), (-0.02, 0.81)], (-0.56, 0.56), Finish::Black),
        case([0.15, 0.91, -0.02], 0.1),
        beam([0.15, 0.91, -0.02], 0.1),
        case([0.43, 0.91, -0.02], 0.1),
        beam([0.43, 0.91, -0.02], 0.1),
        flap(0.8, 1.4, Finish::Accent),
        flap(0.8, 3.62, Finish::Accent),
    ],
    decals: &[
        // A dark band with a red edge that steps up behind the doors.
        Decal { view: View::Side, outline: &[(0.0, 0.2), (4.24, 0.2), (4.24, 0.74), (2.95, 0.74), (2.5, 0.42), (0.0, 0.42)], colour: GREY },
        Decal { view: View::Side, outline: &[(0.0, 0.42), (2.5, 0.42), (2.95, 0.74), (4.24, 0.74), (4.24, 0.8), (2.93, 0.8), (2.48, 0.48), (0.0, 0.48)], colour: RED },
        Decal { view: View::Top, outline: &[(0.6, 0.0), (0.7, 0.0), (0.7, 1.6), (0.6, 1.6)], colour: RED },
    ],
    // Edges everywhere, a wall of switches, and seats in brown suede.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.055, 0.135),
        helm: Helm { radius: 0.174, thick: 0.019, rim: [0.1, 0.085, 0.07], spokes: &[180.0, 90.0, -90.0], spoke: 0.042, hub: 0.05, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.14, 0.12, 0.105],
        band: [0.09, 0.08, 0.075],
        lining: [0.55, 0.53, 0.49],
        seat: [0.2, 0.13, 0.085],
        bright: [0.62, 0.05, 0.04],
        tunnel: 0.17,
        inlays: &[
            Inlay::Dial((-0.07, 0.118), 0.031),
            Inlay::Dial((0.02, 0.118), 0.031),
            Inlay::Dial((0.11, 0.118), 0.031),
            Inlay::Plate((0.02, 0.2), (0.26, 0.07), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.185), 5, 0.045),
            Inlay::Knobs((0.02, 0.22), 5, 0.045),
            Inlay::Vent((0.57, 0.112), (0.11, 0.045)),
            Inlay::Plate((0.38, 0.195), (0.3, 0.07), [0.17, 0.145, 0.125]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Toyota Celica GT-Four (ST185), its lamps sunk into the nose.
#[rustfmt::skip]
const SISU: Blueprint = Blueprint {
    long: 4.41,
    wide: 1.76,
    high: 1.31,
    axles: [0.95, 3.475],
    wheel: [0.32, 0.22],
    tuck: 0.0,
    ride: 0.22,
    deck: &[(0.0, 0.6), (0.1, 0.66), (0.5, 0.76), (1.0, 0.85), (1.44, 0.91), (2.6, 0.945), (3.9, 0.98), (4.25, 0.97), (4.41, 0.9)],
    crown: 0.05,
    plan: &[(0.0, 0.66), (0.35, 0.79), (0.95, 0.84), (1.8, 0.82), (2.6, 0.82), (3.4, 0.85), (4.0, 0.81), (4.41, 0.7)],
    section: &[(0.0, 0.06), (0.22, 0.02), (0.5, 0.0), (0.74, 0.012), (0.9, 0.045), (1.0, 0.09)],
    nose: &[(0.22, 0.09), (0.34, 0.01), (0.44, 0.0), (0.6, 0.09)],
    tail: &[(0.22, 0.14), (0.42, 0.0), (0.6, 0.0), (0.9, 0.08)],
    corners: [0.24, 0.2],
    arch: 0.375,
    flare: [0.035, 0.035],
    screens: [1.42, 3.98],
    roof: &[(2.14, 1.235), (2.45, 1.295), (2.75, 1.31), (3.12, 1.265)],
    roof_plan: &[(2.1, 0.55), (3.1, 0.52)],
    waist: &[(1.4, 0.73), (2.6, 0.745), (3.5, 0.71), (4.0, 0.64)],
    panes: &[
        [(1.76, 0.95), (2.74, 0.98), (2.68, 1.235), (2.2, 1.205)],
        [(2.8, 0.985), (3.58, 1.02), (3.22, 1.185), (2.74, 1.235)],
    ],
    frames: [0.04, 0.05],
    doors: &[1.5, 2.77],
    rims: Rims::Spokes(6),
    number: Some((9, 2.06, 0.59)),
    paint: [0.02, 0.27, 0.27],
    accent: WHITE,
    lamps: (0.52, 0.55),
    details: &[
        bumper(Part::FrontBumper, View::Front, &[(0.22, 0.01), (0.26, 0.035), (0.43, 0.035), (0.47, 0.005)], 0.45, Finish::Paint),
        // One long mouth low down, and small lamps above it.
        plate(Part::FrontBumper, View::Front, &[(-0.5, 0.27), (0.5, 0.27), (0.46, 0.4), (-0.46, 0.4)], 0.042, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.48, 0.33), (0.48, 0.33), (0.48, 0.345), (-0.48, 0.345)], 0.052, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.49), (0.3, 0.49), (0.28, 0.535), (-0.28, 0.535)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.35, 0.475), (0.62, 0.48), (0.62, 0.55), (0.35, 0.54)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.365, 0.487), (0.51, 0.49), (0.51, 0.537), (0.365, 0.53)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.49), (0.61, 0.492), (0.61, 0.538), (0.52, 0.537)], 0.022, AMBER),
        slab(Part::FrontBumper, &[(0.0, 0.195), (0.3, 0.195), (0.3, 0.225), (0.0, 0.225)], (-0.64, 0.64), Finish::Black),
        // Covers of the lamps.
        plate(Part::Bonnet, View::Top, &[(0.33, 0.26), (0.67, 0.32), (0.67, 0.55), (0.33, 0.52)], 0.012, Finish::Black),
        plate(Part::Bonnet, View::Top, &[(0.345, 0.275), (0.655, 0.335), (0.655, 0.535), (0.345, 0.505)], 0.02, Finish::Paint),
        // The wide low scoop, and outlets beside it.
        slab(Part::Bonnet, &[(0.7, 0.82), (0.76, 0.925), (1.0, 0.94), (1.24, 0.915)], (-0.2, 0.2), Finish::Paint),
        slab(Part::Bonnet, &[(0.694, 0.85), (0.737, 0.905), (0.76, 0.905), (0.76, 0.85)], (-0.17, 0.17), Finish::Black),
        plate(Part::Bonnet, View::Top, &[(0.28, 0.74), (0.58, 0.74), (0.58, 0.98), (0.28, 0.98)], 0.01, Finish::Black),
        row(Part::Bonnet, 2, [0.0, 0.08, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(0.3, 0.8), (0.56, 0.8), (0.56, 0.83), (0.3, 0.83)], raise: 0.02, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.62, 1.34), (0.62, 1.34), (0.66, 1.41), (-0.66, 1.41)], 0.006, Finish::Black),
        slab(Part::Shell, &[(1.36, 0.19), (3.04, 0.19), (3.04, 0.27), (1.36, 0.27)], (0.72, 0.83), Finish::Paint),
        // The tail, with one dark band for all its lamps.
        bumper(Part::RearBumper, View::Rear, &[(0.23, 0.01), (0.28, 0.04), (0.55, 0.045), (0.6, 0.005)], 0.4, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.5, 0.25), (0.5, 0.25), (0.46, 0.33), (-0.46, 0.33)], 0.045, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.68, 0.66), (0.68, 0.66), (0.66, 0.81), (-0.66, 0.81)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.3, 0.675), (0.55, 0.675), (0.54, 0.795), (0.3, 0.795)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.56, 0.675), (0.67, 0.675), (0.655, 0.795), (0.555, 0.795)], 0.024, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.675), (0.26, 0.675), (0.26, 0.79), (-0.26, 0.79)], 0.02, PLATE),
        drum(Part::Shell, [0.5, 0.24, 4.1], [0.5, 0.24, 4.46], 0.05, Finish::Chrome),
        // The wing arches over the tail.
        slab(Part::Wing, &[(4.06, 1.13), (4.12, 1.165), (4.36, 1.18), (4.36, 1.155), (4.14, 1.135)], (-0.68, 0.68), Finish::Paint),
        slab(Part::Wing, &[(4.0, 0.95), (4.3, 0.93), (4.38, 1.185), (4.08, 1.17)], (0.64, 0.69), Finish::Paint),
        // Lamps for the night.
        slab(Part::LampPod, &[(-0.05, 0.56), (0.12, 0.6), (0.12, 0.63), (-0.05, 0.59)], (-0.5, 0.5), Finish::Black),
        case([0.13, 0.69, -0.04], 0.1),
        beam([0.13, 0.69, -0.04], 0.1),
        case([0.38, 0.69, -0.02], 0.1),
        beam([0.38, 0.69, -0.02], 0.1),
        flap(0.77, 1.39, Finish::Accent),
        flap(0.77, 3.91, Finish::Accent),
    ],
    decals: &[
        // White below a line that climbs to the tail, with an orange edge.
        Decal { view: View::Side, outline: &[(0.0, 0.2), (4.41, 0.2), (4.41, 0.72), (0.0, 0.36)], colour: WHITE },
        Decal { view: View::Side, outline: &[(0.0, 0.36), (4.41, 0.72), (4.41, 0.78), (0.0, 0.39)], colour: ORANGE },
    ],
    // Black curves that wrap round the driver.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.054, 0.13),
        helm: Helm { radius: 0.176, thick: 0.018, rim: [0.07, 0.07, 0.075], spokes: &[180.0, 88.0, -88.0], spoke: 0.044, hub: 0.05, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.1, 0.11, 0.12],
        band: [0.07, 0.08, 0.085],
        lining: [0.55, 0.56, 0.55],
        seat: [0.04, 0.2, 0.2],
        bright: [0.75, 0.3, 0.05],
        tunnel: 0.16,
        inlays: &[
            Inlay::Vent((0.02, 0.105), (0.18, 0.04)),
            Inlay::Vent((0.59, 0.105), (0.1, 0.04)),
            Inlay::Screen((0.03, 0.165), (0.14, 0.035), [0.3, 0.16, 0.03]),
            Inlay::Knobs((0.03, 0.215), 4, 0.045),
            Inlay::Grip((0.38, 0.17), 0.26),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Ford Focus WRC of 1999 to 2003.
#[rustfmt::skip]
const LARKSPUR: Blueprint = Blueprint {
    long: 4.15,
    wide: 1.78,
    high: 1.42,
    axles: [0.83, 3.445],
    wheel: [0.325, 0.225],
    tuck: 0.0,
    ride: 0.22,
    deck: &[(0.0, 0.74), (0.08, 0.78), (0.5, 0.88), (1.15, 0.99), (2.5, 1.015), (3.75, 1.05), (3.95, 1.03), (4.15, 0.94)],
    crown: 0.05,
    plan: &[(0.0, 0.7), (0.3, 0.79), (0.83, 0.83), (2.2, 0.825), (3.4, 0.835), (3.8, 0.81), (4.15, 0.72)],
    section: &[(0.0, 0.05), (0.2, 0.01), (0.5, 0.0), (0.56, 0.012), (0.8, 0.02), (1.0, 0.07)],
    nose: &[(0.22, 0.06), (0.34, 0.0), (0.5, 0.0), (0.74, 0.12)],
    tail: &[(0.22, 0.08), (0.4, 0.0), (0.62, 0.01), (0.95, 0.09)],
    corners: [0.18, 0.16],
    arch: 0.39,
    flare: [0.055, 0.055],
    screens: [1.12, 3.92],
    roof: &[(1.9, 1.35), (2.2, 1.405), (2.6, 1.42), (3.1, 1.39), (3.5, 1.32)],
    roof_plan: &[(1.9, 0.57), (3.5, 0.54)],
    waist: &[(1.1, 0.73), (2.4, 0.745), (3.4, 0.735), (3.9, 0.68)],
    panes: &[
        [(1.46, 1.025), (2.44, 1.045), (2.46, 1.34), (1.96, 1.31)],
        [(2.52, 1.045), (3.4, 1.12), (3.14, 1.3), (2.53, 1.34)],
    ],
    frames: [0.04, 0.05],
    doors: &[1.26, 2.48],
    rims: Rims::Spokes(7),
    number: Some((11, 1.86, 0.63)),
    paint: [0.13, 0.12, 0.5],
    accent: WHITE,
    lamps: (0.58, 0.68),
    details: &[
        bumper(Part::FrontBumper, View::Front, &[(0.22, 0.02), (0.26, 0.05), (0.52, 0.045), (0.57, 0.005)], 0.4, Finish::Paint),
        // Sharp lamps that climb outwards, and a slim oval between them.
        plate(Part::FrontBumper, View::Front, &[(0.33, 0.6), (0.56, 0.585), (0.72, 0.68), (0.71, 0.77), (0.4, 0.715)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.36, 0.615), (0.55, 0.602), (0.665, 0.672), (0.655, 0.745), (0.41, 0.7)], 0.024, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.672, 0.675), (0.71, 0.695), (0.7, 0.757), (0.662, 0.748)], 0.024, AMBER),
        plate(Part::FrontBumper, View::Front, &[(-0.25, 0.615), (0.25, 0.615), (0.3, 0.655), (0.26, 0.69), (-0.26, 0.69), (-0.3, 0.655)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.26, 0.648), (0.26, 0.648), (0.26, 0.662), (-0.26, 0.662)], 0.02, Finish::Chrome),
        // The mouth below is as deep as the bumper.
        plate(Part::FrontBumper, View::Front, &[(-0.46, 0.27), (0.46, 0.27), (0.36, 0.5), (-0.36, 0.5)], 0.055, Finish::Black),
        row(Part::FrontBumper, 2, [0.0, 0.075, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.4, 0.335), (0.4, 0.335), (0.39, 0.348), (-0.39, 0.348)], raise: 0.063, finish: STEEL,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.29), (0.66, 0.29), (0.66, 0.46), (0.47, 0.46)], 0.055, Finish::Black),
        slab(Part::FrontBumper, &[(-0.07, 0.195), (0.3, 0.195), (0.3, 0.225), (-0.07, 0.225)], (-0.68, 0.68), Finish::Black),
        // Outlets in the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.1, 0.46), (0.44, 0.52), (0.5, 0.82), (0.1, 0.76)], 0.01, Finish::Black),
        row(Part::Bonnet, 2, [0.0, 0.11, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(0.11, 0.54), (0.45, 0.6), (0.46, 0.64), (0.11, 0.58)], raise: 0.022, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.62, 1.04), (0.62, 1.04), (0.67, 1.11), (-0.67, 1.11)], 0.006, Finish::Black),
        slab(Part::Shell, &[(2.0, 1.36), (2.02, 1.47), (2.28, 1.44), (2.34, 1.39)], (-0.15, 0.15), Finish::Paint),
        slab(Part::Shell, &[(1.994, 1.41), (2.012, 1.46), (2.03, 1.46), (2.03, 1.41)], (-0.125, 0.125), Finish::Black),
        slab(Part::Shell, &[(1.26, 0.19), (3.02, 0.19), (3.02, 0.27), (1.26, 0.27)], (0.73, 0.84), Finish::Paint),
        // Tall tail lamps in the pillars, high above the bumper.
        slab(Part::Shell, &[(3.76, 1.02), (3.54, 1.25), (3.63, 1.27), (3.96, 1.07), (4.02, 0.99)], (0.6, 0.69), Finish::Black),
        slab(Part::Shell, &[(3.8, 1.03), (3.585, 1.245), (3.645, 1.275), (3.975, 1.075), (4.02, 1.01)], (0.61, 0.695), Finish::TailLamp),
        slab(Part::Shell, &[(3.79, 1.1), (3.76, 1.14), (3.83, 1.18), (3.87, 1.16)], (0.608, 0.698), AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.68), (0.26, 0.68), (0.26, 0.8), (-0.26, 0.8)], 0.012, PLATE),
        plate(Part::Shell, View::Rear, &[(-0.5, 0.875), (0.5, 0.875), (0.5, 0.89), (-0.5, 0.89)], 0.006, Finish::Black),
        bumper(Part::RearBumper, View::Rear, &[(0.23, 0.01), (0.28, 0.05), (0.52, 0.055), (0.58, 0.005)], 0.4, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.55, 0.26), (0.55, 0.26), (0.5, 0.38), (-0.5, 0.38)], 0.06, Finish::Black),
        drum(Part::Shell, [-0.36, 0.31, 3.9], [-0.36, 0.31, 4.26], 0.055, Finish::Chrome),
        // The big wing at the end of the roof.
        slab(Part::Wing, &[(3.5, 1.45), (3.62, 1.475), (3.98, 1.53), (3.98, 1.505), (3.66, 1.44)], (-0.64, 0.64), Finish::Paint),
        slab(Part::Wing, &[(3.42, 1.32), (3.56, 1.36), (3.8, 1.38), (3.8, 1.36), (3.5, 1.31)], (-0.56, 0.56), Finish::Paint),
        slab(Part::Wing, &[(3.44, 1.3), (3.46, 1.46), (4.02, 1.55), (4.02, 1.4), (3.8, 1.32)], (0.64, 0.665), Finish::Paint),
        slab(Part::Wing, &[(3.5, 1.32), (3.6, 1.46), (3.84, 1.5), (3.72, 1.35)], (0.24, 0.26), Finish::Black),
        // Lamps for the night.
        slab(Part::LampPod, &[(0.06, 0.8), (0.2, 0.84), (0.2, 0.87), (0.06, 0.83)], (-0.48, 0.48), Finish::Black),
        case([0.12, 0.93, 0.04], 0.095),
        beam([0.12, 0.93, 0.04], 0.095),
        case([0.35, 0.93, 0.06], 0.095),
        beam([0.35, 0.93, 0.06], 0.095),
        flap(0.78, 1.29, Finish::Accent),
        flap(0.78, 3.9, Finish::Accent),
    ],
    decals: &[
        // A white wedge from the front wheel to the roof's end.
        Decal { view: View::Side, outline: &[(0.0, 0.42), (1.2, 0.42), (3.0, 0.72), (4.15, 0.95), (4.15, 0.66), (2.9, 0.6), (1.2, 0.34), (0.0, 0.34)], colour: WHITE },
        Decal { view: View::Side, outline: &[(1.2, 0.29), (2.9, 0.55), (4.15, 0.61), (4.15, 0.56), (2.9, 0.5), (1.2, 0.25)], colour: ORANGE },
        Decal { view: View::Top, outline: &[(-0.09, 0.0), (0.09, 0.0), (0.16, 4.2), (-0.16, 4.2)], colour: WHITE },
    ],
    // Sharp folds, bare carbon, a display instead of dials to read, and a tall lever.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.05, 0.12),
        helm: Helm { radius: 0.17, thick: 0.02, rim: [0.06, 0.06, 0.07], spokes: &[180.0, 75.0, -75.0], spoke: 0.05, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.13, 0.13, 0.15],
        band: [0.05, 0.05, 0.055],
        lining: [0.36, 0.37, 0.4],
        seat: [0.06, 0.07, 0.3],
        bright: [0.08, 0.14, 0.6],
        tunnel: 0.22,
        inlays: &[
            Inlay::Screen((-0.1, 0.13), (0.1, 0.05), [0.05, 0.2, 0.24]),
            Inlay::RoundVent((0.12, 0.12), 0.035),
            Inlay::RoundVent((0.58, 0.12), 0.035),
            Inlay::Plate((0.02, 0.2), (0.24, 0.06), [0.16, 0.16, 0.17]),
            Inlay::Knobs((0.02, 0.2), 5, 0.042),
            Inlay::Screen((0.35, 0.14), (0.12, 0.05), [0.24, 0.2, 0.05]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Mitsubishi Pajero Evolution as it ran to Dakar.
#[rustfmt::skip]
const TERNARY: Blueprint = Blueprint {
    long: 4.07,
    wide: 1.9,
    high: 1.9,
    axles: [0.78, 3.2],
    wheel: [0.405, 0.27],
    tuck: 0.0,
    ride: 0.46,
    deck: &[(0.0, 1.0), (0.05, 1.05), (0.6, 1.11), (1.24, 1.16), (3.9, 1.18), (4.07, 1.16)],
    crown: 0.03,
    plan: &[(0.0, 0.76), (0.25, 0.82), (3.7, 0.82), (4.07, 0.79)],
    section: &[(0.0, 0.03), (0.2, 0.0), (0.7, 0.0), (0.76, 0.012), (1.0, 0.045)],
    nose: &[(0.46, 0.06), (0.62, 0.0), (0.8, 0.0), (1.0, 0.03)],
    tail: &[(0.46, 0.06), (0.6, 0.0), (1.15, 0.03)],
    corners: [0.07, 0.05],
    arch: 0.48,
    flare: [0.13, 0.13],
    screens: [1.26, 4.0],
    roof: &[(1.66, 1.81), (1.95, 1.875), (2.8, 1.9), (3.74, 1.86)],
    roof_plan: &[(1.6, 0.6), (3.8, 0.6)],
    panes: &[
        [(1.46, 1.21), (2.36, 1.215), (2.36, 1.765), (1.74, 1.755)],
        [(2.46, 1.215), (3.66, 1.22), (3.58, 1.75), (2.46, 1.765)],
    ],
    frames: [0.045, 0.08],
    doors: &[1.3, 2.41],
    rims: Rims::Spokes(6),
    number: Some((60, 1.9, 0.86)),
    paint: SILVER,
    accent: RED,
    lamps: (0.6, 0.9),
    details: &[
        // Oblong lamps, and a black grille with a bright edge.
        plate(Part::FrontBumper, View::Front, &[(-0.38, 0.81), (0.38, 0.81), (0.4, 0.98), (-0.4, 0.98)], 0.02, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.36, 0.825), (0.36, 0.825), (0.38, 0.955), (-0.38, 0.955)], 0.03, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.036, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.35, 0.85), (0.35, 0.85), (0.35, 0.862), (-0.35, 0.862)], raise: 0.038, finish: STEEL,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.81), (0.75, 0.81), (0.74, 0.97), (0.43, 0.97)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.435, 0.825), (0.655, 0.825), (0.655, 0.955), (0.445, 0.955)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.665, 0.825), (0.74, 0.825), (0.73, 0.955), (0.665, 0.955)], 0.022, AMBER),
        // The heavy bumper of the special, with ducts, fog lamps and a shield below.
        bumper(Part::FrontBumper, View::Front, &[(0.46, 0.03), (0.5, 0.1), (0.7, 0.12), (0.77, 0.02)], 0.22, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.53), (0.3, 0.53), (0.34, 0.7), (-0.34, 0.7)], 0.125, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.53), (0.68, 0.55), (0.68, 0.7), (0.4, 0.7)], 0.125, Finish::Black),
        round(Part::FrontBumper, View::Front, (0.54, 0.625), 0.065, 0.135, Finish::HeadLamp, Finish::Black),
        slab(Part::FrontBumper, &[(-0.1, 0.5), (-0.02, 0.44), (0.5, 0.36), (0.5, 0.39), (-0.02, 0.48)], (-0.42, 0.42), Finish::Chrome),
        // The wide scoop on a bonnet of light metal.
        slab(Part::Bonnet, &[(0.42, 1.06), (0.47, 1.18), (0.84, 1.2), (1.06, 1.15)], (-0.24, 0.24), Finish::Accent),
        slab(Part::Bonnet, &[(0.413, 1.09), (0.449, 1.165), (0.47, 1.165), (0.47, 1.09)], (-0.21, 0.21), Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.66, 1.17), (0.66, 1.17), (0.68, 1.25), (-0.68, 1.25)], 0.006, Finish::Black),
        // A snorkel for the engine, bars below the doors, a filler.
        slab(Part::Shell, &[(1.3, 0.39), (2.68, 0.39), (2.68, 0.5), (1.3, 0.5)], (0.76, 0.9), Finish::Black),
        plate(Part::Shell, View::Side, &[(1.27, 0.98), (1.36, 0.98), (1.36, 1.08), (1.27, 1.08)], 0.01, Finish::Black),
        round(Part::Shell, View::Side, (3.86, 1.0), 0.05, 0.012, Finish::Black, Finish::Black),
        slab(Part::Shell, &[(1.9, 1.85), (1.93, 1.98), (2.3, 1.94), (2.4, 1.88)], (-0.2, 0.2), Finish::Accent),
        slab(Part::Shell, &[(1.893, 1.9), (1.918, 1.965), (1.94, 1.965), (1.94, 1.9)], (-0.17, 0.17), Finish::Black),
        // The tail: upright lamps, the spare wheel on the door, and pipes.
        bumper(Part::RearBumper, View::Rear, &[(0.46, 0.02), (0.5, 0.08), (0.68, 0.09), (0.73, 0.02)], 0.22, Finish::Paint),
        plate(Part::Shell, View::Rear, &[(0.57, 0.78), (0.77, 0.78), (0.76, 1.1), (0.57, 1.1)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.585, 0.89), (0.755, 0.89), (0.745, 1.085), (0.585, 1.085)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.585, 0.795), (0.755, 0.795), (0.755, 0.88), (0.585, 0.88)], 0.022, AMBER),
        drum(Part::Shell, [0.0, 1.12, 4.03], [0.0, 1.12, 4.27], 0.385, Finish::Black),
        drum(Part::Shell, [0.0, 1.12, 4.2], [0.0, 1.12, 4.28], 0.22, Finish::Accent),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.54), (0.26, 0.54), (0.26, 0.66), (-0.26, 0.66)], 0.095, PLATE),
        drum(Part::Shell, [0.55, 0.42, 3.85], [0.55, 0.42, 4.15], 0.05, Finish::Chrome),
        // Fins and a blade at the end of the roof.
        slab(Part::Wing, &[(3.5, 1.84), (3.62, 2.0), (3.96, 2.04), (3.96, 1.98), (3.86, 1.8)], (0.57, 0.605), Finish::Accent),
        slab(Part::Wing, &[(3.6, 1.95), (3.68, 1.985), (3.96, 2.01), (3.96, 1.985), (3.7, 1.955)], (-0.58, 0.58), Finish::Accent),
        // Lamps for the desert stand on a bar.
        slab(Part::LampPod, &[(-0.05, 1.04), (0.1, 1.05), (0.1, 1.08), (-0.05, 1.07)], (-0.6, 0.6), Finish::Black),
        case([0.17, 1.17, -0.05], 0.11),
        beam([0.17, 1.17, -0.05], 0.11),
        case([0.48, 1.17, -0.05], 0.11),
        beam([0.48, 1.17, -0.05], 0.11),
        (Part::Shell, Detail::Block { at: [0.8, 0.38, 1.36], size: [0.26, 0.34, 0.015], tip: 0.12, finish: Finish::Accent }),
        (Part::Shell, Detail::Block { at: [0.8, 0.38, 3.78], size: [0.26, 0.34, 0.015], tip: 0.12, finish: Finish::Accent }),
    ],
    decals: &[
        Decal { view: View::Side, outline: &[(0.0, 0.4), (4.07, 0.4), (4.07, 1.0), (3.0, 1.0), (2.5, 0.72), (0.0, 0.72)], colour: RED },
        Decal { view: View::Side, outline: &[(0.0, 0.75), (2.49, 0.75), (2.98, 1.03), (4.07, 1.03), (4.07, 1.06), (2.96, 1.06), (2.48, 0.78), (0.0, 0.78)], colour: NAVY },
        Decal { view: View::Top, outline: &[(-0.55, 0.0), (0.55, 0.0), (0.6, 1.28), (-0.6, 1.28)], colour: RED },
    ],
    // A tall upright dashboard, dials for the way in its middle, blue shells.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.056, 0.135),
        helm: Helm { radius: 0.185, thick: 0.018, rim: [0.08, 0.08, 0.085], spokes: &[180.0, 90.0, -90.0], spoke: 0.045, hub: 0.055, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.2, 0.2, 0.21],
        band: [0.27, 0.27, 0.285],
        lining: [0.5, 0.5, 0.5],
        seat: [0.05, 0.1, 0.32],
        bright: [0.65, 0.06, 0.05],
        tunnel: 0.24,
        inlays: &[
            Inlay::Dial((-0.07, 0.125), 0.032),
            Inlay::Dial((0.02, 0.125), 0.032),
            Inlay::Dial((0.11, 0.125), 0.032),
            Inlay::Screen((0.32, 0.12), (0.13, 0.05), [0.05, 0.2, 0.1]),
            Inlay::Screen((0.5, 0.12), (0.12, 0.05), [0.24, 0.14, 0.03]),
            Inlay::Knobs((0.02, 0.2), 5, 0.045),
            Inlay::Grip((0.42, 0.2), 0.28),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Peugeot 405 Turbo 16 that climbed Pikes Peak.
#[rustfmt::skip]
const PIKEBREAKER: Blueprint = Blueprint {
    long: 4.25,
    wide: 1.8,
    high: 1.29,
    axles: [0.74, 3.62],
    wheel: [0.32, 0.27],
    tuck: 0.0,
    ride: 0.18,
    deck: &[(0.0, 0.65), (0.05, 0.69), (0.6, 0.79), (1.16, 0.87), (2.6, 0.91), (3.7, 0.94), (4.15, 0.93), (4.25, 0.9)],
    crown: 0.03,
    plan: &[(0.0, 0.73), (0.3, 0.79), (2.2, 0.8), (3.1, 0.82), (3.8, 0.82), (4.25, 0.77)],
    section: &[(0.0, 0.03), (0.2, 0.0), (0.55, 0.0), (0.62, 0.014), (0.85, 0.02), (1.0, 0.055)],
    nose: &[(0.18, 0.06), (0.3, 0.0), (0.46, 0.0), (0.65, 0.07)],
    tail: &[(0.18, 0.12), (0.36, 0.0), (0.6, 0.0), (0.92, 0.05)],
    corners: [0.11, 0.07],
    arch: 0.375,
    flare: [0.08, 0.075],
    screens: [1.14, 3.66],
    roof: &[(1.8, 1.225), (2.05, 1.275), (2.5, 1.29), (3.0, 1.235)],
    roof_plan: &[(1.8, 0.55), (3.0, 0.53)],
    panes: &[
        [(1.44, 0.915), (2.3, 0.935), (2.3, 1.205), (1.87, 1.19)],
        [(2.37, 0.935), (3.14, 0.965), (2.94, 1.165), (2.37, 1.205)],
    ],
    frames: [0.04, 0.055],
    doors: &[1.2, 2.34],
    rims: Rims::Spokes(5),
    number: Some((82, 1.78, 0.57)),
    paint: [0.86, 0.56, 0.03],
    accent: NAVY,
    lamps: (0.54, 0.6),
    details: &[
        // Long slim lamps that lean in to a grille of three slats.
        plate(Part::FrontBumper, View::Front, &[(-0.31, 0.545), (0.31, 0.545), (0.28, 0.655), (-0.28, 0.655)], 0.008, Finish::Black),
        row(Part::FrontBumper, 2, [0.0, 0.042, 0.0], &Detail::Plate {
            view: View::Front, outline: &[(-0.28, 0.57), (0.28, 0.57), (0.275, 0.587), (-0.275, 0.587)], raise: 0.018, finish: Finish::Paint,
        }),
        plate(Part::FrontBumper, View::Front, &[(0.32, 0.54), (0.72, 0.545), (0.71, 0.655), (0.285, 0.66)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.335, 0.553), (0.62, 0.556), (0.615, 0.645), (0.305, 0.647)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.63, 0.556), (0.71, 0.558), (0.7, 0.643), (0.627, 0.645)], 0.022, AMBER),
        bumper(Part::FrontBumper, View::Front, &[(0.18, 0.02), (0.22, 0.05), (0.46, 0.05), (0.5, 0.01)], 0.25, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.5, 0.25), (0.5, 0.25), (0.48, 0.43), (-0.48, 0.43)], 0.055, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.56, 0.27), (0.7, 0.27), (0.7, 0.42), (0.56, 0.42)], 0.055, Finish::Black),
        // The front wing: a wide floor and two blades between tall sides.
        slab(Part::FrontBumper, &[(-0.4, 0.15), (0.28, 0.15), (0.28, 0.175), (-0.4, 0.175)], (-0.88, 0.88), Finish::Black),
        slab(Part::FrontBumper, &[(-0.38, 0.3), (-0.12, 0.35), (0.02, 0.43), (0.02, 0.405), (-0.12, 0.325)], (-0.88, 0.88), Finish::Accent),
        slab(Part::FrontBumper, &[(-0.42, 0.14), (0.3, 0.14), (0.3, 0.46), (0.0, 0.5), (-0.42, 0.36)], (0.87, 0.895), Finish::Paint),
        // The outlet of the cooler takes most of the bonnet.
        plate(Part::Bonnet, View::Top, &[(-0.46, 0.34), (0.46, 0.34), (0.52, 0.78), (-0.52, 0.78)], 0.008, Finish::Black),
        row(Part::Bonnet, 3, [0.0, 0.12, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(-0.48, 0.43), (0.48, 0.43), (0.48, 0.47), (-0.48, 0.47)], raise: 0.022, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.64, 1.07), (0.64, 1.07), (0.67, 1.13), (-0.67, 1.13)], 0.005, Finish::Black),
        // Air for the engine: over the roof, and through the sides.
        slab(Part::Shell, &[(2.5, 1.26), (2.52, 1.4), (3.0, 1.33), (3.3, 1.13)], (-0.2, 0.2), Finish::Paint),
        slab(Part::Shell, &[(2.493, 1.3), (2.512, 1.385), (2.54, 1.385), (2.54, 1.3)], (-0.17, 0.17), Finish::Black),
        slab(Part::Shell, &[(2.64, 0.95), (3.12, 0.97), (3.04, 1.12), (2.68, 1.16)], (0.6, 0.79), Finish::Paint),
        slab(Part::Shell, &[(2.632, 0.965), (2.67, 0.965), (2.7, 1.14), (2.67, 1.14)], (0.62, 0.77), Finish::Black),
        plate(Part::Shell, View::Side, &[(2.66, 0.36), (3.0, 0.36), (3.06, 0.56), (2.66, 0.56)], 0.012, Finish::Black),
        slab(Part::Shell, &[(1.16, 0.15), (3.18, 0.15), (3.18, 0.24), (1.16, 0.24)], (0.74, 0.87), Finish::Accent),
        // The tail, open below.
        plate(Part::Shell, View::Rear, &[(-0.75, 0.62), (0.75, 0.62), (0.73, 0.79), (-0.73, 0.79)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.36, 0.635), (0.73, 0.635), (0.715, 0.775), (0.36, 0.775)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.6, 0.635), (0.73, 0.635), (0.725, 0.69), (0.6, 0.69)], 0.028, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.645), (0.26, 0.645), (0.26, 0.765), (-0.26, 0.765)], 0.02, PLATE),
        plate(Part::RearBumper, View::Rear, &[(-0.66, 0.24), (0.66, 0.24), (0.68, 0.52), (-0.68, 0.52)], 0.02, Finish::Black),
        slab(Part::RearBumper, &[(3.96, 0.14), (4.42, 0.26), (4.42, 0.28), (3.96, 0.18)], (-0.62, 0.62), STEEL),
        drum(Part::Shell, [0.14, 0.4, 3.9], [0.14, 0.4, 4.34], 0.055, Finish::Chrome),
        // The rear wing: two broad planes far behind the tail.
        slab(Part::Wing, &[(3.86, 1.3), (4.1, 1.33), (4.6, 1.5), (4.6, 1.47), (4.14, 1.29)], (-0.86, 0.86), Finish::Paint),
        slab(Part::Wing, &[(4.1, 1.03), (4.3, 1.05), (4.62, 1.17), (4.62, 1.145), (4.32, 1.02)], (-0.86, 0.86), Finish::Accent),
        slab(Part::Wing, &[(3.84, 1.12), (4.12, 0.94), (4.66, 0.98), (4.66, 1.54), (4.5, 1.54), (3.84, 1.35)], (0.86, 0.89), Finish::Paint),
        slab(Part::Wing, &[(3.88, 0.9), (4.16, 0.9), (4.4, 1.4), (4.14, 1.32)], (0.36, 0.39), Finish::Black),
    ],
    decals: &[
        // A white flash between dark ones, from the nose to the tail.
        Decal { view: View::Side, outline: &[(0.0, 0.2), (4.25, 0.2), (4.25, 0.44), (0.0, 0.32)], colour: NAVY },
        Decal { view: View::Side, outline: &[(0.0, 0.34), (4.25, 0.47), (4.25, 0.52), (0.0, 0.38)], colour: WHITE },
        Decal { view: View::Top, outline: &[(-0.16, 1.7), (0.16, 1.7), (0.2, 3.1), (-0.2, 3.1)], colour: NAVY },
    ],
    // Next to nothing: a box of dials on bare metal, and a small wheel.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.054, 0.13),
        helm: Helm { radius: 0.165, thick: 0.021, rim: [0.13, 0.12, 0.11], spokes: &[180.0, 90.0, -90.0], spoke: 0.03, hub: 0.04, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.045, 0.045, 0.05],
        band: [0.42, 0.42, 0.43],
        lining: [0.6, 0.42, 0.06],
        seat: [0.05, 0.05, 0.06],
        bright: [0.7, 0.45, 0.04],
        thin: true,
        tunnel: 0.05,
        inlays: &[
            Inlay::Dial((-0.13, 0.115), 0.03),
            Inlay::Dial((-0.05, 0.115), 0.03),
            Inlay::Knobs((0.1, 0.115), 4, 0.04),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};
