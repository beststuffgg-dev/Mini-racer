//! Saloons: calm, with room for five.

use super::*;
use crate::blueprint::Line;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    // After the BMW 3 Series of the 1980s.
    built("alder", "Alder", Class::Saloon, &ALDER,
        Drive { mass: 1200.0, horsepower: 185.0, redline: 6800.0, grip: 1.36, top: 225.0, ..SALOON_DRIVE }),
    // After the Mercedes S-Class of the 1980s.
    built("magistrate", "Magistrate", Class::Saloon, &MAGISTRATE,
        Drive { mass: 1780.0, horsepower: 300.0, redline: 6000.0, pull: Pull::Low, grip: 1.42, stiff: 0.85, top: 250.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    // After the Ford Crown Victoria taxi of the 2000s.
    built("beacon", "Beacon Taxi", Class::Saloon, &BEACON,
        Drive { mass: 1850.0, horsepower: 225.0, redline: 5400.0, pull: Pull::Low, grip: 1.33, stiff: 0.8, brakes: 13.0, slip: 1.8, top: 205.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    // After the Mercedes 190E 2.5-16 Evolution II.
    built("corvel", "Corvel 2.5", Class::Saloon, &CORVEL,
        Drive { mass: 1340.0, horsepower: 238.0, redline: 7600.0, pull: Pull::High, grip: 1.44, downforce: 0.6, brakes: 14.8, top: 250.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    // After the Volvo 240 estate.
    built("sandover", "Sandover Estate", Class::Saloon, &SANDOVER,
        Drive { mass: 1400.0, horsepower: 215.0, redline: 6200.0, grip: 1.4, top: 215.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    // After the Lada 2105.
    built("linden", "Linden", Class::Saloon, &LINDEN,
        Drive { mass: 1000.0, horsepower: 165.0, redline: 7000.0, grip: 1.4, top: 200.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    // After the Ford Sierra Sapphire RS Cosworth.
    built("whimbrel", "Whimbrel ST", Class::Saloon, &WHIMBREL,
        Drive { mass: 1220.0, horsepower: 265.0, redline: 7000.0, grip: 1.49, downforce: 0.5, brakes: 15.4, stiff: 1.15, top: 250.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    // After the Rolls-Royce Silver Shadow.
    built("chancel", "Chancel", Class::Saloon, &CHANCEL,
        Drive { mass: 2110.0, horsepower: 300.0, redline: 5000.0, pull: Pull::Low, grip: 1.36, stiff: 0.75, brakes: 13.2, slip: 1.9, top: 210.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    // After the Mitsubishi Lancer Evolution VI.
    built("nightjar", "Nightjar Evo", Class::Saloon, &NIGHTJAR,
        Drive { mass: 1360.0, horsepower: 300.0, redline: 7200.0, front: 0.4, slip: 1.35, grip: 1.54, downforce: 1.0, brakes: 15.9, stiff: 1.2, top: 250.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    // After the BMW M5 of about 2000.
    built("tarn", "Tarn V8", Class::Saloon, &TARN,
        Drive { mass: 1795.0, horsepower: 400.0, redline: 7000.0, grip: 1.54, downforce: 0.7, brakes: 16.2, stiff: 1.2, slip: 1.9, top: 280.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
];

const AMBER: Finish = Finish::Plain([0.8, 0.34, 0.03]);
const NUMBER_PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const SLATE: Finish = Finish::Plain([0.16, 0.16, 0.17]);

/// Corners of a box, from its lower left to its upper right.
const fn rect(left: f32, low: f32, right: f32, high: f32) -> [(f32, f32); 4] {
    [(left, low), (right, low), (right, high), (left, high)]
}

const fn plate(view: View, outline: Line, raise: f32, finish: Finish) -> Detail {
    Detail::Plate {
        view,
        outline,
        raise,
        finish,
    }
}

/// Plates as seen from ahead, from behind, from the side and from above.
const fn front(outline: Line, raise: f32, finish: Finish) -> Detail {
    plate(View::Front, outline, raise, finish)
}

const fn rear(outline: Line, raise: f32, finish: Finish) -> Detail {
    plate(View::Rear, outline, raise, finish)
}

const fn side(outline: Line, raise: f32, finish: Finish) -> Detail {
    plate(View::Side, outline, raise, finish)
}

const fn top(outline: Line, raise: f32, finish: Finish) -> Detail {
    plate(View::Top, outline, raise, finish)
}

/// A round lamp that faces straight ahead or back.
const fn lamp(
    view: View,
    at: (f32, f32),
    radius: f32,
    raise: f32,
    finish: Finish,
    rim: Finish,
) -> Detail {
    Detail::Round {
        view,
        at,
        radius,
        raise,
        turned: 0.0,
        finish,
        rim,
    }
}

const fn bumper(view: View, profile: Line, wrap: f32, finish: Finish) -> Detail {
    Detail::Bumper {
        view,
        profile,
        wrap,
        finish,
    }
}

const fn slab(outline: Line, across: (f32, f32), finish: Finish) -> Detail {
    Detail::Slab {
        outline,
        across,
        finish,
    }
}

const fn row(count: u8, step: [f32; 3], of: &'static Detail) -> Detail {
    Detail::Row { count, step, of }
}

/// Eight corners round a middle, for small round lamps.
const fn disc(x: f32, y: f32, radius: f32) -> [(f32, f32); 8] {
    let (far, near) = (radius * 0.92, radius * 0.38);
    [
        (x - near, y - far),
        (x + near, y - far),
        (x + far, y - near),
        (x + far, y + near),
        (x + near, y + far),
        (x - near, y + far),
        (x - far, y + near),
        (x - far, y - near),
    ]
}

/// An exhaust pipe that ends at `end` from the nose.
const fn pipe(from_middle: f32, height: f32, end: f32, radius: f32) -> Detail {
    Detail::Drum {
        from: [from_middle, height, end - 0.3],
        to: [from_middle, height, end],
        radius,
        finish: Finish::Chrome,
    }
}

#[rustfmt::skip]
const ALDER: Blueprint = Blueprint {
    long: 4.33,
    wide: 1.65,
    high: 1.38,
    axles: [0.79, 3.36],
    wheel: [0.3, 0.2],
    tuck: 0.03,
    ride: 0.23,
    deck: &[(0.0, 0.725), (0.08, 0.75), (1.4, 0.9), (2.4, 0.915), (3.55, 0.935), (4.25, 0.92), (4.33, 0.9)],
    crown: 0.02,
    plan: &[(0.0, 0.765), (0.4, 0.795), (1.0, 0.812), (3.3, 0.812), (4.0, 0.785), (4.33, 0.755)],
    section: &[(0.0, 0.045), (0.25, 0.015), (0.62, 0.0), (0.7, 0.0), (0.76, 0.014), (1.0, 0.045)],
    // The nose leans forwards.
    nose: &[(0.23, 0.12), (0.4, 0.06), (0.55, 0.035), (0.7, 0.0), (0.75, 0.02)],
    tail: &[(0.23, 0.1), (0.4, 0.02), (0.6, 0.0), (0.92, 0.045)],
    corners: [0.06, 0.06],
    arch: 0.35,
    screens: [1.4, 3.56],
    roof: &[(1.93, 1.345), (2.15, 1.375), (2.6, 1.38), (3.08, 1.34)],
    roof_plan: &[(1.9, 0.57), (2.5, 0.575), (3.1, 0.55)],
    panes: &[
        [(1.63, 0.955), (2.34, 0.955), (2.34, 1.29), (1.97, 1.29)],
        [(2.42, 0.955), (3.24, 0.965), (3.03, 1.275), (2.42, 1.29)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.33, 2.38, 3.1],
    rims: Rims::Spokes(10),
    paint: [0.04, 0.13, 0.36],
    lamps: (0.57, 0.64),
    details: &[
        // Bumpers with a rubber strip, and the lip under the front one.
        (Part::FrontBumper, bumper(View::Front, &[(0.33, 0.02), (0.36, 0.07), (0.5, 0.075), (0.525, 0.02)], 0.42, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.43, 0.06), (0.455, 0.09), (0.48, 0.06)], 0.42, Finish::Black)),
        (Part::FrontBumper, bumper(View::Front, &[(0.19, 0.0), (0.217, 0.03), (0.25, 0.0)], 0.3, Finish::Paint)),
        (Part::FrontBumper, front(&rect(-0.44, 0.255, 0.44, 0.325), 0.012, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.5, 0.365, 0.7, 0.42), 0.085, AMBER)),
        // Four round lamps in a black band, with the two upright halves of the
        // grille between them.
        (Part::FrontBumper, front(&rect(-0.75, 0.55, 0.75, 0.725), 0.008, Finish::Black)),
        (Part::FrontBumper, row(3, [0.0, 0.042, 0.0], &front(&rect(0.13, 0.582, 0.35, 0.592), 0.014, SLATE))),
        (Part::FrontBumper, lamp(View::Front, (0.645, 0.638), 0.075, 0.03, Finish::HeadLamp, Finish::Black)),
        (Part::FrontBumper, lamp(View::Front, (0.455, 0.638), 0.07, 0.03, Finish::HeadLamp, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.006, 0.545, 0.112, 0.74), 0.035, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(0.02, 0.56, 0.098, 0.725), 0.042, Finish::Black)),
        (Part::FrontBumper, row(2, [0.026, 0.0, 0.0], &front(&rect(0.042, 0.56, 0.05, 0.725), 0.046, SLATE))),
        (Part::Shell, top(&[(-0.62, 1.34), (0.62, 1.34), (0.64, 1.41), (-0.64, 1.41)], 0.006, Finish::Black)),
        // Strips along the sides, black posts, and the kink of the rear posts.
        (Part::Shell, side(&rect(1.18, 0.5, 2.98, 0.535), 0.012, Finish::Black)),
        (Part::Shell, side(&rect(2.335, 0.95, 2.425, 1.292), 0.004, Finish::Black)),
        (Part::Shell, side(&rect(1.6, 0.932, 3.12, 0.952), 0.008, Finish::Black)),
        (Part::Shell, side(&[(3.04, 0.95), (3.29, 0.95), (3.17, 1.1), (3.13, 1.1)], 0.006, Finish::Paint)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.33, 0.02), (0.36, 0.07), (0.5, 0.075), (0.525, 0.02)], 0.42, Finish::Paint)),
        (Part::RearBumper, bumper(View::Rear, &[(0.43, 0.06), (0.455, 0.09), (0.48, 0.06)], 0.42, Finish::Black)),
        (Part::Shell, rear(&rect(-0.74, 0.6, 0.74, 0.795), 0.008, SLATE)),
        (Part::Shell, rear(&rect(0.31, 0.615, 0.725, 0.785), 0.018, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.52, 0.705, 0.727, 0.787), 0.024, AMBER)),
        (Part::Shell, rear(&rect(0.33, 0.625, 0.43, 0.69), 0.024, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.26, 0.635, 0.26, 0.755), 0.02, NUMBER_PLATE)),
        (Part::Shell, pipe(0.42, 0.24, 4.36, 0.032)),
    ],
    // Black and turned towards the driver, with grey cloth on the seats.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.056, 0.13),
        helm: Helm { radius: 0.182, thick: 0.015, rim: [0.06, 0.06, 0.065], spokes: &[180.0, 95.0, -95.0], spoke: 0.036, hub: 0.055, square: false },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.11, 0.11, 0.12],
        band: [0.08, 0.08, 0.085],
        lining: [0.6, 0.59, 0.56],
        seat: [0.36, 0.37, 0.39],
        leather: false,
        bright: [0.5, 0.5, 0.52],
        thin: false,
        tunnel: 0.2,
        inlays: &[
            Inlay::Vent((0.02, 0.105), (0.17, 0.04)),
            Inlay::Vent((0.58, 0.105), (0.11, 0.04)),
            Inlay::Vent((-0.6, 0.105), (0.09, 0.04)),
            Inlay::Plate((0.02, 0.165), (0.19, 0.05), [0.035, 0.035, 0.04]),
            Inlay::Screen((0.05, 0.157), (0.08, 0.016), [0.5, 0.2, 0.03]),
            Inlay::Knobs((0.02, 0.215), 3, 0.055),
            Inlay::Plate((0.38, 0.19), (0.36, 0.09), [0.13, 0.13, 0.14]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const MAGISTRATE: Blueprint = Blueprint {
    long: 5.0,
    wide: 1.82,
    high: 1.44,
    axles: [0.88, 3.815],
    wheel: [0.322, 0.215],
    tuck: 0.03,
    ride: 0.24,
    deck: &[(0.0, 0.79), (0.1, 0.82), (1.6, 0.935), (2.7, 0.955), (4.0, 0.975), (4.8, 0.91), (5.0, 0.88)],
    crown: 0.03,
    plan: &[(0.0, 0.83), (0.45, 0.875), (1.1, 0.9), (3.8, 0.9), (4.5, 0.865), (5.0, 0.81)],
    section: &[(0.0, 0.05), (0.2, 0.012), (0.43, 0.0), (0.45, 0.008), (0.75, 0.01), (0.92, 0.03), (1.0, 0.055)],
    nose: &[(0.24, 0.12), (0.45, 0.02), (0.55, 0.0), (0.8, 0.055)],
    tail: &[(0.24, 0.12), (0.45, 0.0), (0.6, 0.0), (0.88, 0.06)],
    corners: [0.12, 0.13],
    arch: 0.375,
    screens: [1.6, 4.1],
    roof: &[(2.26, 1.4), (2.55, 1.435), (3.0, 1.44), (3.52, 1.4)],
    roof_plan: &[(2.2, 0.62), (2.9, 0.63), (3.6, 0.6)],
    panes: &[
        [(1.88, 0.985), (2.67, 0.99), (2.67, 1.34), (2.31, 1.34)],
        [(2.76, 0.99), (3.46, 1.0), (3.46, 1.32), (2.76, 1.34)],
        [(3.5, 1.0), (3.68, 1.0), (3.53, 1.3), (3.5, 1.31)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.52, 2.715, 3.58],
    rims: Rims::Spokes(12),
    paint: [0.4, 0.37, 0.31],
    accent: [0.24, 0.225, 0.195],
    lamps: (0.6, 0.68),
    details: &[
        // Bumpers in the colour of the panels, with a bright strip on top.
        (Part::FrontBumper, bumper(View::Front, &[(0.25, 0.0), (0.33, 0.06), (0.52, 0.085), (0.545, 0.07)], 0.44, Finish::Accent)),
        (Part::FrontBumper, bumper(View::Front, &[(0.54, 0.02), (0.557, 0.095), (0.58, 0.02)], 0.44, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(-0.5, 0.31, 0.5, 0.39), 0.085, Finish::Black)),
        (Part::FrontBumper, front(&disc(0.62, 0.36, 0.05), 0.09, Finish::HeadLamp)),
        // The tall bright grille.
        (Part::FrontBumper, front(&[(-0.29, 0.585), (0.29, 0.585), (0.33, 0.835), (-0.33, 0.835)], 0.045, Finish::Chrome)),
        (Part::FrontBumper, front(&[(-0.262, 0.605), (0.262, 0.605), (0.295, 0.8), (-0.295, 0.8)], 0.052, Finish::Black)),
        (Part::FrontBumper, row(4, [0.0, 0.04, 0.0], &front(&rect(-0.272, 0.63, 0.272, 0.639), 0.058, Finish::Chrome))),
        (Part::FrontBumper, front(&rect(-0.008, 0.6, 0.008, 0.81), 0.062, Finish::Chrome)),
        // Lamps, with the indicators round the corners.
        (Part::FrontBumper, front(&[(0.32, 0.595), (0.805, 0.595), (0.795, 0.785), (0.345, 0.795)], 0.012, Finish::Chrome)),
        (Part::FrontBumper, front(&[(0.345, 0.61), (0.655, 0.61), (0.655, 0.77), (0.365, 0.78)], 0.022, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(0.675, 0.61), (0.8, 0.61), (0.79, 0.765), (0.675, 0.77)], 0.022, AMBER)),
        (Part::Shell, top(&[(-0.7, 1.52), (0.7, 1.52), (0.72, 1.59), (-0.72, 1.59)], 0.006, Finish::Black)),
        // Ribbed panels low on the doors, and bright lines around the windows.
        (Part::Shell, side(&rect(1.3, 0.27, 3.4, 0.53), 0.008, Finish::Accent)),
        (Part::Shell, side(&rect(1.28, 0.522, 3.42, 0.54), 0.013, Finish::Chrome)),
        (Part::Shell, side(&[(1.72, 0.947), (3.76, 0.985), (3.76, 0.998), (1.72, 0.96)], 0.01, Finish::Chrome)),
        (Part::Shell, side(&rect(2.67, 0.985, 2.76, 1.34), 0.004, Finish::Black)),
        // The tail, with ribs over its wide lamps.
        (Part::RearBumper, bumper(View::Rear, &[(0.25, 0.0), (0.33, 0.06), (0.52, 0.085), (0.545, 0.07)], 0.44, Finish::Accent)),
        (Part::RearBumper, bumper(View::Rear, &[(0.54, 0.02), (0.557, 0.095), (0.58, 0.02)], 0.44, Finish::Chrome)),
        (Part::Shell, rear(&[(0.3, 0.6), (0.79, 0.6), (0.77, 0.81), (0.36, 0.81)], 0.012, Finish::Black)),
        (Part::Shell, rear(&[(0.315, 0.61), (0.785, 0.61), (0.767, 0.8), (0.37, 0.8)], 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&[(0.56, 0.755), (0.773, 0.755), (0.768, 0.8), (0.56, 0.8)], 0.026, AMBER)),
        (Part::Shell, rear(&rect(0.33, 0.66, 0.47, 0.7), 0.026, NUMBER_PLATE)),
        (Part::Shell, row(2, [0.0, 0.06, 0.0], &rear(&rect(0.35, 0.65, 0.776, 0.66), 0.03, Finish::Black))),
        (Part::Shell, rear(&rect(-0.27, 0.63, 0.27, 0.75), 0.014, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.3, 0.765, 0.3, 0.785), 0.02, Finish::Chrome)),
        (Part::Shell, pipe(0.5, 0.25, 5.02, 0.034)),
    ],
    // Brown, with a band of dark wood, a large padded wheel and wide seats.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.058, 0.145),
        helm: Helm { radius: 0.2, thick: 0.0145, rim: [0.1, 0.075, 0.055], spokes: &[180.0, 100.0, -100.0], spoke: 0.06, hub: 0.07, square: true },
        seats: Seats::High,
        lever: Lever::Automatic,
        dash: [0.2, 0.145, 0.095],
        band: [0.3, 0.135, 0.05],
        lining: [0.66, 0.6, 0.5],
        seat: [0.52, 0.38, 0.22],
        leather: true,
        bright: [0.62, 0.62, 0.64],
        thin: false,
        tunnel: 0.24,
        inlays: &[
            Inlay::Vent((0.02, 0.1), (0.2, 0.035)),
            Inlay::Vent((0.58, 0.1), (0.1, 0.035)),
            Inlay::Vent((-0.6, 0.1), (0.09, 0.035)),
            Inlay::Plate((0.02, 0.16), (0.19, 0.045), [0.04, 0.04, 0.045]),
            Inlay::Knobs((0.02, 0.215), 5, 0.038),
            Inlay::Plate((0.38, 0.195), (0.36, 0.085), [0.23, 0.165, 0.11]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const BEACON: Blueprint = Blueprint {
    long: 5.35,
    wide: 1.98,
    high: 1.45,
    axles: [1.04, 3.95],
    wheel: [0.338, 0.225],
    tuck: 0.05,
    ride: 0.25,
    deck: &[(0.0, 0.78), (0.12, 0.82), (1.75, 0.95), (2.9, 0.965), (4.38, 1.01), (4.45, 0.99), (5.2, 0.965), (5.35, 0.92)],
    crown: 0.035,
    plan: &[(0.0, 0.89), (0.5, 0.95), (1.1, 0.98), (4.0, 0.98), (4.8, 0.945), (5.35, 0.88)],
    section: &[(0.0, 0.06), (0.2, 0.015), (0.5, 0.0), (0.75, 0.012), (0.92, 0.04), (1.0, 0.075)],
    nose: &[(0.25, 0.1), (0.4, 0.01), (0.55, 0.0), (0.8, 0.07)],
    tail: &[(0.25, 0.12), (0.45, 0.0), (0.6, 0.0), (0.95, 0.07)],
    corners: [0.2, 0.17],
    arch: 0.385,
    screens: [1.74, 4.45],
    roof: &[(2.5, 1.4), (2.85, 1.445), (3.3, 1.45), (3.84, 1.41)],
    roof_plan: &[(2.4, 0.66), (3.1, 0.67), (3.9, 0.64)],
    panes: &[
        [(2.08, 1.0), (2.9, 1.005), (2.9, 1.345), (2.57, 1.345)],
        [(3.0, 1.005), (3.86, 1.015), (3.7, 1.335), (3.0, 1.345)],
    ],
    frames: [0.05, 0.07],
    doors: &[1.68, 2.95, 3.84],
    rims: Rims::Steel,
    paint: [0.92, 0.6, 0.03],
    lamps: (0.66, 0.68),
    details: &[
        // Deep bumpers with a dark strip.
        (Part::FrontBumper, bumper(View::Front, &[(0.25, 0.0), (0.3, 0.05), (0.54, 0.07), (0.58, 0.02)], 0.5, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.45, 0.05), (0.455, 0.085), (0.505, 0.085), (0.51, 0.05)], 0.5, Finish::Black)),
        (Part::FrontBumper, front(&rect(-0.55, 0.29, 0.55, 0.375), 0.065, Finish::Black)),
        // The grille and the large lamps beside it.
        (Part::FrontBumper, front(&[(-0.37, 0.6), (0.37, 0.6), (0.4, 0.79), (-0.4, 0.79)], 0.022, Finish::Chrome)),
        (Part::FrontBumper, front(&[(-0.345, 0.62), (0.345, 0.62), (0.37, 0.77), (-0.37, 0.77)], 0.028, Finish::Black)),
        (Part::FrontBumper, row(2, [0.0, 0.05, 0.0], &front(&rect(-0.35, 0.665, 0.35, 0.675), 0.034, Finish::Chrome))),
        (Part::FrontBumper, front(&[(0.42, 0.595), (0.9, 0.595), (0.88, 0.775), (0.45, 0.785)], 0.012, Finish::Black)),
        (Part::FrontBumper, front(&[(0.435, 0.61), (0.765, 0.61), (0.765, 0.765), (0.46, 0.772)], 0.022, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(0.78, 0.61), (0.892, 0.61), (0.875, 0.762), (0.78, 0.765)], 0.022, AMBER)),
        (Part::Shell, top(&[(-0.76, 1.65), (0.76, 1.65), (0.78, 1.73), (-0.78, 1.73)], 0.006, Finish::Black)),
        // A strip and a band of squares along the doors.
        (Part::Shell, side(&rect(1.5, 0.5, 3.5, 0.545), 0.012, Finish::Black)),
        (Part::Shell, row(7, [0.22, 0.0, 0.0], &side(&rect(1.75, 0.63, 1.86, 0.69), 0.004, Finish::Black))),
        (Part::Shell, row(7, [0.22, 0.0, 0.0], &side(&rect(1.86, 0.69, 1.97, 0.75), 0.004, Finish::Black))),
        (Part::Shell, side(&rect(2.895, 1.0, 3.005, 1.347), 0.004, Finish::Black)),
        (Part::Shell, side(&[(1.95, 0.962), (3.95, 0.992), (3.95, 1.01), (1.95, 0.98)], 0.01, Finish::Black)),
        // The sign on the roof, which is not lit.
        (Part::Shell, slab(&[(2.86, 1.43), (3.2, 1.43), (3.2, 1.455), (2.86, 1.455)], (-0.3, 0.3), Finish::Black)),
        (Part::Shell, slab(&[(2.88, 1.45), (3.18, 1.45), (3.08, 1.61), (2.98, 1.61)], (-0.27, 0.27), Finish::Plain([0.85, 0.83, 0.74]))),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.27, 0.0), (0.32, 0.05), (0.56, 0.08), (0.6, 0.02)], 0.5, Finish::Paint)),
        (Part::RearBumper, bumper(View::Rear, &[(0.47, 0.05), (0.475, 0.095), (0.525, 0.095), (0.53, 0.05)], 0.5, Finish::Black)),
        (Part::Shell, rear(&[(0.4, 0.66), (0.89, 0.66), (0.86, 0.87), (0.4, 0.87)], 0.012, Finish::Black)),
        (Part::Shell, rear(&[(0.415, 0.675), (0.875, 0.675), (0.85, 0.855), (0.415, 0.855)], 0.022, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.42, 0.68, 0.52, 0.85), 0.028, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.4, 0.82, 0.4, 0.87), 0.016, Finish::Chrome)),
        (Part::Shell, rear(&rect(-0.17, 0.68, 0.17, 0.79), 0.012, NUMBER_PLATE)),
        (Part::Shell, pipe(0.55, 0.26, 5.36, 0.032)),
    ],
    // Wide and grey, with a bench, a lever on the column and the fare meter.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.055, 0.14),
        helm: Helm { radius: 0.195, thick: 0.015, rim: [0.2, 0.2, 0.21], spokes: &[180.0, 97.0, -97.0], spoke: 0.055, hub: 0.072, square: true },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.27, 0.27, 0.285],
        band: [0.2, 0.2, 0.21],
        lining: [0.58, 0.58, 0.57],
        seat: [0.2, 0.23, 0.29],
        leather: true,
        bright: [0.55, 0.55, 0.57],
        thin: false,
        tunnel: 0.0,
        inlays: &[
            Inlay::Vent((0.0, 0.11), (0.2, 0.04)),
            Inlay::Vent((0.58, 0.11), (0.11, 0.04)),
            Inlay::Vent((-0.6, 0.11), (0.1, 0.04)),
            Inlay::Plate((0.04, 0.165), (0.2, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.04, 0.215), 4, 0.042),
            Inlay::Screen((0.24, 0.115), (0.09, 0.035), [0.75, 0.08, 0.03]),
            Inlay::Plate((0.42, 0.19), (0.32, 0.085), [0.3, 0.3, 0.315]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const CORVEL: Blueprint = Blueprint {
    long: 4.54,
    wide: 1.74,
    high: 1.345,
    axles: [0.86, 3.525],
    wheel: [0.317, 0.245],
    tuck: 0.0,
    ride: 0.19,
    deck: &[(0.0, 0.72), (0.1, 0.75), (1.48, 0.875), (2.5, 0.895), (3.7, 0.945), (4.45, 0.95), (4.54, 0.93)],
    crown: 0.025,
    plan: &[(0.0, 0.77), (0.4, 0.81), (1.0, 0.825), (3.5, 0.825), (4.1, 0.785), (4.54, 0.73)],
    section: &[(0.0, 0.02), (0.25, 0.0), (0.47, 0.0), (0.49, 0.014), (0.75, 0.012), (0.92, 0.03), (1.0, 0.05)],
    nose: &[(0.19, 0.06), (0.35, 0.0), (0.5, 0.0), (0.75, 0.055)],
    tail: &[(0.19, 0.1), (0.4, 0.0), (0.55, 0.0), (0.93, 0.04)],
    corners: [0.12, 0.1],
    arch: 0.365,
    flare: [0.06, 0.065],
    boxy: true,
    screens: [1.46, 3.78],
    roof: &[(2.07, 1.305), (2.35, 1.34), (2.7, 1.345), (3.2, 1.3)],
    roof_plan: &[(2.0, 0.575), (2.6, 0.58), (3.3, 0.55)],
    panes: &[
        [(1.72, 0.925), (2.44, 0.93), (2.44, 1.25), (2.12, 1.25)],
        [(2.52, 0.93), (3.3, 0.95), (3.1, 1.235), (2.52, 1.25)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.38, 2.48, 3.2],
    rims: Rims::Spokes(6),
    paint: [0.055, 0.065, 0.1],
    accent: [0.1, 0.105, 0.125],
    lamps: (0.57, 0.625),
    details: &[
        // The deep front with its lip and ducts.
        (Part::FrontBumper, bumper(View::Front, &[(0.19, 0.0), (0.24, 0.04), (0.45, 0.05), (0.49, 0.01)], 0.42, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.15, 0.0), (0.155, 0.1), (0.190, 0.1), (0.2, 0.0)], 0.3, Finish::Black)),
        (Part::FrontBumper, front(&rect(-0.45, 0.235, 0.45, 0.345), 0.055, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.5, 0.26, 0.72, 0.36), 0.055, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.53, 0.275, 0.69, 0.345), 0.062, Finish::HeadLamp)),
        // The bright grille between square lamps.
        (Part::FrontBumper, front(&[(-0.265, 0.53), (0.265, 0.53), (0.305, 0.755), (-0.305, 0.755)], 0.04, Finish::Chrome)),
        (Part::FrontBumper, front(&[(-0.24, 0.548), (0.24, 0.548), (0.274, 0.725), (-0.274, 0.725)], 0.047, Finish::Black)),
        (Part::FrontBumper, row(4, [0.0, 0.037, 0.0], &front(&rect(-0.25, 0.572, 0.25, 0.58), 0.053, Finish::Chrome))),
        (Part::FrontBumper, front(&rect(-0.007, 0.545, 0.007, 0.735), 0.057, Finish::Chrome)),
        (Part::FrontBumper, front(&[(0.29, 0.535), (0.75, 0.535), (0.735, 0.7), (0.315, 0.715)], 0.012, Finish::Black)),
        (Part::FrontBumper, front(&[(0.31, 0.55), (0.6, 0.55), (0.6, 0.69), (0.33, 0.7)], 0.022, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(0.62, 0.55), (0.74, 0.55), (0.726, 0.685), (0.62, 0.69)], 0.022, AMBER)),
        (Part::Shell, top(&[(-0.62, 1.38), (0.62, 1.38), (0.64, 1.45), (-0.64, 1.45)], 0.006, Finish::Black)),
        // Panels low on the doors, sills, and the line under the windows.
        (Part::Shell, side(&rect(1.27, 0.24, 3.1, 0.51), 0.012, Finish::Accent)),
        (Part::Shell, slab(&[(1.25, 0.15), (3.14, 0.15), (3.14, 0.25), (1.25, 0.25)], (0.78, 0.86), Finish::Paint)),
        (Part::Shell, side(&[(1.6, 0.89), (3.4, 0.927), (3.4, 0.942), (1.6, 0.905)], 0.008, Finish::Black)),
        (Part::Shell, side(&rect(2.435, 0.925, 2.525, 1.252), 0.004, Finish::Black)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.19, 0.0), (0.24, 0.05), (0.47, 0.06), (0.51, 0.01)], 0.42, Finish::Paint)),
        (Part::Shell, rear(&[(0.33, 0.58), (0.735, 0.58), (0.71, 0.79), (0.38, 0.79)], 0.012, Finish::Black)),
        (Part::Shell, rear(&[(0.345, 0.592), (0.725, 0.592), (0.703, 0.778), (0.39, 0.778)], 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&[(0.53, 0.735), (0.708, 0.735), (0.703, 0.778), (0.53, 0.778)], 0.026, AMBER)),
        (Part::Shell, row(3, [0.0, 0.042, 0.0], &rear(&rect(0.37, 0.632, 0.715, 0.641), 0.03, Finish::Black))),
        (Part::Shell, rear(&rect(-0.27, 0.62, 0.27, 0.74), 0.014, NUMBER_PLATE)),
        (Part::Shell, pipe(0.42, 0.2, 4.6, 0.04)),
        // The tall wing on its two curved ends, the flap on the boot, and the
        // small spoiler over the rear window.
        (Part::Wing, slab(&[(4.16, 1.24), (4.24, 1.275), (4.6, 1.31), (4.62, 1.29), (4.3, 1.235)], (-0.74, 0.74), Finish::Paint)),
        (Part::Wing, slab(&[(3.98, 0.93), (4.3, 0.93), (4.42, 1.1), (4.62, 1.25), (4.63, 1.315), (4.22, 1.28), (4.12, 1.22)], (0.7, 0.745), Finish::Paint)),
        (Part::Wing, slab(&[(4.28, 0.94), (4.36, 0.985), (4.62, 1.06), (4.63, 1.045), (4.5, 0.94)], (-0.66, 0.66), Finish::Paint)),
        (Part::Wing, slab(&[(3.1, 1.29), (3.16, 1.335), (3.4, 1.315), (3.4, 1.3), (3.22, 1.28)], (-0.5, 0.5), Finish::Paint)),
    ],
    // Black and plain, with three more dials low in the middle and tight seats.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.057, 0.14),
        helm: Helm { radius: 0.185, thick: 0.0165, rim: [0.05, 0.05, 0.055], spokes: &[125.0, -125.0, 78.0, -78.0], spoke: 0.04, hub: 0.062, square: true },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.1, 0.1, 0.11],
        band: [0.05, 0.05, 0.055],
        lining: [0.5, 0.5, 0.5],
        seat: [0.12, 0.12, 0.135],
        leather: true,
        bright: [0.5, 0.5, 0.53],
        thin: false,
        tunnel: 0.23,
        inlays: &[
            Inlay::Vent((0.02, 0.1), (0.2, 0.035)),
            Inlay::Vent((0.58, 0.1), (0.1, 0.035)),
            Inlay::Vent((-0.6, 0.1), (0.09, 0.035)),
            Inlay::Plate((0.02, 0.15), (0.19, 0.04), [0.03, 0.03, 0.035]),
            Inlay::Dial((-0.05, 0.21), 0.027),
            Inlay::Dial((0.02, 0.21), 0.027),
            Inlay::Dial((0.09, 0.21), 0.027),
            Inlay::Plate((0.38, 0.195), (0.36, 0.085), [0.13, 0.13, 0.14]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const SANDOVER: Blueprint = Blueprint {
    long: 4.79,
    wide: 1.71,
    high: 1.46,
    axles: [0.88, 3.53],
    wheel: [0.312, 0.19],
    tuck: 0.05,
    ride: 0.25,
    deck: &[(0.0, 0.79), (0.1, 0.815), (1.6, 0.935), (2.6, 0.945), (4.79, 0.96)],
    crown: 0.03,
    plan: &[(0.0, 0.8), (0.4, 0.835), (1.0, 0.848), (3.9, 0.848), (4.79, 0.815)],
    section: &[(0.0, 0.05), (0.2, 0.015), (0.5, 0.0), (0.72, 0.0), (0.78, 0.012), (1.0, 0.05)],
    nose: &[(0.25, 0.1), (0.45, 0.02), (0.6, 0.0), (0.8, 0.035)],
    tail: &[(0.25, 0.08), (0.45, 0.0), (0.75, 0.0), (0.96, 0.03)],
    corners: [0.05, 0.04],
    arch: 0.36,
    screens: [1.62, 4.76],
    roof: &[(2.2, 1.415), (2.5, 1.45), (3.2, 1.46), (4.1, 1.455), (4.56, 1.43)],
    roof_plan: &[(2.1, 0.61), (3.0, 0.62), (4.5, 0.61)],
    panes: &[
        [(1.88, 0.98), (2.62, 0.985), (2.62, 1.355), (2.25, 1.355)],
        [(2.71, 0.985), (3.4, 0.99), (3.4, 1.36), (2.71, 1.36)],
        [(3.5, 0.99), (4.6, 0.995), (4.48, 1.345), (3.5, 1.36)],
    ],
    frames: [0.045, 0.07],
    doors: &[1.55, 2.665, 3.45],
    rims: Rims::Spokes(5),
    paint: [0.3, 0.03, 0.035],
    lamps: (0.53, 0.68),
    details: &[
        // Heavy black bumpers with a bright strip.
        (Part::FrontBumper, bumper(View::Front, &[(0.36, 0.02), (0.37, 0.1), (0.53, 0.11), (0.545, 0.02)], 0.46, Finish::Black)),
        (Part::FrontBumper, bumper(View::Front, &[(0.485, 0.1), (0.487, 0.118), (0.507, 0.118), (0.509, 0.1)], 0.46, Finish::Chrome)),
        (Part::FrontBumper, bumper(View::Front, &[(0.21, 0.0), (0.215, 0.03), (0.260, 0.03), (0.27, 0.0)], 0.3, Finish::Black)),
        // The grille with its slanting bar, and large lamps.
        (Part::FrontBumper, front(&rect(-0.36, 0.575, 0.36, 0.805), 0.03, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(-0.338, 0.595, 0.338, 0.785), 0.036, Finish::Black)),
        (Part::FrontBumper, row(7, [0.084, 0.0, 0.0], &front(&rect(-0.257, 0.595, -0.247, 0.785), 0.041, SLATE))),
        (Part::FrontBumper, front(&[(-0.2, 0.785), (-0.165, 0.785), (0.2, 0.595), (0.165, 0.595)], 0.046, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(0.375, 0.58, 0.79, 0.785), 0.01, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(0.39, 0.595, 0.665, 0.77), 0.02, Finish::HeadLamp)),
        (Part::FrontBumper, front(&rect(0.68, 0.595, 0.785, 0.77), 0.02, AMBER)),
        (Part::Shell, top(&[(-0.66, 1.53), (0.66, 1.53), (0.68, 1.6), (-0.68, 1.6)], 0.006, Finish::Black)),
        // Strips along the sides, black posts and rails on the roof.
        (Part::Shell, side(&rect(1.28, 0.55, 3.12, 0.585), 0.014, Finish::Black)),
        (Part::Shell, side(&rect(3.93, 0.55, 4.3, 0.585), 0.014, Finish::Black)),
        (Part::Shell, side(&rect(2.615, 0.975, 2.715, 1.362), 0.004, Finish::Black)),
        (Part::Shell, side(&rect(3.395, 0.98, 3.505, 1.362), 0.004, Finish::Black)),
        (Part::Shell, side(&[(1.75, 0.948), (4.6, 0.963), (4.6, 0.98), (1.75, 0.965)], 0.008, Finish::Black)),
        (Part::Shell, slab(&[(2.6, 1.47), (4.3, 1.47), (4.3, 1.495), (2.6, 1.495)], (0.54, 0.57), Finish::Black)),
        (Part::Shell, row(3, [0.0, 0.0, 0.75], &Detail::Block { at: [0.555, 1.45, 2.7], size: [0.03, 0.06, 0.06], tip: 0.0, finish: Finish::Black })),
        // The upright tail with its tall lamps.
        (Part::RearBumper, bumper(View::Rear, &[(0.36, 0.02), (0.37, 0.09), (0.53, 0.1), (0.545, 0.02)], 0.46, Finish::Black)),
        (Part::RearBumper, bumper(View::Rear, &[(0.485, 0.09), (0.487, 0.108), (0.507, 0.108), (0.509, 0.09)], 0.46, Finish::Chrome)),
        (Part::Shell, rear(&rect(0.6, 0.57, 0.805, 0.935), 0.01, Finish::Black)),
        (Part::Shell, rear(&rect(0.612, 0.582, 0.798, 0.925), 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.612, 0.75, 0.798, 0.835), 0.026, AMBER)),
        (Part::Shell, rear(&rect(0.612, 0.67, 0.798, 0.735), 0.026, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.27, 0.62, 0.27, 0.74), 0.012, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.3, 0.76, 0.3, 0.785), 0.02, Finish::Black)),
        (Part::Shell, pipe(0.5, 0.25, 4.8, 0.03)),
    ],
    // A tall square dashboard, a thin wheel with a wide pad, and tan seats.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.06, 0.15),
        helm: Helm { radius: 0.198, thick: 0.014, rim: [0.07, 0.065, 0.06], spokes: &[180.0, 90.0, -90.0], spoke: 0.06, hub: 0.07, square: true },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.13, 0.12, 0.115],
        band: [0.09, 0.085, 0.08],
        lining: [0.6, 0.57, 0.5],
        seat: [0.45, 0.25, 0.11],
        leather: true,
        bright: [0.6, 0.6, 0.62],
        thin: false,
        tunnel: 0.18,
        inlays: &[
            Inlay::Vent((-0.03, 0.11), (0.1, 0.055)),
            Inlay::Vent((0.09, 0.11), (0.1, 0.055)),
            Inlay::Vent((0.58, 0.11), (0.1, 0.055)),
            Inlay::Plate((0.03, 0.175), (0.19, 0.05), [0.04, 0.04, 0.045]),
            Inlay::Knobs((0.03, 0.225), 4, 0.045),
            Inlay::Plate((0.4, 0.195), (0.34, 0.09), [0.16, 0.145, 0.135]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const LINDEN: Blueprint = Blueprint {
    long: 4.13,
    wide: 1.62,
    high: 1.44,
    axles: [0.7, 3.12],
    wheel: [0.292, 0.175],
    tuck: 0.05,
    ride: 0.25,
    deck: &[(0.0, 0.79), (0.06, 0.81), (1.3, 0.91), (2.3, 0.92), (3.35, 0.93), (4.07, 0.915), (4.13, 0.9)],
    crown: 0.02,
    plan: &[(0.0, 0.76), (0.3, 0.785), (0.9, 0.8), (3.2, 0.8), (3.8, 0.775), (4.13, 0.755)],
    section: &[(0.0, 0.05), (0.22, 0.015), (0.55, 0.0), (0.72, 0.0), (0.76, 0.016), (1.0, 0.04)],
    nose: &[(0.25, 0.1), (0.45, 0.03), (0.6, 0.0), (0.8, 0.01)],
    tail: &[(0.25, 0.1), (0.45, 0.02), (0.6, 0.0), (0.9, 0.02)],
    corners: [0.03, 0.03],
    arch: 0.335,
    screens: [1.3, 3.42],
    roof: &[(1.74, 1.4), (2.05, 1.435), (2.5, 1.44), (3.04, 1.4)],
    roof_plan: &[(1.7, 0.58), (2.4, 0.585), (3.1, 0.565)],
    panes: &[
        [(1.53, 0.955), (2.2, 0.96), (2.2, 1.34), (1.79, 1.34)],
        [(2.28, 0.96), (3.0, 0.965), (2.92, 1.33), (2.28, 1.34)],
    ],
    frames: [0.045, 0.065],
    doors: &[1.22, 2.24, 2.97],
    rims: Rims::Steel,
    paint: [0.36, 0.46, 0.26],
    lamps: (0.55, 0.68),
    details: &[
        // Flat bright bumpers with black ends and a black strip.
        (Part::FrontBumper, bumper(View::Front, &[(0.36, 0.02), (0.365, 0.08), (0.49, 0.08), (0.495, 0.02)], 0.3, Finish::Chrome)),
        (Part::FrontBumper, bumper(View::Front, &[(0.41, 0.07), (0.412, 0.092), (0.445, 0.092), (0.447, 0.07)], 0.32, Finish::Black)),
        (Part::FrontBumper, front(&rect(-0.4, 0.27, 0.4, 0.33), 0.012, Finish::Black)),
        // One black band with the square lamps in it.
        (Part::FrontBumper, front(&rect(-0.755, 0.565, 0.755, 0.79), 0.01, Finish::Black)),
        (Part::FrontBumper, row(5, [0.0, 0.037, 0.0], &front(&rect(-0.39, 0.595, 0.39, 0.609), 0.018, SLATE))),
        (Part::FrontBumper, front(&rect(0.415, 0.58, 0.65, 0.775), 0.02, Finish::HeadLamp)),
        (Part::FrontBumper, front(&rect(0.665, 0.58, 0.75, 0.775), 0.02, AMBER)),
        (Part::Shell, top(&[(-0.6, 1.22), (0.6, 1.22), (0.62, 1.29), (-0.62, 1.29)], 0.006, Finish::Black)),
        // The small front window, the posts, and a strip along the sides.
        (Part::Shell, side(&[(1.72, 0.95), (1.745, 0.95), (1.865, 1.342), (1.84, 1.342)], 0.006, Finish::Black)),
        (Part::Shell, side(&[(1.42, 0.928), (3.1, 0.944), (3.1, 0.958), (1.42, 0.942)], 0.008, Finish::Chrome)),
        (Part::Shell, side(&rect(1.06, 0.555, 2.76, 0.58), 0.012, Finish::Black)),
        (Part::Shell, side(&rect(3.1, 1.02, 3.17, 1.13), 0.006, Finish::Black)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.36, 0.02), (0.365, 0.08), (0.49, 0.08), (0.495, 0.02)], 0.3, Finish::Chrome)),
        (Part::RearBumper, bumper(View::Rear, &[(0.41, 0.07), (0.412, 0.092), (0.445, 0.092), (0.447, 0.07)], 0.32, Finish::Black)),
        (Part::Shell, rear(&rect(0.35, 0.575, 0.745, 0.795), 0.01, Finish::Black)),
        (Part::Shell, rear(&rect(0.362, 0.587, 0.735, 0.783), 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.61, 0.587, 0.737, 0.783), 0.026, AMBER)),
        (Part::Shell, rear(&rect(0.362, 0.587, 0.45, 0.783), 0.026, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.26, 0.61, 0.26, 0.73), 0.012, NUMBER_PLATE)),
        (Part::Shell, pipe(0.4, 0.25, 4.15, 0.024)),
    ],
    // Thin plastic over an open shelf, a large thin wheel and brown seats.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.054, 0.125),
        helm: Helm { radius: 0.198, thick: 0.0115, rim: [0.05, 0.05, 0.05], spokes: &[90.0, -90.0], spoke: 0.045, hub: 0.055, square: true },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.1, 0.095, 0.09],
        band: [0.2, 0.19, 0.17],
        lining: [0.68, 0.66, 0.58],
        seat: [0.32, 0.16, 0.08],
        leather: true,
        bright: [0.62, 0.62, 0.6],
        thin: true,
        tunnel: 0.1,
        inlays: &[
            Inlay::Vent((-0.02, 0.11), (0.09, 0.04)),
            Inlay::Vent((0.09, 0.11), (0.09, 0.04)),
            Inlay::Plate((0.4, 0.115), (0.3, 0.05), [0.13, 0.125, 0.12]),
            Inlay::Knobs((0.03, 0.17), 4, 0.04),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const WHIMBREL: Blueprint = Blueprint {
    long: 4.49,
    wide: 1.7,
    high: 1.375,
    axles: [0.83, 3.44],
    wheel: [0.3, 0.21],
    tuck: 0.02,
    ride: 0.2,
    deck: &[(0.0, 0.665), (0.1, 0.71), (0.6, 0.795), (1.4, 0.89), (2.5, 0.915), (3.7, 0.96), (4.4, 0.95), (4.49, 0.92)],
    crown: 0.035,
    plan: &[(0.0, 0.73), (0.35, 0.8), (0.9, 0.835), (3.4, 0.838), (4.0, 0.81), (4.49, 0.74)],
    section: &[(0.0, 0.03), (0.2, 0.0), (0.45, 0.0), (0.6, 0.006), (0.8, 0.02), (1.0, 0.06)],
    nose: &[(0.2, 0.08), (0.32, 0.0), (0.48, 0.0), (0.7, 0.1)],
    tail: &[(0.2, 0.1), (0.4, 0.0), (0.55, 0.0), (0.93, 0.06)],
    corners: [0.2, 0.15],
    arch: 0.35,
    flare: [0.022, 0.022],
    screens: [1.38, 3.8],
    roof: &[(2.12, 1.325), (2.4, 1.365), (2.75, 1.375), (3.18, 1.325)],
    roof_plan: &[(2.0, 0.57), (2.6, 0.58), (3.2, 0.55)],
    panes: &[
        [(1.68, 0.94), (2.44, 0.945), (2.44, 1.27), (2.13, 1.265)],
        [(2.52, 0.945), (3.34, 0.97), (3.08, 1.255), (2.52, 1.27)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.35, 2.48, 3.22],
    rims: Rims::Spokes(16),
    paint: [0.2, 0.29, 0.41],
    lamps: (0.58, 0.625),
    details: &[
        // The front: slim lamps with a slot between, and a wide mouth below.
        (Part::FrontBumper, bumper(View::Front, &[(0.2, 0.0), (0.24, 0.04), (0.46, 0.055), (0.51, 0.01)], 0.44, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.165, 0.0), (0.170, 0.075), (0.205, 0.075), (0.215, 0.0)], 0.3, Finish::Black)),
        (Part::FrontBumper, front(&[(-0.42, 0.25), (0.42, 0.25), (0.4, 0.4), (-0.4, 0.4)], 0.06, Finish::Black)),
        (Part::FrontBumper, row(2, [0.0, 0.05, 0.0], &front(&rect(-0.4, 0.29, 0.4, 0.3), 0.066, SLATE))),
        (Part::FrontBumper, front(&rect(0.46, 0.26, 0.68, 0.37), 0.06, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.475, 0.275, 0.6, 0.355), 0.082, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(-0.32, 0.56), (0.32, 0.56), (0.32, 0.67), (-0.32, 0.67)], 0.008, Finish::Black)),
        (Part::FrontBumper, front(&[(-0.32, 0.605), (0.32, 0.605), (0.32, 0.67), (-0.32, 0.67)], 0.016, Finish::Paint)),
        (Part::FrontBumper, front(&[(0.32, 0.535), (0.755, 0.545), (0.745, 0.69), (0.33, 0.69)], 0.01, Finish::Black)),
        (Part::FrontBumper, front(&[(0.335, 0.548), (0.64, 0.556), (0.64, 0.679), (0.345, 0.678)], 0.024, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(0.652, 0.557), (0.75, 0.559), (0.74, 0.679), (0.652, 0.679)], 0.036, AMBER)),
        (Part::Shell, top(&[(-0.62, 1.3), (0.62, 1.3), (0.64, 1.37), (-0.64, 1.37)], 0.006, Finish::Black)),
        // Strips, sills and dark window frames.
        (Part::Shell, side(&rect(1.22, 0.49, 3.05, 0.525), 0.012, Finish::Black)),
        (Part::Shell, slab(&[(1.2, 0.17), (3.06, 0.17), (3.06, 0.26), (1.2, 0.26)], (0.78, 0.85), Finish::Paint)),
        (Part::Shell, side(&rect(2.435, 0.94, 2.525, 1.272), 0.004, Finish::Black)),
        (Part::Shell, side(&[(1.55, 0.905), (3.5, 0.948), (3.5, 0.965), (1.55, 0.922)], 0.008, Finish::Black)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.2, 0.0), (0.25, 0.05), (0.49, 0.06), (0.54, 0.01)], 0.44, Finish::Paint)),
        (Part::RearBumper, bumper(View::Rear, &[(0.48, 0.05), (0.483, 0.07), (0.51, 0.07), (0.513, 0.04)], 0.44, Finish::Black)),
        (Part::Shell, rear(&[(0.36, 0.6), (0.755, 0.6), (0.735, 0.8), (0.36, 0.8)], 0.01, Finish::Black)),
        (Part::Shell, rear(&[(0.372, 0.612), (0.745, 0.612), (0.727, 0.788), (0.372, 0.788)], 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&[(0.54, 0.7), (0.738, 0.7), (0.727, 0.788), (0.54, 0.788)], 0.026, AMBER)),
        (Part::Shell, rear(&rect(0.38, 0.62, 0.48, 0.69), 0.026, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.27, 0.63, 0.27, 0.75), 0.012, NUMBER_PLATE)),
        (Part::Shell, pipe(0.45, 0.21, 4.55, 0.042)),
        (Part::Wing, slab(&[(4.12, 0.945), (4.22, 1.0), (4.52, 1.045), (4.54, 1.025), (4.46, 0.94)], (-0.68, 0.68), Finish::Paint)),
        (Part::Wing, slab(&[(4.36, 1.022), (4.4, 1.032), (4.53, 1.052), (4.545, 1.03)], (-0.66, 0.66), Finish::Black)),
    ],
    // Dark grey and wrapped round the driver, with deep grey sports seats.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.052, 0.125),
        helm: Helm { radius: 0.182, thick: 0.017, rim: [0.06, 0.06, 0.07], spokes: &[180.0, 88.0, -88.0], spoke: 0.042, hub: 0.055, square: false },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.17, 0.175, 0.19],
        band: [0.1, 0.105, 0.115],
        lining: [0.55, 0.55, 0.55],
        seat: [0.27, 0.29, 0.34],
        leather: false,
        bright: [0.5, 0.5, 0.54],
        thin: false,
        tunnel: 0.2,
        inlays: &[
            Inlay::Vent((0.03, 0.105), (0.19, 0.045)),
            Inlay::Vent((0.58, 0.105), (0.11, 0.045)),
            Inlay::Plate((0.03, 0.17), (0.19, 0.055), [0.04, 0.04, 0.045]),
            Inlay::Screen((0.05, 0.162), (0.08, 0.018), [0.1, 0.45, 0.2]),
            Inlay::Knobs((0.03, 0.222), 3, 0.055),
            Inlay::Plate((0.39, 0.19), (0.34, 0.09), [0.2, 0.205, 0.22]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const CHANCEL: Blueprint = Blueprint {
    long: 5.17,
    wide: 1.8,
    high: 1.52,
    axles: [0.88, 3.915],
    wheel: [0.355, 0.205],
    tuck: 0.05,
    ride: 0.26,
    deck: &[(0.0, 0.9), (0.08, 0.925), (1.75, 1.0), (2.9, 1.0), (3.5, 1.01), (4.15, 1.012), (4.22, 0.99), (5.0, 0.91), (5.17, 0.86)],
    haunch: &[(2.8, 0.0), (3.5, 0.012), (4.4, 0.012), (5.17, 0.0)],
    crown: 0.035,
    plan: &[(0.0, 0.83), (0.4, 0.865), (1.1, 0.885), (4.0, 0.885), (4.7, 0.855), (5.17, 0.79)],
    section: &[(0.0, 0.04), (0.15, 0.01), (0.5, 0.0), (0.75, 0.002), (0.92, 0.02), (1.0, 0.045)],
    nose: &[(0.26, 0.12), (0.5, 0.02), (0.65, 0.0), (0.9, 0.02)],
    tail: &[(0.26, 0.12), (0.45, 0.01), (0.6, 0.0), (0.86, 0.05)],
    corners: [0.08, 0.13],
    arch: 0.39,
    screens: [1.8, 4.22],
    roof: &[(2.34, 1.475), (2.65, 1.515), (3.1, 1.52), (3.74, 1.475)],
    roof_plan: &[(2.2, 0.62), (3.0, 0.63), (3.8, 0.61)],
    panes: &[
        [(2.05, 1.035), (2.79, 1.04), (2.79, 1.41), (2.4, 1.405)],
        [(2.83, 1.04), (3.68, 1.045), (3.55, 1.4), (2.83, 1.41)],
    ],
    frames: [0.045, 0.075],
    doors: &[1.72, 2.81, 3.74],
    rims: Rims::Steel,
    classic: true,
    paint: [0.035, 0.14, 0.095],
    lamps: (0.63, 0.735),
    details: &[
        // Bright bumpers with uprights.
        (Part::FrontBumper, bumper(View::Front, &[(0.38, 0.02), (0.4, 0.09), (0.5, 0.1), (0.53, 0.02)], 0.44, Finish::Chrome)),
        (Part::FrontBumper, slab(&[(-0.14, 0.36), (0.0, 0.36), (0.0, 0.58), (-0.1, 0.58)], (0.33, 0.39), Finish::Chrome)),
        (Part::FrontBumper, front(&rect(-0.5, 0.29, 0.5, 0.36), 0.012, Finish::Black)),
        // The upright grille like the front of a temple.
        (Part::FrontBumper, slab(&[(-0.06, 0.55), (0.1, 0.55), (0.1, 0.965), (-0.04, 0.965)], (-0.275, 0.275), Finish::Chrome)),
        (Part::FrontBumper, front(&[(-0.275, 0.955), (0.275, 0.955), (0.0, 1.0)], 0.062, Finish::Chrome)),
        (Part::FrontBumper, row(8, [0.0605, 0.0, 0.0], &Detail::Block { at: [-0.212, 0.745, -0.052], size: [0.024, 0.35, 0.03], tip: 0.02, finish: Finish::Black })),
        // Four round lamps in bright panels, and the indicators below.
        (Part::FrontBumper, front(&[(0.32, 0.63), (0.82, 0.63), (0.82, 0.84), (0.32, 0.84)], 0.008, Finish::Chrome)),
        (Part::FrontBumper, lamp(View::Front, (0.71, 0.735), 0.083, 0.03, Finish::HeadLamp, Finish::Chrome)),
        (Part::FrontBumper, lamp(View::Front, (0.5, 0.735), 0.083, 0.03, Finish::HeadLamp, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(0.56, 0.555, 0.74, 0.605), 0.012, AMBER)),
        (Part::Shell, top(&[(-0.68, 1.72), (0.68, 1.72), (0.7, 1.79), (-0.7, 1.79)], 0.006, Finish::Black)),
        // Bright lines along the sides and around the windows.
        (Part::Shell, side(&[(0.25, 0.79), (4.95, 0.79), (4.95, 0.805), (0.25, 0.805)], 0.008, Finish::Chrome)),
        (Part::Shell, side(&rect(1.32, 0.265, 3.48, 0.3), 0.01, Finish::Chrome)),
        (Part::Shell, side(&[(1.95, 1.008), (3.85, 1.018), (3.85, 1.034), (1.95, 1.024)], 0.008, Finish::Chrome)),
        (Part::Shell, side(&rect(2.795, 1.03, 2.825, 1.412), 0.004, Finish::Chrome)),
        (Part::Shell, side(&[(2.12, 1.025), (2.14, 1.025), (2.43, 1.412), (2.41, 1.412)], 0.004, Finish::Chrome)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.38, 0.02), (0.4, 0.09), (0.5, 0.1), (0.53, 0.02)], 0.44, Finish::Chrome)),
        (Part::RearBumper, slab(&[(5.15, 0.36), (5.3, 0.36), (5.27, 0.58), (5.15, 0.58)], (0.36, 0.42), Finish::Chrome)),
        (Part::Shell, rear(&rect(0.65, 0.57, 0.775, 0.82), 0.012, Finish::Chrome)),
        (Part::Shell, rear(&rect(0.665, 0.585, 0.762, 0.805), 0.022, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.665, 0.73, 0.762, 0.805), 0.028, AMBER)),
        (Part::Shell, rear(&rect(-0.3, 0.59, 0.3, 0.745), 0.01, Finish::Chrome)),
        (Part::Shell, rear(&rect(-0.27, 0.6, 0.27, 0.72), 0.018, NUMBER_PLATE)),
        (Part::Shell, pipe(0.55, 0.27, 5.2, 0.032)),
    ],
    // Polished walnut from door to door, cream leather and a slim wheel.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.052, 0.13),
        helm: Helm { radius: 0.205, thick: 0.011, rim: [0.04, 0.04, 0.04], spokes: &[180.0, 75.0, -75.0], spoke: 0.022, hub: 0.05, square: false },
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.07, 0.1, 0.075],
        band: [0.36, 0.165, 0.055],
        lining: [0.76, 0.71, 0.58],
        seat: [0.72, 0.6, 0.4],
        leather: true,
        bright: [0.76, 0.76, 0.77],
        thin: false,
        tunnel: 0.0,
        inlays: &[
            Inlay::RoundVent((0.6, 0.115), 0.03),
            Inlay::RoundVent((-0.6, 0.115), 0.03),
            Inlay::Dial((-0.05, 0.125), 0.028),
            Inlay::Dial((0.02, 0.125), 0.028),
            Inlay::Dial((0.09, 0.125), 0.028),
            Inlay::Plate((0.02, 0.195), (0.2, 0.045), [0.05, 0.05, 0.05]),
            Inlay::Plate((0.37, 0.17), (0.32, 0.1), [0.42, 0.2, 0.07]),
            Inlay::Knobs((0.02, 0.235), 5, 0.038),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const NIGHTJAR: Blueprint = Blueprint {
    long: 4.35,
    wide: 1.77,
    high: 1.415,
    axles: [0.9, 3.41],
    wheel: [0.32, 0.235],
    tuck: 0.0,
    ride: 0.2,
    deck: &[(0.0, 0.755), (0.1, 0.79), (1.35, 0.93), (2.4, 0.95), (3.55, 1.0), (4.28, 1.0), (4.35, 0.98)],
    crown: 0.035,
    plan: &[(0.0, 0.76), (0.4, 0.82), (1.0, 0.84), (3.4, 0.84), (4.0, 0.81), (4.35, 0.76)],
    section: &[(0.0, 0.03), (0.2, 0.0), (0.5, 0.0), (0.68, 0.0), (0.74, 0.014), (1.0, 0.05)],
    nose: &[(0.2, 0.06), (0.32, 0.0), (0.5, 0.0), (0.78, 0.09)],
    tail: &[(0.2, 0.1), (0.4, 0.0), (0.6, 0.0), (0.98, 0.05)],
    corners: [0.13, 0.1],
    arch: 0.37,
    flare: [0.05, 0.05],
    screens: [1.32, 3.64],
    roof: &[(1.98, 1.365), (2.25, 1.405), (2.6, 1.415), (3.08, 1.37)],
    roof_plan: &[(1.9, 0.58), (2.5, 0.59), (3.1, 0.56)],
    panes: &[
        [(1.6, 0.975), (2.3, 0.98), (2.3, 1.31), (2.01, 1.305)],
        [(2.38, 0.98), (3.18, 1.0), (2.98, 1.295), (2.38, 1.31)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.35, 2.34, 3.1],
    rims: Rims::Spokes(10),
    paint: [0.62, 0.03, 0.03],
    lamps: (0.62, 0.68),
    details: &[
        // The open front with the cooler behind it, and a lamp on each side.
        (Part::FrontBumper, bumper(View::Front, &[(0.2, 0.0), (0.25, 0.05), (0.53, 0.06), (0.58, 0.01)], 0.42, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.165, 0.0), (0.170, 0.085), (0.205, 0.085), (0.215, 0.0)], 0.3, Finish::Black)),
        (Part::FrontBumper, front(&[(-0.44, 0.245), (0.44, 0.245), (0.47, 0.49), (-0.47, 0.49)], 0.062, Finish::Black)),
        (Part::FrontBumper, row(3, [0.0, 0.055, 0.0], &front(&rect(-0.4, 0.275, 0.4, 0.305), 0.068, Finish::Plain([0.42, 0.43, 0.45])))),
        (Part::FrontBumper, front(&[(0.51, 0.265), (0.72, 0.265), (0.73, 0.42), (0.53, 0.42)], 0.062, Finish::Black)),
        (Part::FrontBumper, front(&disc(0.625, 0.342, 0.056), 0.078, Finish::HeadLamp)),
        (Part::FrontBumper, front(&rect(0.55, 0.465, 0.72, 0.505), 0.066, AMBER)),
        (Part::FrontBumper, front(&[(0.32, 0.615), (0.77, 0.6), (0.77, 0.755), (0.33, 0.74)], 0.01, Finish::Black)),
        (Part::FrontBumper, front(&[(0.335, 0.627), (0.762, 0.613), (0.762, 0.742), (0.345, 0.728)], 0.02, Finish::HeadLamp)),
        (Part::FrontBumper, front(&[(0.03, 0.63), (0.3, 0.625), (0.3, 0.7), (0.03, 0.72)], 0.012, Finish::Black)),
        // Outlets and an inlet in the bonnet.
        (Part::Bonnet, top(&rect(-0.34, 0.6, 0.34, 0.92), 0.012, Finish::Black)),
        (Part::Bonnet, row(4, [0.0, 0.075, 0.0], &top(&rect(-0.32, 0.625, 0.32, 0.655), 0.022, Finish::Paint))),
        (Part::Bonnet, top(&[(0.44, 0.7), (0.56, 0.7), (0.52, 0.86), (0.48, 0.86)], 0.008, Finish::Black)),
        (Part::Shell, top(&[(-0.62, 1.24), (0.62, 1.24), (0.64, 1.31), (-0.64, 1.31)], 0.006, Finish::Black)),
        // Sills and dark window frames.
        (Part::Shell, slab(&[(1.28, 0.16), (3.04, 0.16), (3.04, 0.29), (1.28, 0.27)], (0.78, 0.875), Finish::Paint)),
        (Part::Shell, side(&rect(1.3, 0.53, 3.02, 0.565), 0.012, Finish::Paint)),
        (Part::Shell, side(&rect(2.295, 0.975, 2.385, 1.312), 0.004, Finish::Black)),
        (Part::Shell, side(&[(1.5, 0.946), (3.35, 0.99), (3.35, 1.006), (1.5, 0.962)], 0.008, Finish::Black)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.2, 0.0), (0.25, 0.05), (0.55, 0.065), (0.6, 0.01)], 0.42, Finish::Paint)),
        (Part::RearBumper, rear(&rect(-0.27, 0.36, 0.27, 0.48), 0.07, NUMBER_PLATE)),
        (Part::RearBumper, rear(&rect(-0.5, 0.215, 0.5, 0.27), 0.05, Finish::Black)),
        (Part::Shell, rear(&[(0.37, 0.64), (0.765, 0.64), (0.75, 0.87), (0.4, 0.87)], 0.01, Finish::Black)),
        (Part::Shell, rear(&[(0.385, 0.652), (0.757, 0.652), (0.742, 0.858), (0.412, 0.858)], 0.018, Finish::TailLamp)),
        (Part::Shell, lamp(View::Rear, (0.66, 0.755), 0.065, 0.03, AMBER, Finish::Black)),
        (Part::Shell, lamp(View::Rear, (0.49, 0.755), 0.06, 0.03, NUMBER_PLATE, Finish::Black)),
        (Part::Shell, Detail::Drum { from: [-0.5, 0.22, 4.1], to: [-0.5, 0.22, 4.44], radius: 0.055, finish: Finish::Chrome }),
        // The wing: two blades on three feet.
        (Part::Wing, slab(&[(4.02, 1.225), (4.1, 1.255), (4.28, 1.27), (4.28, 1.25), (4.14, 1.22)], (-0.74, 0.74), Finish::Paint)),
        (Part::Wing, slab(&[(4.24, 1.27), (4.3, 1.3), (4.42, 1.335), (4.43, 1.32), (4.32, 1.27)], (-0.74, 0.74), Finish::Black)),
        (Part::Wing, slab(&[(3.96, 0.99), (4.22, 0.99), (4.34, 1.2), (4.45, 1.31), (4.43, 1.35), (4.02, 1.26)], (0.7, 0.755), Finish::Paint)),
        (Part::Wing, slab(&[(4.08, 1.0), (4.2, 1.0), (4.24, 1.24), (4.12, 1.24)], (-0.02, 0.02), Finish::Paint)),
    ],
    // Plain black plastic, a small thick wheel and blue-and-black racing seats.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.057, 0.135),
        helm: Helm { radius: 0.178, thick: 0.0175, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 90.0, -90.0], spoke: 0.038, hub: 0.048, square: false },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.14, 0.14, 0.15],
        band: [0.09, 0.09, 0.1],
        lining: [0.5, 0.5, 0.52],
        seat: [0.07, 0.12, 0.3],
        leather: false,
        bright: [0.7, 0.06, 0.05],
        thin: false,
        tunnel: 0.19,
        inlays: &[
            Inlay::Vent((-0.03, 0.105), (0.1, 0.045)),
            Inlay::Vent((0.09, 0.105), (0.1, 0.045)),
            Inlay::RoundVent((0.6, 0.11), 0.032),
            Inlay::RoundVent((-0.6, 0.11), 0.032),
            Inlay::Plate((0.03, 0.17), (0.19, 0.05), [0.04, 0.04, 0.045]),
            Inlay::Screen((0.03, 0.17), (0.12, 0.02), [0.05, 0.35, 0.3]),
            Inlay::Knobs((0.03, 0.222), 3, 0.055),
            Inlay::Plate((0.4, 0.195), (0.32, 0.08), [0.165, 0.165, 0.175]),
        ],
    },
    ..Blueprint::PLAIN
};

#[rustfmt::skip]
const TARN: Blueprint = Blueprint {
    long: 4.78,
    wide: 1.8,
    high: 1.43,
    axles: [0.83, 3.66],
    wheel: [0.33, 0.255],
    tuck: 0.015,
    ride: 0.2,
    deck: &[(0.0, 0.71), (0.1, 0.755), (0.6, 0.835), (1.5, 0.93), (2.7, 0.945), (3.95, 0.995), (4.68, 0.985), (4.78, 0.95)],
    crown: 0.045,
    plan: &[(0.0, 0.77), (0.4, 0.845), (1.0, 0.885), (3.7, 0.888), (4.3, 0.86), (4.78, 0.79)],
    section: &[(0.0, 0.035), (0.2, 0.004), (0.6, 0.0), (0.7, 0.012), (0.9, 0.035), (1.0, 0.065)],
    nose: &[(0.2, 0.06), (0.32, 0.0), (0.48, 0.0), (0.74, 0.06)],
    tail: &[(0.2, 0.1), (0.4, 0.0), (0.6, 0.0), (0.95, 0.06)],
    corners: [0.2, 0.16],
    arch: 0.38,
    flare: [0.022, 0.025],
    screens: [1.5, 4.08],
    roof: &[(2.26, 1.38), (2.55, 1.42), (2.95, 1.43), (3.48, 1.375)],
    roof_plan: &[(2.1, 0.61), (2.8, 0.615), (3.5, 0.58)],
    panes: &[
        [(1.82, 0.98), (2.62, 0.985), (2.62, 1.32), (2.28, 1.32)],
        [(2.7, 0.985), (3.64, 1.01), (3.36, 1.305), (2.7, 1.32)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.45, 2.66, 3.5],
    rims: Rims::Spokes(10),
    paint: [0.2, 0.225, 0.265],
    lamps: (0.58, 0.635),
    details: &[
        // The deep bumper with a wide mouth and round lamps beside it.
        (Part::FrontBumper, bumper(View::Front, &[(0.2, 0.0), (0.24, 0.04), (0.47, 0.055), (0.53, 0.01)], 0.42, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.46, 0.05), (0.477, 0.066), (0.493, 0.04)], 0.42, SLATE)),
        (Part::FrontBumper, front(&[(-0.44, 0.235), (0.44, 0.235), (0.38, 0.41), (-0.38, 0.41)], 0.06, Finish::Black)),
        (Part::FrontBumper, front(&[(0.49, 0.235), (0.75, 0.255), (0.75, 0.39), (0.44, 0.4)], 0.06, Finish::Black)),
        (Part::FrontBumper, front(&disc(0.6, 0.325, 0.052), 0.075, Finish::HeadLamp)),
        // Two round lamps behind each glass, and the split grille.
        (Part::FrontBumper, front(&[(0.3, 0.57), (0.7, 0.575), (0.775, 0.62), (0.765, 0.705), (0.31, 0.7)], 0.012, Finish::Black)),
        (Part::FrontBumper, front(&[(0.685, 0.582), (0.768, 0.625), (0.758, 0.698), (0.7, 0.698)], 0.022, AMBER)),
        (Part::FrontBumper, lamp(View::Front, (0.6, 0.637), 0.056, 0.028, Finish::HeadLamp, Finish::Chrome)),
        (Part::FrontBumper, lamp(View::Front, (0.4, 0.635), 0.054, 0.028, Finish::HeadLamp, Finish::Chrome)),
        (Part::FrontBumper, front(&[(0.03, 0.555), (0.2, 0.555), (0.245, 0.6), (0.235, 0.715), (0.2, 0.735), (0.03, 0.735), (0.012, 0.71), (0.012, 0.58)], 0.03, Finish::Chrome)),
        (Part::FrontBumper, front(&[(0.036, 0.572), (0.19, 0.572), (0.226, 0.608), (0.217, 0.705), (0.192, 0.718), (0.036, 0.718)], 0.038, Finish::Black)),
        (Part::Shell, top(&[(-0.68, 1.42), (0.68, 1.42), (0.7, 1.49), (-0.7, 1.49)], 0.006, Finish::Black)),
        // Strips, sills, dark window frames and the kink of the rear posts.
        (Part::Shell, side(&rect(1.26, 0.5, 3.22, 0.535), 0.014, SLATE)),
        (Part::Shell, slab(&[(1.24, 0.17), (3.24, 0.17), (3.24, 0.27), (1.24, 0.27)], (0.82, 0.9), Finish::Paint)),
        (Part::Shell, side(&rect(2.615, 0.98, 2.705, 1.322), 0.004, Finish::Black)),
        (Part::Shell, side(&[(1.68, 0.94), (3.6, 0.985), (3.6, 1.003), (1.68, 0.958)], 0.008, Finish::Black)),
        (Part::Shell, side(&[(3.5, 0.99), (3.72, 0.99), (3.55, 1.13)], 0.006, Finish::Paint)),
        // The tail, with four pipes.
        (Part::RearBumper, bumper(View::Rear, &[(0.21, 0.0), (0.26, 0.05), (0.5, 0.065), (0.56, 0.01)], 0.42, Finish::Paint)),
        (Part::RearBumper, rear(&rect(-0.36, 0.215, 0.36, 0.285), 0.055, Finish::Black)),
        (Part::Shell, rear(&[(0.37, 0.72), (0.56, 0.72), (0.56, 0.62), (0.79, 0.62), (0.765, 0.84), (0.37, 0.84)], 0.012, Finish::TailLamp)),
        (Part::Shell, rear(&[(0.4, 0.785), (0.77, 0.785), (0.767, 0.815), (0.4, 0.815)], 0.02, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.27, 0.66, 0.27, 0.78), 0.012, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.31, 0.8, 0.31, 0.825), 0.02, Finish::Chrome)),
        (Part::Shell, row(2, [0.11, 0.0, 0.0], &pipe(0.46, 0.235, 4.86, 0.042))),
        (Part::Wing, slab(&[(4.56, 0.99), (4.64, 1.02), (4.77, 1.035), (4.78, 1.02), (4.7, 0.98)], (-0.68, 0.68), Finish::Paint)),
    ],
    // Black with bands of grey metal, a thick wheel and light brown leather.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.06, 0.145),
        helm: Helm { radius: 0.184, thick: 0.0185, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 80.0, -80.0], spoke: 0.04, hub: 0.058, square: false },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.1, 0.1, 0.11],
        band: [0.36, 0.37, 0.39],
        lining: [0.52, 0.51, 0.49],
        seat: [0.5, 0.27, 0.12],
        leather: true,
        bright: [0.6, 0.6, 0.63],
        thin: false,
        tunnel: 0.25,
        inlays: &[
            Inlay::Vent((0.03, 0.1), (0.2, 0.04)),
            Inlay::Vent((0.58, 0.1), (0.11, 0.04)),
            Inlay::Vent((-0.6, 0.1), (0.09, 0.04)),
            Inlay::Screen((0.03, 0.175), (0.16, 0.075), [0.05, 0.12, 0.26]),
            Inlay::Knobs((0.03, 0.232), 4, 0.045),
            Inlay::Plate((0.4, 0.205), (0.34, 0.07), [0.13, 0.13, 0.14]),
        ],
    },
    ..Blueprint::PLAIN
};
