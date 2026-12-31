//! Muscle cars and classics: more engine than brakes. And an airport's pod.

mod pod;

use super::*;
use crate::blueprint::{Cowl, Helm, Inlay, Inside, Lever, Line, Seats};

#[rustfmt::skip]
pub(super) const CARS: [Car; 11] = [
    // After the Dodge Charger R/T of 1969, a little shorter to fit its wheels.
    Car {
        id: "muscle", name: "Muscle car", class: Class::Muscle,
        make: Make::Tuned(&MUSCLE_CAR, CarSpec::muscle_coupe, EngineVoice::EIGHT),
    },
    // After the Ford Mustang Boss 429 of 1969.
    built("thunderhead", "Thunderhead", Class::Muscle, &THUNDERHEAD,
        Drive { mass: 1590.0, horsepower: 500.0, redline: 6200.0, grip: 1.4, slip: 2.6, top: 245.0, ..MUSCLE_DRIVE }),
    // After the Chevrolet Chevelle SS of 1970.
    built("copperline", "Copperline", Class::Muscle, &COPPERLINE,
        Drive { mass: 1690.0, horsepower: 450.0, redline: 6000.0, grip: 1.36, slip: 2.1, top: 230.0, ..MUSCLE_DRIVE }),
    // After the Plymouth Barracuda of 1970.
    built("brawler", "Brawler", Class::Muscle, &BRAWLER,
        Drive { mass: 1650.0, horsepower: 540.0, redline: 6400.0, pull: Pull::Even, grip: 1.5, downforce: 0.6, brakes: 15.4, stiff: 1.05, slip: 2.3, top: 260.0, ..MUSCLE_DRIVE }),
    // After the Pontiac Firebird Trans Am of 1977.
    built("sundown", "Sundown", Class::Muscle, &SUNDOWN,
        Drive { mass: 1650.0, horsepower: 340.0, redline: 5200.0, grip: 1.38, stiff: 0.85, slip: 2.0, brakes: 12.8, top: 215.0, ..MUSCLE_DRIVE }),
    // After the Cadillac Eldorado of 1959.
    built("marquise", "Marquise", Class::Muscle, &MARQUISE,
        Drive { mass: 2200.0, horsepower: 345.0, redline: 4800.0, stiff: 0.8, slip: 1.8, brakes: 12.2, top: 200.0, ..MUSCLE_DRIVE }),
    // After the MG B.
    built("penny", "Penny Roadster", Class::Muscle, &PENNY,
        Drive { mass: 940.0, horsepower: 128.0, redline: 6200.0, grip: 1.33, top: 180.0, ..CLASSIC_DRIVE }),
    // After the first Jaguar E-Type.
    built("duchess", "Duchess", Class::Muscle, &DUCHESS,
        Drive { mass: 1230.0, horsepower: 295.0, redline: 6000.0, grip: 1.38, brakes: 13.4, drag: 0.52, top: 245.0, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    // After the Datsun 240Z.
    built("cinder", "Cinder", Class::Muscle, &CINDER,
        Drive { mass: 1045.0, horsepower: 240.0, redline: 7000.0, grip: 1.42, downforce: 0.3, brakes: 13.8, slip: 2.2, stiff: 1.0, top: 220.0, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    // After the Volkswagen Beetle of the 1960s.
    built("bluebell", "Bluebell", Class::Muscle, &BLUEBELL,
        Drive { mass: 820.0, horsepower: 112.0, redline: 5400.0, grip: 1.32, top: 165.0, ..CLASSIC_DRIVE }),
    built("pod", "Shuttle pod", Class::Muscle, &pod::POD,
        Drive { mass: 850.0, horsepower: 105.0, redline: 8000.0, pull: Pull::Low, front: 0.0, grip: 1.36, stiff: 1.1, slip: 1.2, brakes: 13.4, drag: 0.8, top: 135.0, voice: EngineVoice::ELECTRIC, ..CLASSIC_DRIVE }),
];

// Short ways to write the details, or each car would fill many pages.

/// A box as an outline: from, to, low, high.
macro_rules! rect {
    ($from:expr, $to:expr, $low:expr, $high:expr) => {
        &[($from, $low), ($to, $low), ($to, $high), ($from, $high)]
    };
}

const PLATE_WHITE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const AMBER: Finish = Finish::Plain([0.8, 0.35, 0.04]);
const DARK_GREY: Finish = Finish::Plain([0.13, 0.13, 0.14]);
const MID_GREY: Finish = Finish::Plain([0.3, 0.3, 0.31]);

const fn plate(view: View, outline: Line, raise: f32, finish: Finish) -> Detail {
    Detail::Plate {
        view,
        outline,
        raise,
        finish,
    }
}

/// A plate on the nose.
const fn front(outline: Line, raise: f32, finish: Finish) -> (Part, Detail) {
    (
        Part::FrontBumper,
        plate(View::Front, outline, raise, finish),
    )
}

/// A plate on the tail.
const fn rear(outline: Line, raise: f32, finish: Finish) -> (Part, Detail) {
    (Part::Shell, plate(View::Rear, outline, raise, finish))
}

/// A plate on both sides.
const fn side(outline: Line, raise: f32, finish: Finish) -> (Part, Detail) {
    (Part::Shell, plate(View::Side, outline, raise, finish))
}

/// A plate that lies on the bonnet.
const fn hood(outline: Line, raise: f32, finish: Finish) -> (Part, Detail) {
    (Part::Bonnet, plate(View::Top, outline, raise, finish))
}

/// A plate that lies on the roof or on the lid of the boot.
const fn lid(outline: Line, raise: f32, finish: Finish) -> (Part, Detail) {
    (Part::Shell, plate(View::Top, outline, raise, finish))
}

const fn row(part: Part, count: u8, step: [f32; 3], of: &'static Detail) -> (Part, Detail) {
    (part, Detail::Row { count, step, of })
}

/// A round head lamp, or another lamp at the front.
const fn lamp(at: (f32, f32), radius: f32, raise: f32, turned: f32, rim: Finish) -> (Part, Detail) {
    let detail = Detail::Round {
        view: View::Front,
        at,
        radius,
        raise,
        turned,
        finish: Finish::HeadLamp,
        rim,
    };
    (Part::FrontBumper, detail)
}

const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> (Part, Detail) {
    let detail = Detail::Slab {
        outline,
        across,
        finish,
    };
    (part, detail)
}

const fn drum(
    part: Part,
    from: [f32; 3],
    to: [f32; 3],
    radius: f32,
    finish: Finish,
) -> (Part, Detail) {
    let detail = Detail::Drum {
        from,
        to,
        radius,
        finish,
    };
    (part, detail)
}

const fn front_bumper(profile: Line, wrap: f32, finish: Finish) -> (Part, Detail) {
    let detail = Detail::Bumper {
        view: View::Front,
        profile,
        wrap,
        finish,
    };
    (Part::FrontBumper, detail)
}

const fn rear_bumper(profile: Line, wrap: f32, finish: Finish) -> (Part, Detail) {
    let detail = Detail::Bumper {
        view: View::Rear,
        profile,
        wrap,
        finish,
    };
    (Part::RearBumper, detail)
}

/// A stripe or a field of colour.
const fn paint(view: View, outline: Line, colour: [f32; 3]) -> Decal {
    Decal {
        view,
        outline,
        colour,
    }
}

#[rustfmt::skip]
const MUSCLE_CAR: Blueprint = Blueprint {
    long: 4.9,
    wide: 1.86,
    high: 1.33,
    axles: [0.9, 3.68],
    wheel: [0.34, 0.23],
    tuck: 0.015,
    ride: 0.24,
    deck: &[(0.0, 0.79), (0.12, 0.82), (0.9, 0.885), (1.5, 0.93), (3.6, 0.93), (4.6, 0.94), (4.9, 0.92)],
    haunch: &[(0.0, 0.0), (0.3, 0.015), (1.0, 0.02), (1.7, -0.01), (2.6, -0.01), (3.3, 0.045), (3.9, 0.045), (4.9, 0.0)],
    crown: 0.025,
    plan: &[(0.0, 0.87), (0.3, 0.9), (1.0, 0.92), (1.9, 0.885), (2.6, 0.885), (3.5, 0.93), (4.2, 0.91), (4.9, 0.84)],
    section: &[(0.0, 0.09), (0.25, 0.04), (0.6, 0.0), (0.82, 0.01), (1.0, 0.05)],
    nose: &[(0.24, 0.16), (0.4, 0.04), (0.5, 0.02), (0.78, 0.0)],
    tail: &[(0.24, 0.2), (0.42, 0.06), (0.6, 0.02), (0.88, 0.0)],
    corners: [0.05, 0.06],
    arch: 0.385,
    flare: [0.012, 0.012],
    screens: [1.52, 4.06],
    roof: &[(2.12, 1.28), (2.5, 1.325), (2.85, 1.33), (3.1, 1.295)],
    roof_plan: &[(2.0, 0.6), (3.1, 0.57)],
    waist: &[(1.4, 0.8), (3.0, 0.79), (4.06, 0.7)],
    panes: &[
        [(1.88, 0.955), (2.76, 0.955), (2.78, 1.25), (2.22, 1.235)],
        [(2.81, 0.955), (3.14, 0.96), (2.98, 1.21), (2.83, 1.245)],
    ],
    frames: [0.035, 0.1],
    doors: &[1.56, 2.85],
    rims: Rims::Spokes(5),
    classic: true,
    paint: [0.8, 0.24, 0.02],
    accent: BLACK,
    lamps: (0.62, 0.64),
    details: &[
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.495, 1.530, 0.870, 0.940), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.495, 1.530, 0.870, 0.950), (-0.36, 0.36), Finish::Black),
        // One wide black mouth in a bright frame, with the lamps behind doors.
        front(rect!(-0.85, 0.85, 0.5, 0.765), 0.008, Finish::Chrome),
        front(rect!(-0.83, 0.83, 0.52, 0.745), 0.016, Finish::Black),
        row(Part::FrontBumper, 4, [0.0, 0.045, 0.0], &Detail::Block { at: [0.0, 0.56, -0.012], size: [0.86, 0.008, 0.03], tip: 0.0, finish: MID_GREY }),
        row(Part::FrontBumper, 4, [0.0, 0.045, 0.0], &Detail::Block { at: [0.64, 0.56, 0.0], size: [0.32, 0.008, 0.03], tip: 0.0, finish: MID_GREY }),
        front(rect!(0.445, 0.455, 0.53, 0.735), 0.024, MID_GREY),
        front(rect!(-0.035, 0.035, 0.52, 0.745), 0.03, Finish::Chrome),
        front(rect!(-0.022, 0.022, 0.535, 0.73), 0.036, Finish::Black),
        front_bumper(&[(0.385, 0.01), (0.4, 0.06), (0.485, 0.065), (0.5, 0.015)], 0.3, Finish::Chrome),
        lamp((0.56, 0.335), 0.05, 0.02, 0.0, Finish::Chrome),
        front(rect!(-0.4, 0.4, 0.29, 0.365), 0.01, Finish::Black),
        // Two dents in the bonnet, and two in each door.
        hood(&[(0.2, 0.95), (0.42, 0.95), (0.4, 1.3), (0.24, 1.3)], 0.008, Finish::Black),
        lid(rect!(-0.74, 0.74, 1.46, 1.52), 0.006, Finish::Black),
        side(&[(1.66, 0.6), (1.98, 0.62), (1.98, 0.655), (1.66, 0.68)], 0.004, DARK_GREY),
        side(&[(2.02, 0.62), (2.34, 0.63), (2.34, 0.65), (2.02, 0.665)], 0.004, DARK_GREY),
        slab(Part::Shell, rect!(1.32, 3.27, 0.225, 0.26), (0.7, 0.84), Finish::Chrome),
        // The rear window lies deep between the roof's sides, which run on past
        // it. What is behind it lies in their shadow.
        slab(Part::Shell, &[(3.58, 1.1), (4.0, 0.956), (4.0, 0.94), (3.58, 1.084)], (-0.53, 0.53), Finish::Plain([0.3, 0.085, 0.01])),
        // The fuel cap, on the left only.
        drum(Part::Shell, [-0.8, 0.94, 3.95], [-0.805, 0.985, 3.95], 0.065, Finish::Chrome),
        // A black tail with two long lamps.
        rear(rect!(-0.8, 0.8, 0.62, 0.86), 0.008, Finish::Chrome),
        rear(rect!(-0.785, 0.785, 0.635, 0.845), 0.015, Finish::Black),
        rear(rect!(0.16, 0.74, 0.68, 0.8), 0.022, MID_GREY),
        rear(rect!(0.175, 0.725, 0.695, 0.785), 0.028, Finish::TailLamp),
        rear_bumper(&[(0.45, 0.01), (0.47, 0.06), (0.575, 0.065), (0.59, 0.015)], 0.3, Finish::Chrome),
        rear(rect!(-0.2, 0.2, 0.32, 0.43), 0.03, PLATE_WHITE),
        drum(Part::Shell, [0.56, 0.25, 4.5], [0.56, 0.25, 4.92], 0.036, Finish::Chrome),
        drum(Part::Shell, [0.65, 0.25, 4.5], [0.65, 0.25, 4.92], 0.036, Finish::Chrome),
    ],
    decals: &[
        // A band around the tail.
        paint(View::Side, rect!(4.2, 4.48, 0.0, 1.0), BLACK),
        paint(View::Side, rect!(4.13, 4.16, 0.0, 1.0), BLACK),
        paint(View::Side, rect!(4.52, 4.55, 0.0, 1.0), BLACK),
        paint(View::Top, rect!(-1.0, 1.0, 4.2, 4.48), BLACK),
        paint(View::Top, rect!(-1.0, 1.0, 4.13, 4.16), BLACK),
        paint(View::Top, rect!(-1.0, 1.0, 4.52, 4.55), BLACK),
    ],
    // Black and tan, with a flat board of dials and a line of wood.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.058, 0.13),
        helm: Helm { radius: 0.195, thick: 0.012, rim: [0.36, 0.17, 0.06], spokes: &[180.0, 90.0, -90.0], spoke: 0.024, hub: 0.05, square: false },
        seats: Seats::Low,
        lever: Lever::Automatic,
        dash: [0.15, 0.15, 0.16],
        band: [0.09, 0.09, 0.095],
        lining: [0.2, 0.2, 0.2],
        seat: [0.42, 0.22, 0.1],
        leather: true,
        bright: [0.6, 0.6, 0.62],
        thin: false,
        tunnel: 0.2,
        inlays: &[
            Inlay::Dial((-0.1, 0.125), 0.032),
            Inlay::Dial((-0.1, 0.2), 0.032),
            Inlay::Plate((0.05, 0.115), (0.18, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.05, 0.175), 4, 0.045),
            Inlay::Plate((0.4, 0.115), (0.42, 0.03), [0.4, 0.2, 0.08]),
            Inlay::Plate((0.4, 0.19), (0.4, 0.075), [0.12, 0.12, 0.125]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const THUNDERHEAD: Blueprint = Blueprint {
    long: 4.76,
    wide: 1.84,
    high: 1.29,
    axles: [0.96, 3.7],
    wheel: [0.335, 0.23],
    tuck: 0.02,
    ride: 0.22,
    deck: &[(0.0, 0.76), (0.12, 0.79), (0.9, 0.86), (1.58, 0.92), (3.5, 0.93), (4.2, 0.93), (4.62, 0.93), (4.76, 0.95)],
    haunch: &[(0.0, 0.0), (0.3, 0.02), (1.0, 0.02), (1.7, -0.01), (2.7, -0.01), (3.3, 0.04), (3.9, 0.03), (4.6, 0.0)],
    crown: 0.025,
    plan: &[(0.0, 0.82), (0.4, 0.88), (1.0, 0.905), (1.9, 0.88), (2.7, 0.88), (3.5, 0.92), (4.2, 0.9), (4.76, 0.83)],
    section: &[(0.0, 0.08), (0.25, 0.03), (0.55, 0.0), (0.8, 0.015), (1.0, 0.055)],
    nose: &[(0.22, 0.22), (0.4, 0.12), (0.5, 0.09), (0.76, 0.0)],
    tail: &[(0.22, 0.2), (0.42, 0.05), (0.55, 0.04), (0.9, 0.02), (0.95, 0.0)],
    corners: [0.1, 0.06],
    arch: 0.385,
    flare: [0.018, 0.018],
    screens: [1.58, 4.12],
    roof: &[(2.2, 1.24), (2.5, 1.28), (2.8, 1.29), (3.1, 1.255), (3.2, 1.235)],
    roof_plan: &[(2.0, 0.58), (2.8, 0.57), (3.2, 0.53)],
    waist: &[(1.5, 0.79), (3.0, 0.77), (4.1, 0.66)],
    panes: &[
        [(1.94, 0.945), (2.72, 0.945), (2.74, 1.21), (2.28, 1.195)],
        [(2.79, 0.945), (3.32, 0.96), (3.1, 1.17), (2.8, 1.21)],
    ],
    frames: [0.035, 0.06],
    doors: &[1.62, 2.78],
    rims: Rims::Spokes(5),
    classic: true,
    paint: [0.22, 0.015, 0.03],
    accent: BLACK,
    lamps: (0.72, 0.64),
    details: &[
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.555, 1.590, 0.860, 0.930), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.555, 1.590, 0.860, 0.940), (-0.36, 0.36), Finish::Black),
        // The mouth holds the inner lamps; the outer ones stand in the wings.
        front(rect!(-0.61, 0.61, 0.51, 0.725), 0.008, Finish::Chrome),
        front(rect!(-0.6, 0.6, 0.52, 0.715), 0.015, Finish::Black),
        row(Part::FrontBumper, 4, [0.0, 0.04, 0.0], &plate(View::Front, rect!(-0.38, 0.38, 0.555, 0.562), 0.02, MID_GREY)),
        lamp((0.5, 0.62), 0.07, 0.03, 0.0, Finish::Chrome),
        front(rect!(0.64, 0.8, 0.54, 0.705), 0.01, Finish::Black),
        lamp((0.72, 0.62), 0.078, 0.03, 0.0, Finish::Chrome),
        front_bumper(&[(0.415, 0.01), (0.43, 0.055), (0.495, 0.06), (0.51, 0.015)], 0.3, Finish::Chrome),
        front(rect!(-0.5, 0.5, 0.28, 0.38), 0.01, Finish::Black),
        front(rect!(0.56, 0.74, 0.33, 0.38), 0.015, AMBER),
        slab(Part::FrontBumper, &[(0.12, 0.17), (0.3, 0.24), (0.42, 0.24), (0.18, 0.15)], (-0.72, 0.72), Finish::Black),
        // The scoop that feeds the great engine.
        slab(Part::Bonnet, &[(0.62, 0.86), (0.6, 0.96), (0.75, 0.975), (1.42, 0.945), (1.42, 0.9)], (-0.33, 0.33), Finish::Paint),
        slab(Part::Bonnet, rect!(0.59, 0.7, 0.885, 0.948), (-0.29, 0.29), Finish::Black),
        lid(rect!(-0.74, 0.74, 1.51, 1.58), 0.006, Finish::Black),
        // The scoop on the hip, and the sills.
        slab(Part::Shell, &[(2.94, 0.8), (2.94, 0.89), (3.2, 0.87), (3.2, 0.82)], (0.8, 0.905), Finish::Paint),
        slab(Part::Shell, rect!(2.93, 2.96, 0.812, 0.878), (0.8, 0.897), Finish::Black),
        slab(Part::Shell, rect!(1.37, 3.29, 0.205, 0.24), (0.7, 0.83), Finish::Black),
        // Three upright lamps on each side of the tail.
        rear(rect!(-0.78, 0.78, 0.6, 0.86), 0.008, Finish::Black),
        row(Part::Shell, 3, [0.115, 0.0, 0.0], &plate(View::Rear, rect!(0.42, 0.51, 0.625, 0.835), 0.016, Finish::Chrome)),
        row(Part::Shell, 3, [0.115, 0.0, 0.0], &plate(View::Rear, rect!(0.432, 0.498, 0.637, 0.823), 0.026, Finish::TailLamp)),
        drum(Part::Shell, [0.0, 0.73, 4.7], [0.0, 0.73, 4.79], 0.07, Finish::Chrome),
        rear_bumper(&[(0.45, 0.01), (0.465, 0.06), (0.555, 0.065), (0.57, 0.015)], 0.3, Finish::Chrome),
        rear(rect!(-0.2, 0.2, 0.31, 0.42), 0.03, PLATE_WHITE),
        drum(Part::Shell, [0.52, 0.24, 4.4], [0.52, 0.24, 4.78], 0.036, Finish::Chrome),
        drum(Part::Shell, [0.61, 0.24, 4.4], [0.61, 0.24, 4.78], 0.036, Finish::Chrome),
        // A lip across the tail.
        slab(Part::Wing, &[(4.5, 0.94), (4.68, 0.98), (4.77, 0.99), (4.75, 0.94)], (-0.74, 0.74), Finish::Paint),
    ],
    // Two deep coves in black, with wood across the passenger's side.
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.06, 0.15),
        helm: Helm { radius: 0.19, thick: 0.014, rim: [0.07, 0.07, 0.075], spokes: &[180.0, 80.0, -80.0], spoke: 0.034, hub: 0.055, square: false },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.12, 0.12, 0.13],
        band: [0.33, 0.17, 0.08],
        lining: [0.16, 0.16, 0.165],
        seat: [0.17, 0.17, 0.18],
        leather: true,
        bright: [0.75, 0.75, 0.76],
        thin: false,
        tunnel: 0.17,
        inlays: &[
            Inlay::Vent((0.0, 0.11), (0.16, 0.04)),
            Inlay::Plate((0.0, 0.18), (0.16, 0.06), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.0, 0.23), 3, 0.045),
            Inlay::Dial((0.38, 0.155), 0.05),
            Inlay::Plate((0.38, 0.225), (0.4, 0.025), [0.6, 0.6, 0.61]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const COPPERLINE: Blueprint = Blueprint {
    long: 4.8,
    wide: 1.9,
    high: 1.34,
    axles: [0.93, 3.77],
    wheel: [0.34, 0.225],
    tuck: 0.03,
    ride: 0.24,
    deck: &[(0.0, 0.8), (0.1, 0.83), (0.9, 0.9), (1.62, 0.95), (3.7, 0.95), (4.6, 0.93), (4.8, 0.89)],
    haunch: &[(0.0, 0.0), (0.3, 0.01), (1.0, 0.01), (1.7, -0.015), (2.8, -0.015), (3.4, 0.03), (4.0, 0.03), (4.8, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.87), (0.3, 0.9), (1.0, 0.93), (1.9, 0.905), (2.8, 0.905), (3.6, 0.945), (4.3, 0.92), (4.8, 0.86)],
    section: &[(0.0, 0.09), (0.25, 0.04), (0.55, 0.0), (0.78, 0.01), (0.9, 0.035), (1.0, 0.07)],
    nose: &[(0.24, 0.18), (0.36, 0.05), (0.55, 0.0), (0.72, 0.0), (0.82, 0.03)],
    tail: &[(0.24, 0.2), (0.4, 0.03), (0.6, 0.0), (0.88, 0.05)],
    corners: [0.08, 0.13],
    arch: 0.39,
    flare: [0.022, 0.022],
    screens: [1.62, 3.82],
    roof: &[(2.22, 1.29), (2.6, 1.335), (2.95, 1.34), (3.2, 1.31)],
    roof_plan: &[(2.0, 0.61), (3.2, 0.57)],
    waist: &[(1.5, 0.81), (3.0, 0.8), (3.8, 0.72)],
    panes: &[
        [(1.98, 0.975), (2.84, 0.975), (2.86, 1.26), (2.31, 1.245)],
        [(2.9, 0.975), (3.25, 0.98), (3.1, 1.225), (2.91, 1.255)],
    ],
    frames: [0.035, 0.06],
    doors: &[1.66, 2.94],
    rims: Rims::Spokes(5),
    classic: true,
    paint: [0.02, 0.09, 0.3],
    accent: WHITE,
    lamps: (0.65, 0.68),
    details: &[
        // Closes a gap behind the rear window.
        slab(Part::Shell, rect!(3.800, 3.840, 0.848, 0.966), (-0.5, 0.5), Finish::Paint),
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.595, 1.630, 0.890, 0.962), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.595, 1.630, 0.890, 0.973), (-0.36, 0.36), Finish::Black),
        // Two lamps on each side of a black grille with a bar across.
        front(rect!(-0.84, 0.84, 0.575, 0.785), 0.006, Finish::Chrome),
        front(rect!(-0.42, 0.42, 0.59, 0.77), 0.014, Finish::Black),
        front(rect!(-0.42, 0.42, 0.67, 0.69), 0.024, Finish::Chrome),
        row(Part::FrontBumper, 2, [0.0, 0.1, 0.0], &plate(View::Front, rect!(-0.41, 0.41, 0.63, 0.636), 0.02, MID_GREY)),
        front(rect!(-0.08, 0.08, 0.65, 0.71), 0.028, Finish::Black),
        front(rect!(0.44, 0.62, 0.59, 0.77), 0.014, DARK_GREY),
        front(rect!(0.64, 0.82, 0.59, 0.77), 0.014, DARK_GREY),
        lamp((0.53, 0.68), 0.073, 0.03, 0.0, Finish::Chrome),
        lamp((0.73, 0.68), 0.073, 0.03, 0.0, Finish::Chrome),
        front_bumper(&[(0.38, 0.01), (0.4, 0.06), (0.54, 0.07), (0.56, 0.015)], 0.32, Finish::Chrome),
        front(rect!(0.48, 0.76, 0.435, 0.495), 0.075, AMBER),
        front(rect!(-0.34, 0.34, 0.42, 0.49), 0.075, Finish::Black),
        front(rect!(-0.6, 0.6, 0.28, 0.35), 0.01, Finish::Black),
        // The bonnet is raised towards the screen, and breathes there.
        slab(Part::Bonnet, &[(0.6, 0.87), (0.75, 0.93), (1.5, 0.995), (1.52, 0.94)], (-0.36, 0.36), Finish::Paint),
        slab(Part::Bonnet, &[(0.62, 0.88), (0.75, 0.934), (1.5, 0.999), (1.5, 0.95)], (0.1, 0.33), Finish::Accent),
        lid(rect!(-0.76, 0.76, 1.55, 1.62), 0.006, Finish::Black),
        slab(Part::Shell, rect!(1.36, 3.34, 0.225, 0.255), (0.7, 0.85), Finish::Chrome),
        // The tail lamps are let into the bumper.
        rear_bumper(&[(0.42, 0.01), (0.44, 0.06), (0.635, 0.065), (0.655, 0.015)], 0.27, Finish::Chrome),
        (Part::RearBumper, plate(View::Rear, rect!(0.42, 0.78, 0.47, 0.6), 0.075, Finish::Black)),
        (Part::RearBumper, plate(View::Rear, rect!(0.435, 0.765, 0.485, 0.585), 0.085, Finish::TailLamp)),
        (Part::RearBumper, plate(View::Rear, rect!(-0.34, 0.34, 0.47, 0.6), 0.075, Finish::Black)),
        rear(rect!(-0.2, 0.2, 0.3, 0.41), 0.03, PLATE_WHITE),
        drum(Part::Shell, [0.6, 0.25, 4.4], [0.6, 0.25, 4.82], 0.042, Finish::Chrome),
    ],
    decals: &[
        // Two wide stripes over the bonnet and the boot.
        paint(View::Top, rect!(0.1, 0.33, 0.05, 1.7), WHITE),
        paint(View::Top, rect!(0.36, 0.375, 0.05, 1.7), WHITE),
        paint(View::Top, rect!(0.1, 0.33, 3.8, 4.78), WHITE),
        paint(View::Top, rect!(0.36, 0.375, 3.8, 4.78), WHITE),
    ],
    // All blue, with round dials let into a black board.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.06, 0.145),
        helm: Helm { radius: 0.19, thick: 0.013, rim: [0.03, 0.06, 0.14], spokes: &[180.0, 90.0, -90.0], spoke: 0.04, hub: 0.055, square: false },
        seats: Seats::Low,
        lever: Lever::Automatic,
        dash: [0.04, 0.09, 0.2],
        band: [0.06, 0.06, 0.065],
        lining: [0.14, 0.2, 0.32],
        seat: [0.06, 0.14, 0.32],
        leather: true,
        bright: [0.7, 0.7, 0.72],
        thin: false,
        tunnel: 0.18,
        inlays: &[
            Inlay::Dial((-0.13, 0.13), 0.03),
            Inlay::Dial((-0.13, 0.2), 0.03),
            Inlay::RoundVent((0.62, 0.13), 0.034),
            Inlay::RoundVent((-0.62, 0.13), 0.034),
            Inlay::Screen((0.04, 0.14), (0.16, 0.035), [0.12, 0.14, 0.13]),
            Inlay::Knobs((0.04, 0.21), 4, 0.05),
            Inlay::Plate((0.38, 0.19), (0.38, 0.085), [0.05, 0.11, 0.25]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const BRAWLER: Blueprint = Blueprint {
    long: 4.74,
    wide: 1.9,
    high: 1.29,
    axles: [0.92, 3.66],
    wheel: [0.34, 0.25],
    tuck: 0.015,
    ride: 0.22,
    deck: &[(0.0, 0.76), (0.12, 0.79), (0.9, 0.86), (1.7, 0.92), (3.5, 0.92), (4.55, 0.92), (4.74, 0.89)],
    haunch: &[(0.0, 0.0), (0.3, 0.02), (1.0, 0.03), (1.8, -0.01), (2.5, -0.01), (3.1, 0.055), (3.7, 0.06), (4.74, 0.01)],
    crown: 0.025,
    plan: &[(0.0, 0.84), (0.35, 0.9), (1.0, 0.93), (1.9, 0.9), (2.5, 0.9), (3.4, 0.95), (4.1, 0.94), (4.74, 0.87)],
    section: &[(0.0, 0.1), (0.25, 0.04), (0.6, 0.0), (0.82, 0.015), (1.0, 0.06)],
    nose: &[(0.22, 0.2), (0.38, 0.07), (0.5, 0.05), (0.76, 0.0)],
    tail: &[(0.22, 0.22), (0.42, 0.05), (0.6, 0.0), (0.88, 0.03)],
    corners: [0.1, 0.07],
    arch: 0.39,
    flare: [0.015, 0.015],
    screens: [1.7, 3.66],
    roof: &[(2.3, 1.235), (2.6, 1.28), (2.88, 1.29), (3.1, 1.26)],
    roof_plan: &[(2.0, 0.59), (3.1, 0.55)],
    waist: &[(1.6, 0.8), (3.0, 0.78), (3.7, 0.7)],
    panes: &[
        [(2.05, 0.945), (2.8, 0.945), (2.8, 1.21), (2.38, 1.195)],
        [(2.84, 0.945), (3.14, 0.95), (3.0, 1.18), (2.84, 1.205)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.74, 2.88],
    rims: Rims::Spokes(5),
    classic: true,
    paint: [0.3, 0.6, 0.05],
    accent: BLACK,
    lamps: (0.66, 0.635),
    details: &[
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.675, 1.710, 0.860, 0.930), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.675, 1.710, 0.860, 0.940), (-0.36, 0.36), Finish::Black),
        // One lamp on each side in its own deep frame, and a split grille.
        front(rect!(-0.82, 0.82, 0.52, 0.735), 0.008, Finish::Black),
        front(rect!(0.05, 0.5, 0.54, 0.715), 0.014, MID_GREY),
        front(rect!(0.06, 0.49, 0.55, 0.705), 0.02, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.04, 0.0], &plate(View::Front, rect!(0.07, 0.48, 0.583, 0.59), 0.026, MID_GREY)),
        front(&[(-0.04, 0.52), (0.04, 0.52), (0.055, 0.735), (-0.055, 0.735)], 0.04, Finish::Paint),
        front(rect!(0.515, 0.54, 0.52, 0.735), 0.03, Finish::Paint),
        lamp((0.66, 0.63), 0.085, 0.03, 0.0, Finish::Chrome),
        front_bumper(&[(0.41, 0.01), (0.425, 0.06), (0.5, 0.065), (0.515, 0.015)], 0.3, Finish::Chrome),
        front(rect!(-0.55, 0.55, 0.26, 0.37), 0.01, Finish::Black),
        lamp((0.42, 0.315), 0.055, 0.03, 0.0, Finish::Black),
        front(rect!(0.62, 0.78, 0.31, 0.36), 0.012, AMBER),
        // The scoop sits on the engine and shakes with it.
        slab(Part::Bonnet, &[(0.92, 0.87), (0.9, 0.99), (0.98, 1.02), (1.3, 1.0), (1.46, 0.93), (1.46, 0.89)], (-0.21, 0.21), Finish::Black),
        slab(Part::Bonnet, rect!(0.892, 0.92, 0.93, 0.985), (0.025, 0.19), MID_GREY),
        slab(Part::Bonnet, &[(1.04, 1.0), (1.04, 1.022), (1.26, 1.01), (1.26, 0.99)], (-0.13, 0.13), DARK_GREY),
        lid(rect!(-0.75, 0.75, 1.63, 1.7), 0.006, Finish::Black),
        slab(Part::Shell, rect!(1.34, 3.24, 0.2, 0.24), (0.7, 0.84), Finish::Black),
        // A black tail with long lamps.
        rear(rect!(-0.8, 0.8, 0.6, 0.83), 0.008, Finish::Black),
        rear(rect!(0.32, 0.76, 0.66, 0.79), 0.014, Finish::Chrome),
        rear(rect!(0.332, 0.748, 0.672, 0.778), 0.022, Finish::TailLamp),
        rear(rect!(0.47, 0.56, 0.69, 0.76), 0.03, Finish::Plain([0.75, 0.75, 0.72])),
        rear(rect!(-0.2, 0.2, 0.66, 0.77), 0.018, PLATE_WHITE),
        rear_bumper(&[(0.45, 0.01), (0.465, 0.06), (0.555, 0.065), (0.57, 0.015)], 0.3, Finish::Chrome),
        slab(Part::RearBumper, rect!(4.55, 4.76, 0.29, 0.36), (0.45, 0.65), Finish::Chrome),
        slab(Part::RearBumper, rect!(4.7, 4.765, 0.302, 0.348), (0.465, 0.635), Finish::Black),
        // A wing across the boot on two feet.
        slab(Part::Wing, &[(4.36, 1.02), (4.42, 1.045), (4.66, 1.07), (4.66, 1.05), (4.44, 1.015)], (-0.78, 0.78), Finish::Black),
        slab(Part::Wing, &[(4.42, 0.9), (4.44, 1.03), (4.6, 1.05), (4.56, 0.9)], (0.52, 0.56), Finish::Black),
    ],
    decals: &[
        // A stripe that runs along the hip and drops behind the door.
        paint(View::Side, &[(2.0, 0.8), (3.0, 0.8), (4.74, 0.76), (4.74, 0.86), (3.0, 0.87), (2.0, 0.82)], BLACK),
        paint(View::Top, rect!(-0.42, 0.42, 0.55, 1.62), BLACK),
    ],
    // A square board with wood around its dials, and white seats.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.056, 0.125),
        helm: Helm { radius: 0.188, thick: 0.0145, rim: [0.3, 0.15, 0.06], spokes: &[180.0, 85.0, -85.0], spoke: 0.026, hub: 0.055, square: false },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.11, 0.11, 0.12],
        band: [0.3, 0.16, 0.08],
        lining: [0.75, 0.74, 0.7],
        seat: [0.76, 0.75, 0.7],
        leather: true,
        bright: [0.36, 0.18, 0.07],
        thin: false,
        tunnel: 0.2,
        inlays: &[
            Inlay::Vent((0.02, 0.105), (0.17, 0.035)),
            Inlay::Plate((0.02, 0.17), (0.18, 0.06), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.225), 4, 0.045),
            Inlay::Plate((0.4, 0.15), (0.38, 0.1), [0.1, 0.1, 0.11]),
            Inlay::Plate((0.4, 0.215), (0.38, 0.012), [0.6, 0.6, 0.61]),
        ],
    },
    ..Blueprint::PLAIN
};

const GOLD: [f32; 3] = [0.62, 0.42, 0.12];

#[rustfmt::skip]
const SUNDOWN: Blueprint = Blueprint {
    long: 4.99,
    wide: 1.86,
    high: 1.26,
    axles: [1.08, 3.83],
    wheel: [0.34, 0.24],
    tuck: 0.02,
    ride: 0.21,
    deck: &[(0.0, 0.67), (0.15, 0.73), (0.5, 0.79), (1.1, 0.845), (1.88, 0.89), (3.8, 0.89), (4.8, 0.88), (4.99, 0.86)],
    haunch: &[(0.0, 0.0), (0.3, 0.02), (1.1, 0.03), (1.9, -0.01), (2.9, 0.0), (3.6, 0.035), (4.1, 0.03), (4.99, 0.0)],
    crown: 0.035,
    plan: &[(0.0, 0.76), (0.4, 0.86), (1.05, 0.915), (1.9, 0.885), (2.8, 0.885), (3.7, 0.925), (4.4, 0.9), (4.99, 0.82)],
    section: &[(0.0, 0.08), (0.2, 0.03), (0.5, 0.0), (0.75, 0.015), (1.0, 0.075)],
    nose: &[(0.21, 0.26), (0.34, 0.1), (0.44, 0.03), (0.52, 0.0), (0.68, 0.06)],
    tail: &[(0.21, 0.2), (0.4, 0.03), (0.52, 0.0), (0.86, 0.09)],
    corners: [0.16, 0.12],
    arch: 0.385,
    flare: [0.022, 0.022],
    screens: [1.88, 3.9],
    roof: &[(2.52, 1.215), (2.8, 1.255), (3.02, 1.26), (3.22, 1.23)],
    roof_plan: &[(2.4, 0.57), (3.2, 0.54)],
    waist: &[(1.8, 0.79), (3.0, 0.77), (3.9, 0.68)],
    panes: &[[(2.24, 0.915), (3.04, 0.915), (3.02, 1.18), (2.6, 1.17)]],
    frames: [0.035, 0.05],
    doors: &[1.92, 3.12],
    rims: Rims::Spokes(10),
    paint: [0.035, 0.035, 0.042],
    accent: GOLD,
    lamps: (0.62, 0.61),
    details: &[
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.855, 1.890, 0.830, 0.904), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.855, 1.890, 0.830, 0.917), (-0.36, 0.36), Finish::Black),
        // The beak between two nostrils, and two square lamps on each side.
        front(rect!(0.4, 0.74, 0.55, 0.665), 0.008, Finish::Black),
        front(rect!(0.415, 0.56, 0.562, 0.653), 0.02, Finish::HeadLamp),
        front(rect!(0.58, 0.725, 0.562, 0.653), 0.02, Finish::HeadLamp),
        front(&[(0.07, 0.53), (0.37, 0.54), (0.37, 0.66), (0.05, 0.655)], 0.006, Finish::Accent),
        front(&[(0.085, 0.542), (0.36, 0.55), (0.36, 0.65), (0.065, 0.645)], 0.012, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.026, 0.0], &plate(View::Front, rect!(0.09, 0.35, 0.568, 0.573), 0.018, MID_GREY)),
        slab(Part::FrontBumper, &[(-0.03, 0.5), (0.0, 0.66), (0.2, 0.75), (0.2, 0.5)], (-0.04, 0.04), Finish::Paint),
        front(rect!(-0.6, 0.6, 0.32, 0.43), 0.008, DARK_GREY),
        front(rect!(0.4, 0.58, 0.345, 0.405), 0.018, AMBER),
        // The air dam, with a deeper piece ahead of each wheel.
        slab(Part::FrontBumper, &[(0.2, 0.16), (0.16, 0.27), (0.5, 0.27), (0.5, 0.18)], (-0.68, 0.68), Finish::Paint),
        slab(Part::FrontBumper, &[(0.42, 0.15), (0.42, 0.3), (0.68, 0.3), (0.68, 0.15)], (0.66, 0.89), Finish::Paint),
        slab(Part::Shell, &[(3.2, 0.15), (3.1, 0.3), (3.42, 0.3), (3.42, 0.15)], (0.72, 0.9), Finish::Paint),
        // The scoop on the engine faces the screen.
        slab(Part::Bonnet, &[(1.1, 0.86), (1.18, 0.96), (1.62, 1.0), (1.64, 0.88)], (-0.2, 0.2), Finish::Paint),
        slab(Part::Bonnet, rect!(1.6, 1.648, 0.91, 0.985), (-0.17, 0.17), Finish::Accent),
        slab(Part::Bonnet, &[(1.2, 0.92), (1.2, 0.93), (1.6, 0.965), (1.6, 0.955)], (0.19, 0.206), Finish::Accent),
        lid(rect!(-0.74, 0.74, 1.81, 1.88), 0.006, Finish::Black),
        // Vents behind the front wheels.
        side(&[(1.54, 0.54), (1.78, 0.54), (1.74, 0.68), (1.54, 0.68)], 0.008, Finish::Accent),
        side(&[(1.555, 0.552), (1.765, 0.552), (1.73, 0.668), (1.555, 0.668)], 0.014, Finish::Black),
        // Glass panels in the roof.
        lid(rect!(0.05, 0.5, 2.62, 3.06), 0.008, Finish::Black),
        lid(rect!(0.08, 0.47, 2.66, 3.02), 0.012, Finish::Glass),
        // Lamps from side to side behind black slats.
        rear(rect!(-0.76, 0.76, 0.56, 0.75), 0.008, Finish::Black),
        row(Part::Shell, 4, [0.0, 0.04, 0.0], &plate(View::Rear, rect!(0.24, 0.74, 0.58, 0.605), 0.016, Finish::TailLamp)),
        rear(rect!(-0.2, 0.2, 0.595, 0.71), 0.018, PLATE_WHITE),
        rear_bumper(&[(0.34, 0.0), (0.37, 0.03), (0.52, 0.035), (0.545, 0.005)], 0.4, Finish::Paint),
        drum(Part::Shell, [0.58, 0.24, 4.6], [0.58, 0.24, 5.0], 0.036, Finish::Chrome),
        drum(Part::Shell, [0.67, 0.24, 4.6], [0.67, 0.24, 5.0], 0.036, Finish::Chrome),
        // The tail turns up into a wing that comes round the corners.
        slab(Part::Wing, &[(4.6, 0.88), (4.84, 0.98), (4.99, 1.01), (4.95, 0.84)], (-0.7, 0.7), Finish::Paint),
        slab(Part::Wing, &[(4.5, 0.85), (4.84, 0.97), (4.96, 0.99), (4.93, 0.84)], (0.69, 0.83), Finish::Paint),
        slab(Part::Wing, &[(4.985, 0.985), (4.985, 1.012), (5.0, 1.012), (5.0, 0.985)], (-0.7, 0.7), Finish::Accent),
    ],
    decals: &[
        // Thin gold lines.
        paint(View::Side, rect!(0.3, 4.9, 0.76, 0.782), GOLD),
        paint(View::Side, rect!(0.3, 4.9, 0.745, 0.752), GOLD),
        paint(View::Side, rect!(1.5, 3.4, 0.3, 0.315), GOLD),
        paint(View::Top, rect!(0.42, 0.436, 0.25, 1.8), GOLD),
        paint(View::Top, rect!(0.46, 0.472, 0.25, 1.8), GOLD),
        paint(View::Top, rect!(0.5, 0.512, 2.4, 3.3), GOLD),
    ],
    // A board of polished swirls under a wide hood, and a small thick wheel.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.052, 0.115),
        helm: Helm { radius: 0.172, thick: 0.018, rim: [0.06, 0.06, 0.065], spokes: &[180.0, 90.0, -90.0], spoke: 0.028, hub: 0.045, square: false },
        seats: Seats::High,
        lever: Lever::Automatic,
        dash: [0.1, 0.1, 0.11],
        band: [0.6, 0.47, 0.24],
        lining: [0.42, 0.33, 0.22],
        seat: [0.46, 0.33, 0.2],
        leather: false,
        bright: [0.62, 0.42, 0.12],
        thin: false,
        tunnel: 0.22,
        inlays: &[
            Inlay::Vent((0.02, 0.105), (0.15, 0.04)),
            Inlay::Vent((0.6, 0.105), (0.1, 0.04)),
            Inlay::Plate((0.02, 0.18), (0.18, 0.055), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.23), 3, 0.05),
            Inlay::Plate((0.38, 0.215), (0.36, 0.05), [0.1, 0.1, 0.11]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const MARQUISE: Blueprint = Blueprint {
    long: 5.6,
    wide: 2.02,
    high: 1.4,
    axles: [0.9, 4.16],
    wheel: [0.36, 0.21],
    tuck: 0.08,
    ride: 0.24,
    deck: &[(0.0, 0.83), (0.3, 0.89), (1.7, 0.97), (3.6, 0.97), (4.6, 0.93), (5.3, 0.86), (5.6, 0.8)],
    haunch: &[(0.0, 0.03), (0.3, 0.05), (1.7, 0.0), (3.6, 0.01), (4.6, 0.05), (5.6, 0.07)],
    crown: 0.03,
    plan: &[(0.0, 0.94), (0.3, 0.98), (1.7, 1.0), (4.6, 1.0), (5.3, 0.98), (5.6, 0.95)],
    section: &[(0.0, 0.08), (0.2, 0.02), (0.55, 0.0), (0.8, 0.02), (1.0, 0.05)],
    nose: &[(0.24, 0.15), (0.4, 0.02), (0.6, 0.0), (0.84, 0.02)],
    tail: &[(0.24, 0.16), (0.42, 0.0), (0.6, 0.03), (0.86, 0.1)],
    corners: [0.06, 0.09],
    arch: 0.39,
    flare: [0.0, 0.0],
    screens: [1.7, 3.95],
    roof: &[(2.2, 1.34), (2.6, 1.39), (3.1, 1.4), (3.55, 1.37)],
    roof_plan: &[(2.0, 0.68), (3.5, 0.66)],
    waist: &[(1.6, 0.86), (3.0, 0.86), (4.0, 0.8)],
    panes: &[
        [(1.86, 1.0), (2.86, 1.0), (2.88, 1.32), (2.24, 1.29)],
        [(2.9, 1.0), (3.5, 1.0), (3.36, 1.285), (2.92, 1.32)],
    ],
    frames: [0.03, 0.035],
    doors: &[1.8, 3.1],
    rims: Rims::Steel,
    classic: true,
    paint: [0.82, 0.42, 0.48],
    accent: WHITE,
    lamps: (0.74, 0.76),
    details: &[
        // Closes a gap behind the rear window.
        slab(Part::Shell, rect!(3.930, 3.970, 0.856, 0.974), (-0.5, 0.5), Finish::Paint),
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.675, 1.710, 0.910, 0.982), (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, rect!(1.675, 1.710, 0.910, 0.993), (-0.36, 0.36), Finish::Black),
        // A grille full of jewels, cut in half by a bar, and four lamps.
        (Part::FrontBumper, Detail::Block { at: [0.0, 0.552, 0.025], size: [1.78, 0.225, 0.06], tip: 0.0, finish: Finish::Black }),
        row(Part::FrontBumper, 9, [0.2, 0.0, 0.0], &Detail::Block { at: [-0.8, 0.55, -0.012], size: [0.012, 0.2, 0.02], tip: 0.0, finish: Finish::Chrome }),
        row(Part::FrontBumper, 3, [0.0, 0.048, 0.0], &Detail::Block { at: [0.0, 0.468, -0.006], size: [1.6, 0.012, 0.03], tip: 0.0, finish: Finish::Chrome }),
        (Part::FrontBumper, Detail::Block { at: [0.0, 0.618, 0.0], size: [1.84, 0.035, 0.1], tip: 0.0, finish: Finish::Chrome }),
        front(rect!(0.5, 0.92, 0.68, 0.84), 0.006, Finish::Chrome),
        lamp((0.6, 0.76), 0.078, 0.035, 0.0, Finish::Chrome),
        lamp((0.81, 0.76), 0.078, 0.035, 0.0, Finish::Chrome),
        front_bumper(&[(0.27, 0.02), (0.29, 0.09), (0.41, 0.11), (0.45, 0.03)], 0.4, Finish::Chrome),
        front(rect!(-0.42, 0.42, 0.3, 0.38), 0.115, Finish::Black),
        front(rect!(0.58, 0.78, 0.32, 0.38), 0.115, AMBER),
        // Chrome along the sides, the sills and around the windows.
        slab(Part::Shell, rect!(1.34, 3.72, 0.225, 0.29), (0.8, 0.965), Finish::Chrome),
        lid(rect!(-0.84, 0.84, 1.64, 1.7), 0.006, Finish::Black),
        slab(Part::Bonnet, &[(0.1, 0.87), (0.1, 0.9), (0.5, 0.925), (0.5, 0.9)], (-0.02, 0.02), Finish::Chrome),
        // The fins: a broad foot and a thin blade.
        slab(Part::Shell, &[(2.7, 0.95), (4.2, 1.03), (5.42, 1.1), (5.52, 0.8), (4.2, 0.85)], (0.82, 0.965), Finish::Paint),
        slab(Part::Shell, &[(3.7, 0.98), (4.7, 1.1), (5.46, 1.22), (5.58, 1.24), (5.44, 1.0), (4.2, 0.95)], (0.865, 0.92), Finish::Paint),
        // Two lamps like rockets on each of them.
        row(Part::Shell, 2, [0.0, 0.13, 0.0], &Detail::Drum { from: [0.89, 0.9, 5.3], to: [0.89, 0.9, 5.54], radius: 0.06, finish: Finish::Chrome }),
        row(Part::Shell, 2, [0.0, 0.13, 0.0], &Detail::Tube { path: &[[0.89, 0.9, 5.53], [0.89, 0.9, 5.58]], radius: 0.048, finish: Finish::TailLamp }),
        row(Part::Shell, 2, [0.0, 0.13, 0.0], &Detail::Drum { from: [0.89, 0.9, 5.56], to: [0.89, 0.9, 5.65], radius: 0.034, finish: Finish::TailLamp }),
        // A second grille on the tail, and a bumper that ends in two pods.
        (Part::Shell, Detail::Block { at: [0.0, 0.58, 5.57], size: [1.44, 0.16, 0.05], tip: 0.0, finish: Finish::Black }),
        row(Part::Shell, 3, [0.0, 0.045, 0.0], &Detail::Block { at: [0.0, 0.531, 5.59], size: [1.4, 0.012, 0.03], tip: 0.0, finish: Finish::Chrome }),
        rear_bumper(&[(0.27, 0.02), (0.29, 0.08), (0.43, 0.09), (0.47, 0.02)], 0.4, Finish::Chrome),
        drum(Part::RearBumper, [0.8, 0.51, 5.3], [0.8, 0.51, 5.66], 0.12, Finish::Chrome),
        drum(Part::RearBumper, [0.8, 0.51, 5.65], [0.8, 0.51, 5.675], 0.08, Finish::Black),
        drum(Part::RearBumper, [0.8, 0.51, 5.67], [0.8, 0.51, 5.69], 0.045, Finish::Plain([0.8, 0.8, 0.76])),
        (Part::RearBumper, plate(View::Rear, rect!(-0.2, 0.2, 0.31, 0.42), 0.125, PLATE_WHITE)),
    ],
    decals: &[
        paint(View::Top, rect!(-0.8, 0.8, 2.15, 3.6), WHITE),
        // Bright strips along the sides.
        paint(View::Side, rect!(0.35, 5.3, 0.65, 0.672), SILVER),
        paint(View::Side, &[(4.3, 0.86), (5.4, 0.8), (5.4, 0.82), (4.3, 0.88)], SILVER),
    ],
    // White leather from door to door, painted metal, and a great thin wheel.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.055, 0.16),
        helm: Helm { radius: 0.205, thick: 0.01, rim: [0.8, 0.44, 0.5], spokes: &[100.0, -100.0], spoke: 0.026, hub: 0.055, square: false },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.6, 0.28, 0.34],
        band: [0.72, 0.72, 0.74],
        lining: [0.85, 0.82, 0.78],
        seat: [0.84, 0.8, 0.76],
        leather: true,
        bright: [0.8, 0.8, 0.82],
        thin: false,
        tunnel: 0.0,
        inlays: &[
            Inlay::Plate((0.02, 0.15), (0.2, 0.06), [0.6, 0.28, 0.34]),
            Inlay::Screen((0.02, 0.15), (0.12, 0.022), [0.25, 0.2, 0.08]),
            Inlay::Knobs((0.02, 0.21), 4, 0.05),
            Inlay::Plate((0.4, 0.17), (0.38, 0.1), [0.72, 0.36, 0.42]),
            Inlay::Plate((0.4, 0.125), (0.38, 0.012), [0.85, 0.85, 0.86]),
            Inlay::Dial((0.4, 0.175), 0.032),
            Inlay::RoundVent((-0.6, 0.13), 0.04),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const PENNY: Blueprint = Blueprint {
    long: 3.89,
    wide: 1.53,
    high: 1.23,
    axles: [0.74, 3.05],
    wheel: [0.3, 0.165],
    tuck: 0.03,
    ride: 0.22,
    deck: &[(0.0, 0.66), (0.1, 0.7), (0.5, 0.75), (1.36, 0.85), (1.5, 0.79), (2.6, 0.8), (3.3, 0.79), (3.75, 0.75), (3.89, 0.71)],
    haunch: &[(0.0, 0.04), (0.2, 0.05), (0.8, 0.035), (1.5, 0.0), (2.4, 0.0), (3.0, 0.02), (3.89, 0.03)],
    crown: 0.03,
    plan: &[(0.0, 0.68), (0.3, 0.73), (0.8, 0.755), (2.0, 0.76), (3.0, 0.755), (3.5, 0.735), (3.89, 0.67)],
    section: &[(0.0, 0.07), (0.25, 0.02), (0.6, 0.0), (0.82, 0.015), (1.0, 0.07)],
    nose: &[(0.22, 0.16), (0.36, 0.05), (0.5, 0.0), (0.64, 0.02), (0.7, 0.05)],
    tail: &[(0.22, 0.16), (0.4, 0.02), (0.55, 0.0), (0.74, 0.07)],
    corners: [0.08, 0.1],
    arch: 0.335,
    flare: [0.012, 0.012],
    screens: [1.36, 2.6],
    roof: &[(1.64, 1.2)],
    roof_plan: &[(1.6, 0.56)],
    doors: &[1.46, 2.3],
    cabin: Cabin::Open,
    rims: Rims::Spokes(16),
    classic: true,
    paint: [0.02, 0.13, 0.06],
    accent: BLACK,
    lamps: (0.57, 0.62),
    details: &[
        // A low wide grille of upright bars in a bright frame.
        front(&[(-0.38, 0.455), (0.38, 0.455), (0.42, 0.5), (0.42, 0.62), (0.38, 0.645), (-0.38, 0.645), (-0.42, 0.62), (-0.42, 0.5)], 0.02, Finish::Chrome),
        front(&[(-0.36, 0.475), (0.36, 0.475), (0.395, 0.51), (0.395, 0.61), (0.36, 0.625), (-0.36, 0.625), (-0.395, 0.61), (-0.395, 0.51)], 0.026, Finish::Black),
        row(Part::FrontBumper, 17, [0.045, 0.0, 0.0], &plate(View::Front, rect!(-0.364, -0.356, 0.48, 0.62), 0.031, Finish::Chrome)),
        front(rect!(-0.03, 0.03, 0.46, 0.66), 0.04, Finish::Chrome),
        lamp((0.57, 0.605), 0.085, 0.035, 0.1, Finish::Chrome),
        front(rect!(0.5, 0.63, 0.44, 0.49), 0.02, AMBER),
        front_bumper(&[(0.345, 0.01), (0.355, 0.07), (0.41, 0.075), (0.42, 0.015)], 0.22, Finish::Chrome),
        slab(Part::FrontBumper, &[(-0.1, 0.33), (-0.1, 0.45), (-0.04, 0.47), (-0.02, 0.33)], (0.3, 0.35), Finish::Chrome),
        front(rect!(-0.4, 0.4, 0.26, 0.33), 0.01, Finish::Black),
        front(rect!(-0.22, 0.22, 0.345, 0.435), 0.085, Finish::Black),
        // A bright line along the sides.
        side(rect!(0.3, 3.75, 0.605, 0.618), 0.008, Finish::Chrome),
        slab(Part::Shell, rect!(1.1, 2.68, 0.2, 0.235), (0.6, 0.7), Finish::Black),
        slab(Part::Bonnet, &[(0.1, 0.71), (0.12, 0.745), (0.5, 0.792), (1.3, 0.868), (1.3, 0.83)], (-0.012, 0.012), Finish::Chrome),
        // The frame of the windscreen.
        (Part::Shell, Detail::Tube { path: &[[0.69, 0.85, 1.35], [0.565, 1.2, 1.63]], radius: 0.016, finish: Finish::Chrome }),
        (Part::Shell, Detail::Tube { path: &[[-0.565, 1.205, 1.635], [0.565, 1.205, 1.635]], radius: 0.014, finish: Finish::Chrome }),
        // The hood, folded behind the seats.
        slab(Part::Shell, &[(2.66, 0.8), (2.68, 0.9), (2.78, 0.92), (2.92, 0.88), (2.94, 0.8)], (-0.6, 0.6), Finish::Accent),
        // Upright lamps at the corners of the tail.
        rear(&[(0.52, 0.49), (0.62, 0.49), (0.62, 0.67), (0.58, 0.7), (0.52, 0.67)], 0.012, Finish::Chrome),
        rear(&[(0.532, 0.545), (0.61, 0.545), (0.61, 0.665), (0.58, 0.685), (0.532, 0.665)], 0.03, Finish::TailLamp),
        rear(rect!(0.532, 0.61, 0.5, 0.54), 0.03, AMBER),
        rear(rect!(-0.22, 0.22, 0.47, 0.57), 0.012, PLATE_WHITE),
        rear_bumper(&[(0.355, 0.01), (0.365, 0.07), (0.42, 0.075), (0.43, 0.015)], 0.24, Finish::Chrome),
        slab(Part::RearBumper, &[(3.91, 0.34), (3.93, 0.48), (3.99, 0.46), (3.99, 0.34)], (0.32, 0.37), Finish::Chrome),
        drum(Part::Shell, [-0.42, 0.21, 3.5], [-0.42, 0.21, 3.94], 0.026, Finish::Chrome),
    ],
    // Black crackle paint, a large thin wheel and red leather.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.052, 0.13),
        helm: Helm { radius: 0.195, thick: 0.0105, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 90.0, -90.0], spoke: 0.02, hub: 0.04, square: false },
        seats: Seats::Low,
        lever: Lever::Short,
        dash: [0.1, 0.1, 0.105],
        band: [0.075, 0.075, 0.08],
        lining: [0.1, 0.1, 0.1],
        seat: [0.4, 0.05, 0.035],
        leather: true,
        bright: [0.05, 0.05, 0.055],
        thin: false,
        tunnel: 0.2,
        inlays: &[
            Inlay::Dial((-0.09, 0.12), 0.03),
            Inlay::Dial((-0.09, 0.19), 0.03),
            Inlay::Knobs((0.07, 0.13), 5, 0.038),
            Inlay::Plate((0.06, 0.2), (0.17, 0.05), [0.3, 0.3, 0.31]),
            Inlay::Plate((0.4, 0.165), (0.32, 0.11), [0.09, 0.09, 0.095]),
            Inlay::Grip((0.4, 0.12), 0.24),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const DUCHESS: Blueprint = Blueprint {
    long: 4.45,
    wide: 1.66,
    high: 1.22,
    axles: [0.88, 3.32],
    wheel: [0.325, 0.175],
    tuck: 0.06,
    ride: 0.2,
    deck: &[(0.0, 0.62), (0.2, 0.665), (0.5, 0.71), (0.95, 0.755), (1.98, 0.84), (3.3, 0.85), (3.9, 0.77), (4.3, 0.67), (4.45, 0.61)],
    haunch: &[(0.0, 0.03), (0.5, 0.035), (0.95, 0.01), (1.5, -0.035), (2.5, -0.02), (3.3, -0.01), (3.9, -0.03), (4.45, -0.02)],
    crown: 0.05,
    plan: &[(0.0, 0.5), (0.2, 0.64), (0.5, 0.75), (0.95, 0.81), (1.7, 0.815), (2.5, 0.81), (3.3, 0.8), (3.9, 0.7), (4.3, 0.56), (4.45, 0.48)],
    section: &[(0.0, 0.14), (0.2, 0.06), (0.5, 0.0), (0.7, 0.01), (0.88, 0.05), (1.0, 0.11)],
    nose: &[(0.2, 0.26), (0.32, 0.07), (0.42, 0.0), (0.5, 0.03), (0.58, 0.12), (0.66, 0.28)],
    tail: &[(0.2, 0.3), (0.36, 0.12), (0.5, 0.0), (0.62, 0.03)],
    corners: [0.2, 0.12],
    arch: 0.345,
    flare: [0.0, 0.0],
    screens: [1.98, 3.95],
    roof: &[(2.42, 1.165), (2.7, 1.215), (2.9, 1.22), (3.2, 1.165), (3.4, 1.1)],
    roof_plan: &[(2.3, 0.52), (2.8, 0.52), (3.4, 0.42)],
    waist: &[(1.9, 0.68), (2.7, 0.68), (3.3, 0.61), (3.95, 0.42)],
    panes: &[
        [(2.2, 0.865), (2.84, 0.87), (2.86, 1.145), (2.5, 1.115)],
        [(2.89, 0.872), (3.36, 0.9), (3.2, 1.05), (2.92, 1.135)],
    ],
    frames: [0.03, 0.045],
    doors: &[2.08, 2.88],
    rims: Rims::Spokes(18),
    classic: true,
    paint: [0.3, 0.42, 0.52],
    accent: BLACK,
    lamps: (0.55, 0.62),
    details: &[
        // Closes a gap behind the rear window.
        slab(Part::Shell, rect!(3.930, 3.970, 0.659, 0.789), (-0.3, 0.3), Finish::Paint),
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.955, 1.990, 0.780, 0.860), (-0.52, 0.52), Finish::Black),
        slab(Part::Shell, rect!(1.955, 1.990, 0.780, 0.879), (-0.36, 0.36), Finish::Black),
        // The oval mouth with one bar across it.
        front(&[(-0.24, 0.36), (0.24, 0.36), (0.32, 0.42), (0.24, 0.49), (-0.24, 0.49), (-0.32, 0.42)], 0.01, Finish::Chrome),
        front(&[(-0.23, 0.372), (0.23, 0.372), (0.3, 0.42), (0.23, 0.478), (-0.23, 0.478), (-0.3, 0.42)], 0.018, Finish::Black),
        front(rect!(-0.3, 0.3, 0.418, 0.43), 0.035, Finish::Chrome),
        // Lamps under glass, far back on the wings.
        lamp((0.5, 0.585), 0.088, 0.008, 0.55, Finish::Paint),
        front(rect!(0.4, 0.51, 0.375, 0.415), 0.02, AMBER),
        front(rect!(0.34, 0.56, 0.435, 0.468), 0.04, Finish::Chrome),
        slab(Part::FrontBumper, &[(0.0, 0.38), (0.0, 0.51), (0.08, 0.53), (0.1, 0.38)], (0.36, 0.4), Finish::Chrome),
        // The long hump in the bonnet, with slots beside it.
        hood(&[(-0.08, 0.2), (0.08, 0.2), (0.2, 1.0), (0.2, 1.9), (-0.2, 1.9), (-0.2, 1.0)], 0.018, Finish::Paint),
        row(Part::Bonnet, 7, [0.0, 0.05, 0.0], &plate(View::Top, rect!(0.29, 0.46, 1.25, 1.265), 0.006, Finish::Black)),
        lid(rect!(-0.6, 0.6, 1.91, 1.98), 0.006, Finish::Black),
        // Bright lines under the windows and around the rear one.
        side(rect!(2.14, 3.4, 0.852, 0.86), 0.01, Finish::Chrome),
        // Slim lamps over halves of a bumper.
        rear(rect!(0.3, 0.5, 0.485, 0.54), 0.012, Finish::Chrome),
        rear(rect!(0.31, 0.49, 0.495, 0.53), 0.022, Finish::TailLamp),
        (Part::RearBumper, plate(View::Rear, rect!(0.24, 0.6, 0.42, 0.46), 0.04, Finish::Chrome)),
        slab(Part::RearBumper, &[(4.36, 0.38), (4.4, 0.54), (4.5, 0.52), (4.5, 0.38)], (0.26, 0.3), Finish::Chrome),
        rear(rect!(-0.2, 0.2, 0.42, 0.52), 0.015, PLATE_WHITE),
        // Two pipes side by side in the middle.
        drum(Part::Shell, [0.05, 0.27, 3.95], [0.05, 0.3, 4.48], 0.032, Finish::Chrome),
        // Hinges of the door at the back.
        rear(rect!(-0.012, 0.012, 0.56, 0.59), 0.012, Finish::Chrome),
    ],
    // A bright metal board with a row of dials and switches, a wooden wheel and red leather.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.055, 0.14),
        helm: Helm { radius: 0.2, thick: 0.0115, rim: [0.45, 0.22, 0.08], spokes: &[180.0, 90.0, -90.0], spoke: 0.024, hub: 0.04, square: false },
        seats: Seats::Low,
        lever: Lever::Short,
        dash: [0.1, 0.1, 0.105],
        band: [0.12, 0.12, 0.125],
        lining: [0.6, 0.57, 0.5],
        seat: [0.42, 0.04, 0.035],
        leather: true,
        bright: [0.06, 0.06, 0.065],
        thin: false,
        tunnel: 0.24,
        inlays: &[
            Inlay::Plate((0.0, 0.155), (0.4, 0.15), [0.56, 0.56, 0.58]),
            Inlay::Dial((-0.13, 0.12), 0.027),
            Inlay::Dial((-0.05, 0.12), 0.027),
            Inlay::Dial((0.05, 0.12), 0.027),
            Inlay::Dial((0.13, 0.12), 0.027),
            Inlay::Knobs((0.0, 0.19), 6, 0.05),
            Inlay::Grip((0.42, 0.13), 0.24),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const CINDER: Blueprint = Blueprint {
    long: 4.14,
    wide: 1.63,
    high: 1.285,
    axles: [0.8, 3.105],
    wheel: [0.315, 0.2],
    tuck: 0.01,
    ride: 0.21,
    deck: &[(0.0, 0.67), (0.1, 0.72), (0.8, 0.79), (1.68, 0.87), (3.0, 0.9), (3.6, 0.89), (3.95, 0.86), (4.14, 0.83)],
    haunch: &[(0.0, -0.01), (0.3, 0.01), (0.9, 0.02), (1.6, -0.01), (2.6, 0.0), (3.1, 0.02), (3.7, 0.0)],
    crown: 0.035,
    plan: &[(0.0, 0.66), (0.35, 0.74), (0.85, 0.79), (1.8, 0.785), (2.5, 0.785), (3.15, 0.81), (3.7, 0.78), (4.14, 0.7)],
    section: &[(0.0, 0.09), (0.2, 0.03), (0.5, 0.0), (0.72, 0.005), (0.88, 0.035), (1.0, 0.08)],
    nose: &[(0.21, 0.2), (0.34, 0.09), (0.46, 0.05), (0.6, 0.0), (0.68, 0.02)],
    tail: &[(0.21, 0.18), (0.4, 0.03), (0.6, 0.0), (0.84, 0.04)],
    corners: [0.24, 0.08],
    arch: 0.355,
    flare: [0.018, 0.018],
    screens: [1.68, 3.84],
    roof: &[(2.2, 1.225), (2.45, 1.275), (2.7, 1.285), (3.0, 1.25), (3.2, 1.205)],
    roof_plan: &[(2.0, 0.55), (2.6, 0.55), (3.2, 0.49)],
    waist: &[(1.6, 0.7), (2.6, 0.7), (3.2, 0.67), (3.84, 0.59)],
    panes: &[
        [(1.94, 0.9), (2.62, 0.915), (2.62, 1.2), (2.28, 1.18)],
        [(2.67, 0.917), (3.05, 0.94), (3.16, 1.06), (2.67, 1.195)],
    ],
    frames: [0.035, 0.055],
    doors: &[1.74, 2.66],
    rims: Rims::Spokes(8),
    paint: [0.85, 0.5, 0.03],
    accent: BLACK,
    lamps: (0.6, 0.62),
    details: &[
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.655, 1.690, 0.810, 0.884), (-0.52, 0.52), Finish::Black),
        slab(Part::Shell, rect!(1.655, 1.690, 0.810, 0.897), (-0.36, 0.36), Finish::Black),
        // Lamps at the back of deep scoops in the wings.
        front(&[(0.47, 0.51), (0.68, 0.51), (0.7, 0.6), (0.67, 0.69), (0.5, 0.69), (0.46, 0.6)], 0.012, DARK_GREY),
        lamp((0.565, 0.605), 0.078, 0.014, 0.0, Finish::Chrome),
        // The mouth below and above a slim bumper.
        front(rect!(-0.42, 0.42, 0.34, 0.6), 0.008, Finish::Black),
        row(Part::FrontBumper, 5, [0.0, 0.045, 0.0], &plate(View::Front, rect!(-0.4, 0.4, 0.375, 0.383), 0.016, MID_GREY)),
        front_bumper(&[(0.435, 0.01), (0.445, 0.05), (0.495, 0.055), (0.505, 0.015)], 0.25, Finish::Chrome),
        slab(Part::FrontBumper, &[(-0.045, 0.42), (-0.045, 0.525), (0.02, 0.525), (0.04, 0.42)], (0.27, 0.31), Finish::Black),
        front(rect!(0.48, 0.66, 0.36, 0.41), 0.015, AMBER),
        front(rect!(-0.55, 0.55, 0.24, 0.3), 0.01, Finish::Black),
        // The raised middle of the bonnet, and its two vents.
        hood(&[(-0.2, 0.3), (0.2, 0.3), (0.28, 0.9), (0.28, 1.6), (-0.28, 1.6), (-0.28, 0.9)], 0.018, Finish::Paint),
        hood(rect!(0.4, 0.58, 1.3, 1.52), 0.006, Finish::Black),
        row(Part::Bonnet, 3, [0.0, 0.06, 0.0], &plate(View::Top, rect!(0.41, 0.57, 1.33, 1.35), 0.012, Finish::Paint)),
        lid(rect!(-0.64, 0.64, 1.61, 1.68), 0.006, Finish::Black),
        slab(Part::Shell, rect!(1.18, 2.72, 0.19, 0.23), (0.6, 0.73), Finish::Black),
        // A round vent behind the side windows.
        (Part::Shell, Detail::Round { view: View::Side, at: (3.36, 0.985), radius: 0.035, raise: 0.006, turned: 1.0, finish: Finish::Black, rim: Finish::Chrome }),
        // Wide lamps in a grey tail.
        rear(rect!(-0.66, 0.66, 0.56, 0.77), 0.008, DARK_GREY),
        rear(rect!(0.3, 0.64, 0.6, 0.74), 0.015, Finish::Chrome),
        rear(rect!(0.31, 0.56, 0.61, 0.73), 0.024, Finish::TailLamp),
        rear(rect!(0.57, 0.63, 0.61, 0.73), 0.024, AMBER),
        rear(rect!(-0.21, 0.21, 0.6, 0.71), 0.016, PLATE_WHITE),
        rear_bumper(&[(0.435, 0.01), (0.445, 0.06), (0.51, 0.065), (0.52, 0.015)], 0.28, Finish::Chrome),
        drum(Part::Shell, [-0.42, 0.24, 3.7], [-0.42, 0.24, 4.18], 0.035, Finish::Chrome),
        // A small lip on the tail.
        slab(Part::Wing, &[(3.95, 0.87), (4.06, 0.905), (4.12, 0.905), (4.1, 0.84)], (-0.58, 0.58), Finish::Paint),
    ],
    // Deep round hoods over the dials, three more in the middle, and a wooden wheel.
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.058, 0.14),
        helm: Helm { radius: 0.19, thick: 0.0125, rim: [0.42, 0.2, 0.07], spokes: &[180.0, 90.0, -90.0], spoke: 0.028, hub: 0.042, square: false },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.11, 0.11, 0.12],
        band: [0.09, 0.09, 0.1],
        lining: [0.55, 0.52, 0.46],
        seat: [0.5, 0.27, 0.1],
        leather: true,
        bright: [0.42, 0.2, 0.07],
        thin: false,
        tunnel: 0.22,
        inlays: &[
            Inlay::Plate((0.03, 0.12), (0.3, 0.085), [0.14, 0.14, 0.15]),
            Inlay::Dial((-0.065, 0.12), 0.034),
            Inlay::Dial((0.03, 0.12), 0.034),
            Inlay::Dial((0.125, 0.12), 0.034),
            Inlay::Plate((0.03, 0.2), (0.17, 0.045), [0.3, 0.3, 0.31]),
            Inlay::Knobs((0.03, 0.24), 3, 0.05),
            Inlay::Grip((0.42, 0.13), 0.26),
            Inlay::RoundVent((0.58, 0.2), 0.03),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const BLUEBELL: Blueprint = Blueprint {
    long: 4.07,
    wide: 1.55,
    high: 1.5,
    axles: [0.78, 3.18],
    wheel: [0.325, 0.16],
    tuck: 0.05,
    ride: 0.27,
    // Down the middle it is one arc from bumper to bumper. The wings are the
    // edges: they drop far below it over the wheels.
    deck: &[(0.0, 0.54), (0.1, 0.67), (0.3, 0.82), (0.6, 0.94), (0.95, 0.99), (1.14, 1.01), (2.5, 1.06), (2.84, 1.14), (3.0, 1.1), (3.2, 1.03), (3.5, 0.92), (3.8, 0.77), (3.97, 0.64), (4.07, 0.52)],
    haunch: &[(0.0, -0.02), (0.1, -0.09), (0.3, -0.13), (0.6, -0.2), (0.95, -0.26), (1.02, -0.26), (1.14, 0.0), (2.5, -0.02), (2.8, 0.0), (2.87, 0.0), (3.0, -0.3), (3.2, -0.29), (3.5, -0.2), (3.8, -0.13), (3.97, -0.07), (4.07, -0.02)],
    crown: 0.03,
    plan: &[(0.0, 0.6), (0.2, 0.72), (0.5, 0.765), (0.95, 0.765), (1.02, 0.755), (1.14, 0.67), (2.6, 0.66), (2.86, 0.72), (3.0, 0.765), (3.5, 0.765), (3.8, 0.715), (4.07, 0.58)],
    section: &[(0.0, 0.03), (0.3, 0.005), (0.6, 0.0), (0.85, 0.03), (1.0, 0.09)],
    nose: &[(0.27, 0.16), (0.4, 0.05), (0.5, 0.0)],
    tail: &[(0.27, 0.16), (0.4, 0.05), (0.5, 0.0)],
    corners: [0.18, 0.2],
    arch: 0.345,
    flare: [0.012, 0.012],
    screens: [1.14, 2.84],
    roof: &[(1.5, 1.42), (1.7, 1.475), (1.95, 1.5), (2.2, 1.485), (2.45, 1.425), (2.58, 1.385)],
    roof_plan: &[(1.4, 0.5), (2.0, 0.52), (2.7, 0.46)],
    waist: &[(1.2, 0.58), (2.0, 0.6), (2.6, 0.57), (2.9, 0.53)],
    panes: &[
        [(1.35, 1.06), (2.1, 1.07), (2.1, 1.4), (1.6, 1.385)],
        [(2.17, 1.07), (2.6, 1.12), (2.48, 1.33), (2.17, 1.39)],
    ],
    frames: [0.04, 0.09],
    doors: &[1.22, 2.16],
    rims: Rims::Steel,
    classic: true,
    paint: [0.26, 0.5, 0.68],
    accent: CREAM,
    lamps: (0.55, 0.62),
    details: &[
        // Closes a gap behind the rear window.
        slab(Part::Shell, rect!(2.820, 2.860, 1.040, 1.158), (-0.22, 0.22), Finish::Paint),
        // Closes the gap below the arched bonnet, as seen from inside.
        slab(Part::Shell, rect!(1.115, 1.15, 0.95, 1.035), (-0.2, 0.2), Finish::Paint),
        lamp((0.53, 0.575), 0.1, 0.03, 0.3, Finish::Chrome),
        front_bumper(&[(0.33, 0.01), (0.34, 0.08), (0.41, 0.085), (0.42, 0.015)], 0.26, Finish::Chrome),
        // Handle and strip on the bonnet.
        hood(rect!(-0.012, 0.012, 0.2, 1.05), 0.01, Finish::Chrome),
        // A step from wing to wing.
        slab(Part::Shell, rect!(1.1, 2.84, 0.27, 0.31), (0.6, 0.755), Finish::Black),
        slab(Part::Shell, rect!(1.1, 2.84, 0.28, 0.3), (0.75, 0.765), Finish::Chrome),
        side(rect!(1.2, 2.66, 0.93, 0.942), 0.008, Finish::Chrome),
        // Slots for the engine's air, its door, and the lamps on the wings.
        row(Part::Shell, 5, [0.075, 0.0, 0.0], &plate(View::Top, rect!(-0.165, -0.135, 2.95, 3.05), 0.006, Finish::Black)),
        rear_bumper(&[(0.33, 0.01), (0.34, 0.08), (0.41, 0.085), (0.42, 0.015)], 0.26, Finish::Chrome),
        rear(&[(0.48, 0.47), (0.57, 0.47), (0.57, 0.6), (0.525, 0.63), (0.48, 0.6)], 0.02, Finish::TailLamp),
        rear(rect!(-0.2, 0.2, 0.47, 0.57), 0.02, PLATE_WHITE),
        slab(Part::Shell, &[(3.86, 0.69), (3.86, 0.76), (3.93, 0.75), (4.0, 0.64)], (-0.06, 0.06), Finish::Chrome),
        // Uprights on the bumpers, and the indicators on the wings.
        slab(Part::FrontBumper, &[(-0.11, 0.31), (-0.11, 0.46), (-0.05, 0.48), (-0.03, 0.31)], (0.3, 0.35), Finish::Chrome),
        slab(Part::RearBumper, &[(4.18, 0.31), (4.18, 0.46), (4.12, 0.48), (4.1, 0.31)], (0.3, 0.35), Finish::Chrome),
        slab(Part::FrontBumper, &[(0.36, 0.7), (0.38, 0.745), (0.46, 0.76), (0.5, 0.7)], (0.5, 0.56), AMBER),
        drum(Part::Shell, [0.2, 0.27, 3.8], [0.2, 0.27, 4.12], 0.025, Finish::Chrome),
    ],
    // A thin board of painted metal, and ivory wherever a hand goes.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.052, 0.12),
        helm: Helm { radius: 0.2, thick: 0.0105, rim: [0.78, 0.73, 0.6], spokes: &[100.0, -100.0], spoke: 0.026, hub: 0.042, square: false },
        seats: Seats::Low,
        lever: Lever::Long,
        dash: [0.24, 0.46, 0.62],
        band: [0.26, 0.5, 0.68],
        lining: [0.8, 0.77, 0.68],
        seat: [0.74, 0.69, 0.58],
        leather: true,
        bright: [0.8, 0.76, 0.64],
        thin: true,
        tunnel: 0.12,
        inlays: &[
            Inlay::Vent((-0.08, 0.125), (0.09, 0.07)),
            Inlay::Plate((0.07, 0.125), (0.14, 0.05), [0.75, 0.71, 0.6]),
            Inlay::Vent((0.2, 0.125), (0.09, 0.07)),
            Inlay::Plate((0.45, 0.125), (0.3, 0.075), [0.3, 0.55, 0.73]),
            Inlay::Grip((0.45, 0.1), 0.2),
        ],
    },
    ..Blueprint::PLAIN
};
