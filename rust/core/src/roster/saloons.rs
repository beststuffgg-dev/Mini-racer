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
    car("beacon", "Beacon Taxi", Class::Saloon,
        Look { long: 4.75, high: 1.52, paint: YELLOW, accent: BLACK, nose: 0.82, cowl: 0.97, tail: 0.96, screen: [0.29, 0.39, 0.66, 0.76], roof: 0.74,
            style: Style { head: HeadLamps::Twin, chrome: true, grille: Grille::Chrome, rims: Rims::Steel, stripes: Stripes::Line, ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1620.0, horsepower: 205.0, redline: 5400.0, pull: Pull::Low, grip: 1.33, stiff: 0.8, brakes: 13.0, slip: 1.8, top: 205.0, ..SALOON_DRIVE }),
    car("corvel", "Corvel 2.5", Class::Saloon,
        Look { long: 4.45, wide: 1.72, high: 1.38, wheelbase: 2.6, paint: BLUE, accent: WHITE, wheel: 0.32, nose: 0.74, screen: [0.32, 0.43, 0.67, 0.78], roof: 0.72,
            style: Style { head: HeadLamps::Twin, wing: Wing::Lip, stripes: Stripes::Sills, rims: Rims::Spokes(10), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1210.0, horsepower: 238.0, redline: 7400.0, pull: Pull::High, grip: 1.44, brakes: 14.8, ..SALOON_DRIVE }),
    car("sandover", "Sandover Estate", Class::Saloon,
        Look { long: 4.8, high: 1.47, paint: MAROON, accent: CREAM, doors: &[0.05, 0.86], screen: [0.28, 0.4, 0.88, 0.97], tail: 1.0,
            style: Style { roof_rack: true, tail: TailLamps::Blocks, rims: Rims::Spokes(7), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1600.0, horsepower: 255.0, front: 0.4, grip: 1.4, slip: 1.0, top: 235.0, ..SALOON_DRIVE }),
    car("linden", "Linden", Class::Saloon,
        Look { long: 4.55, high: 1.46, paint: MINT, accent: GREY, wheelbase: 2.85, nose: 0.72, cowl: 0.96, tail: 1.04, screen: [0.23, 0.42, 0.7, 0.92],
            style: Style { head: HeadLamps::Slim, grille: Grille::Closed, tail: TailLamps::Bar, rims: Rims::Spokes(5), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1720.0, horsepower: 330.0, redline: 6200.0, pull: Pull::Low, front: 0.5, slip: 1.0, grip: 1.42, drag: 0.5, top: 230.0, ..SALOON_DRIVE }),
    car("whimbrel", "Whimbrel ST", Class::Saloon,
        Look { long: 4.6, wide: 1.84, high: 1.4, paint: ORANGE, accent: BLACK, wheel: 0.34, tread: 0.12, flare: 0.035,
            style: Style { hood: Hood::Vents, wing: Wing::Lip, tail: TailLamps::Round, rims: Rims::Spokes(6), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1520.0, horsepower: 340.0, redline: 7000.0, grip: 1.49, downforce: 0.5, brakes: 15.4, stiff: 1.15, top: 265.0, ..SALOON_DRIVE }),
    car("chancel", "Chancel", Class::Saloon,
        Look { long: 5.0, wide: 1.86, high: 1.46, paint: NAVY, accent: CREAM, wheelbase: 2.95, wheel: 0.34, nose: 0.86, cowl: 0.98, tail: 0.92, screen: [0.33, 0.43, 0.68, 0.79],
            style: Style { head: HeadLamps::Twin, grille: Grille::Slots, chrome: true, stripes: Stripes::TwoTone, rims: Rims::Steel, ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1790.0, horsepower: 300.0, redline: 5200.0, pull: Pull::Low, grip: 1.36, stiff: 0.75, brakes: 13.2, slip: 1.9, top: 225.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    car("nightjar", "Nightjar Evo", Class::Saloon,
        Look { long: 4.5, wide: 1.82, high: 1.42, wheelbase: 2.65, paint: WHITE, accent: RED, wheel: 0.335, tread: 0.12, flare: 0.05,
            style: Style { hood: Hood::Intake, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(6), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1410.0, horsepower: 350.0, redline: 7200.0, pull: Pull::Even, front: 0.45, slip: 1.0, grip: 1.54, downforce: 1.0, brakes: 15.9, stiff: 1.2, top: 255.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    car("tarn", "Tarn V8", Class::Saloon,
        Look { long: 4.9, wide: 1.92, high: 1.41, wheelbase: 2.9, paint: GREY, accent: RED, wheel: 0.355, tread: 0.135, flare: 0.045, screen: [0.32, 0.44, 0.7, 0.86],
            style: Style { head: HeadLamps::Slim, hood: Hood::Vents, wing: Wing::Lip, tail: TailLamps::Bar, rims: Rims::Spokes(5), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1760.0, horsepower: 510.0, redline: 7000.0, grip: 1.54, downforce: 0.7, brakes: 16.2, stiff: 1.2, slip: 1.9, top: 290.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
];

const AMBER: Finish = Finish::Plain([0.8, 0.34, 0.03]);
const NUMBER_PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const SLATE: Finish = Finish::Plain([0.16, 0.16, 0.17]);

/// Corners of a box, from its lower left to its upper right.
const fn rect(left: f32, low: f32, right: f32, high: f32) -> [(f32, f32); 4] {
    [(left, low), (right, low), (right, high), (left, high)]
}

const fn plate(view: View, outline: Line, raise: f32, finish: Finish) -> Detail {
    Detail::Plate { view, outline, raise, finish }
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
const fn lamp(view: View, at: (f32, f32), radius: f32, raise: f32, finish: Finish, rim: Finish) -> Detail {
    Detail::Round { view, at, radius, raise, turned: 0.0, finish, rim }
}

const fn bumper(view: View, profile: Line, wrap: f32, finish: Finish) -> Detail {
    Detail::Bumper { view, profile, wrap, finish }
}

const fn slab(outline: Line, across: (f32, f32), finish: Finish) -> Detail {
    Detail::Slab { outline, across, finish }
}

const fn row(count: u8, step: [f32; 3], of: &'static Detail) -> Detail {
    Detail::Row { count, step, of }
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
    screens: [1.42, 3.62],
    roof: &[(1.98, 1.345), (2.2, 1.375), (2.6, 1.38), (3.02, 1.345)],
    roof_plan: &[(1.9, 0.57), (2.5, 0.575), (3.1, 0.55)],
    panes: &[
        [(1.66, 0.955), (2.34, 0.955), (2.34, 1.29), (2.03, 1.29)],
        [(2.42, 0.955), (3.2, 0.965), (2.98, 1.275), (2.42, 1.29)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.33, 2.38, 3.1],
    rims: Rims::Spokes(10),
    paint: [0.04, 0.13, 0.36],
    lamps: (0.57, 0.64),
    details: &[
        // Bumpers with a rubber strip, and the lip under the front one.
        (Part::FrontBumper, bumper(View::Front, &[(0.33, 0.02), (0.36, 0.07), (0.5, 0.075), (0.525, 0.02)], 0.42, Finish::Paint)),
        (Part::FrontBumper, bumper(View::Front, &[(0.43, 0.06), (0.435, 0.09), (0.475, 0.09), (0.48, 0.06)], 0.42, Finish::Black)),
        (Part::FrontBumper, slab(&[(0.02, 0.19), (0.3, 0.2), (0.3, 0.25), (0.08, 0.26)], (-0.72, 0.72), Finish::Paint)),
        (Part::FrontBumper, front(&rect(-0.44, 0.255, 0.44, 0.325), 0.012, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.5, 0.365, 0.7, 0.42), 0.085, AMBER)),
        // Four round lamps in a black band, with the two upright halves of the
        // grille between them.
        (Part::FrontBumper, front(&rect(-0.75, 0.55, 0.75, 0.725), 0.008, Finish::Black)),
        (Part::FrontBumper, row(4, [0.0, 0.032, 0.0], &front(&rect(0.13, 0.578, 0.32, 0.586), 0.014, SLATE))),
        (Part::FrontBumper, lamp(View::Front, (0.645, 0.638), 0.075, 0.03, Finish::HeadLamp, Finish::Black)),
        (Part::FrontBumper, lamp(View::Front, (0.455, 0.638), 0.07, 0.03, Finish::HeadLamp, Finish::Black)),
        (Part::FrontBumper, front(&rect(0.006, 0.545, 0.112, 0.74), 0.035, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(0.02, 0.56, 0.098, 0.725), 0.042, Finish::Black)),
        (Part::FrontBumper, row(3, [0.026, 0.0, 0.0], &front(&rect(0.03, 0.56, 0.036, 0.725), 0.046, SLATE))),
        (Part::Shell, top(&[(-0.62, 1.34), (0.62, 1.34), (0.64, 1.41), (-0.64, 1.41)], 0.006, Finish::Black)),
        // Strips along the sides, black posts, and the kink of the rear posts.
        (Part::Shell, side(&rect(1.18, 0.5, 2.98, 0.535), 0.012, Finish::Black)),
        (Part::Shell, side(&rect(1.18, 0.5, 2.98, 0.507), 0.015, Finish::Chrome)),
        (Part::Shell, side(&rect(2.335, 0.95, 2.425, 1.292), 0.004, Finish::Black)),
        (Part::Shell, side(&rect(1.6, 0.932, 3.12, 0.952), 0.008, Finish::Black)),
        (Part::Shell, side(&[(3.03, 0.945), (3.26, 0.945), (3.13, 1.08)], 0.006, Finish::Paint)),
        // The tail.
        (Part::RearBumper, bumper(View::Rear, &[(0.33, 0.02), (0.36, 0.07), (0.5, 0.075), (0.525, 0.02)], 0.42, Finish::Paint)),
        (Part::RearBumper, bumper(View::Rear, &[(0.43, 0.06), (0.435, 0.09), (0.475, 0.09), (0.48, 0.06)], 0.42, Finish::Black)),
        (Part::Shell, rear(&rect(-0.74, 0.6, 0.74, 0.795), 0.008, SLATE)),
        (Part::Shell, rear(&rect(0.31, 0.615, 0.725, 0.785), 0.018, Finish::TailLamp)),
        (Part::Shell, rear(&rect(0.52, 0.705, 0.727, 0.787), 0.024, AMBER)),
        (Part::Shell, rear(&rect(0.33, 0.625, 0.43, 0.69), 0.024, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.26, 0.635, 0.26, 0.755), 0.02, NUMBER_PLATE)),
        (Part::Shell, pipe(0.42, 0.24, 4.36, 0.032)),
    ],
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
    rims: Rims::Spokes(15),
    paint: [0.4, 0.37, 0.31],
    accent: [0.24, 0.225, 0.195],
    lamps: (0.6, 0.68),
    details: &[
        // Bumpers in the colour of the panels, with a bright strip on top.
        (Part::FrontBumper, bumper(View::Front, &[(0.25, 0.0), (0.33, 0.06), (0.52, 0.085), (0.545, 0.07)], 0.44, Finish::Accent)),
        (Part::FrontBumper, bumper(View::Front, &[(0.54, 0.02), (0.542, 0.095), (0.572, 0.09), (0.58, 0.02)], 0.44, Finish::Chrome)),
        (Part::FrontBumper, front(&rect(-0.5, 0.31, 0.5, 0.39), 0.085, Finish::Black)),
        (Part::FrontBumper, lamp(View::Front, (0.62, 0.36), 0.05, 0.095, Finish::HeadLamp, Finish::Black)),
        // The tall bright grille.
        (Part::FrontBumper, front(&[(-0.29, 0.585), (0.29, 0.585), (0.33, 0.835), (-0.33, 0.835)], 0.045, Finish::Chrome)),
        (Part::FrontBumper, front(&[(-0.262, 0.605), (0.262, 0.605), (0.295, 0.8), (-0.295, 0.8)], 0.052, Finish::Black)),
        (Part::FrontBumper, row(5, [0.0, 0.034, 0.0], &front(&rect(-0.272, 0.625, 0.272, 0.634), 0.058, Finish::Chrome))),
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
        (Part::Shell, side(&[(2.3, 1.345), (3.5, 1.325), (3.5, 1.337), (2.3, 1.357)], 0.006, Finish::Chrome)),
        (Part::Shell, side(&rect(2.67, 0.985, 2.76, 1.34), 0.004, Finish::Black)),
        // The tail, with ribs over its wide lamps.
        (Part::RearBumper, bumper(View::Rear, &[(0.25, 0.0), (0.33, 0.06), (0.52, 0.085), (0.545, 0.07)], 0.44, Finish::Accent)),
        (Part::RearBumper, bumper(View::Rear, &[(0.54, 0.02), (0.542, 0.095), (0.572, 0.09), (0.58, 0.02)], 0.44, Finish::Chrome)),
        (Part::Shell, rear(&[(0.3, 0.6), (0.79, 0.6), (0.77, 0.81), (0.36, 0.81)], 0.012, Finish::Black)),
        (Part::Shell, rear(&[(0.315, 0.61), (0.785, 0.61), (0.767, 0.8), (0.37, 0.8)], 0.02, Finish::TailLamp)),
        (Part::Shell, rear(&[(0.56, 0.755), (0.773, 0.755), (0.768, 0.8), (0.56, 0.8)], 0.026, AMBER)),
        (Part::Shell, rear(&rect(0.33, 0.66, 0.47, 0.7), 0.026, NUMBER_PLATE)),
        (Part::Shell, row(4, [0.0, 0.038, 0.0], &rear(&rect(0.35, 0.642, 0.776, 0.65), 0.03, Finish::Black))),
        (Part::Shell, rear(&rect(-0.27, 0.63, 0.27, 0.75), 0.014, NUMBER_PLATE)),
        (Part::Shell, rear(&rect(-0.3, 0.765, 0.3, 0.785), 0.02, Finish::Chrome)),
        (Part::Shell, pipe(0.5, 0.25, 5.02, 0.034)),
    ],
    ..Blueprint::PLAIN
};
