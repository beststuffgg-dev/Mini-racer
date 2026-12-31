//! Rally specials: long springs, lamps for the night, and most with four driven wheels.

use super::*;
use crate::blueprint::Line;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    built("ridgeback", "Ridgeback", Class::Rally, &RIDGEBACK,
        Drive { mass: 960.0, horsepower: 260.0, redline: 8000.0, pull: Pull::High, front: 0.0, slip: 1.9, grip: 1.47, downforce: 0.4, brakes: 14.4, top: 215.0, ..RALLY_DRIVE }),
    built("gravelhound", "Gravelhound", Class::Rally, &GRAVELHOUND,
        Drive { mass: 1230.0, horsepower: 340.0, redline: 7600.0, pull: Pull::Even, front: 0.45, grip: 1.54, downforce: 1.5, slip: 1.3, top: 235.0, ..RALLY_DRIVE }),
    built("timberline", "Timberline", Class::Rally, &TIMBERLINE,
        Drive { mass: 900.0, horsepower: 280.0, redline: 8000.0, pull: Pull::High, front: 0.0, slip: 1.9, grip: 1.47, downforce: 0.4, brakes: 14.6, top: 230.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
    car("mudlark", "Mudlark", Class::Rally,
        Look { paint: YELLOW, accent: BLACK, long: 3.55, wide: 1.66, high: 1.42, wheelbase: 2.3, overhang: 0.64, wheel: 0.315, screen: [0.25, 0.42, 0.86, 0.97],
            style: Style { head: HeadLamps::Round, hood: Hood::Plain, number: Some(56), ..Style::RALLY }, ..RALLY },
        Drive { mass: 890.0, horsepower: 188.0, redline: 7800.0, pull: Pull::High, front: 1.0, grip: 1.47, downforce: 0.5, brakes: 14.8, top: 205.0, ..RALLY_DRIVE }),
    car("frostbite", "Frostbite", Class::Rally,
        Look { paint: SKY, accent: WHITE, long: 4.2, wide: 1.82, high: 1.44, wheelbase: 2.55, screen: [0.27, 0.43, 0.86, 0.97], doors: &[-0.02, 0.8],
            style: Style { head: HeadLamps::Slim, stripes: Stripes::TwoTone, number: Some(20), rims: Rims::Spokes(10), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1250.0, horsepower: 320.0, pull: Pull::Low, grip: 1.55, travel: 0.3, ..RALLY_DRIVE }),
    car("quatrain", "Quatrain S4", Class::Rally,
        Look { paint: WHITE, accent: ORANGE, long: 4.15, wide: 1.88, high: 1.34, wheelbase: 2.32, overhang: 0.9, flare: 0.1, tread: 0.13, nose: 0.74, screen: [0.36, 0.49, 0.76, 0.93],
            style: Style { hood: Hood::Intake, head: HeadLamps::Twin, wing: Wing::Racing, number: Some(4), rims: Rims::Spokes(5), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1110.0, horsepower: 490.0, redline: 7900.0, pull: Pull::High, slip: 1.5, grip: 1.56, downforce: 1.9, brakes: 16.2, top: 250.0, voice: EngineVoice::FIVE, ..RALLY_DRIVE }),
    car("sisu", "Sisu", Class::Rally,
        Look { paint: NAVY, accent: WHITE, long: 4.1, high: 1.4, tail: 0.88, screen: [0.33, 0.44, 0.64, 0.76], wide: 1.68, tread: 0.1,
            style: Style { head: HeadLamps::Twin, grille: Grille::Bars, wing: Wing::Lip, roof_scoop: false, tail: TailLamps::Round, number: Some(9), rims: Rims::Spokes(4), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1040.0, horsepower: 262.0, front: 0.0, slip: 1.8, grip: 1.47, downforce: 0.4, brakes: 14.4, top: 220.0, ..RALLY_DRIVE }),
    car("larkspur", "Larkspur WR", Class::Rally,
        Look { paint: PURPLE, accent: LIME, long: 4.1, wide: 1.88, high: 1.4, flare: 0.09, tread: 0.125, wheel: 0.335, screen: [0.29, 0.45, 0.82, 0.95],
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, lamp_pod: false, number: Some(11), rims: Rims::Spokes(7), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1190.0, horsepower: 400.0, pull: Pull::Low, grip: 1.61, downforce: 2.0, brakes: 17.0, stiff: 1.15, top: 235.0, ..RALLY_DRIVE }),
    car("ternary", "Ternary Raid", Class::Rally,
        Look { paint: SAND, accent: RED, long: 4.3, wide: 1.96, high: 1.72, wheelbase: 2.7, ride: 0.44, wheel: 0.4, tread: 0.14, nose: 0.98, cowl: 1.12, tail: 1.18, flare: 0.08, screen: [0.29, 0.42, 0.82, 0.95],
            style: Style { hood: Hood::Intake, spare: true, roof_rack: true, roof_scoop: false, wing: Wing::None, number: Some(60), rims: Rims::Spokes(6), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1720.0, horsepower: 400.0, redline: 6400.0, pull: Pull::Low, grip: 1.47, travel: 0.42, drag: 0.9, top: 215.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
    car("pikebreaker", "Pikebreaker", Class::Rally,
        Look { paint: ORANGE, accent: BLUE, long: 4.4, wide: 1.98, high: 1.28, wheelbase: 2.5, overhang: 0.98, ride: 0.22, flare: 0.1, tread: 0.16, wheel: 0.34, nose: 0.66, cowl: 0.86, tail: 0.92, screen: [0.3, 0.45, 0.72, 0.9],
            style: Style { hood: Hood::Intake, wing: Wing::Racing, head: HeadLamps::Slim, tail: TailLamps::Round, lamp_pod: false, mudflaps: false, number: Some(82), rims: Rims::Spokes(5), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1080.0, horsepower: 600.0, redline: 7800.0, pull: Pull::Even, grip: 1.68, downforce: 3.2, brakes: 18.4, stiff: 1.35, travel: 0.22, drag: 0.84, top: 260.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
];

const PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const AMBER: Finish = Finish::Plain([0.8, 0.33, 0.03]);
const STEEL: Finish = Finish::Plain([0.3, 0.3, 0.31]);

type Fit = (Part, Detail);

const fn plate(part: Part, view: View, outline: Line, raise: f32, finish: Finish) -> Fit {
    (part, Detail::Plate { view, outline, raise, finish })
}

/// A round lamp or cap that faces straight out.
const fn round(part: Part, view: View, at: (f32, f32), radius: f32, raise: f32, finish: Finish, rim: Finish) -> Fit {
    (part, Detail::Round { view, at, radius, raise, turned: 0.0, finish, rim })
}

const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> Fit {
    (part, Detail::Slab { outline, across, finish })
}

const fn bumper(part: Part, view: View, profile: Line, wrap: f32, finish: Finish) -> Fit {
    (part, Detail::Bumper { view, profile, wrap, finish })
}

const fn drum(part: Part, from: [f32; 3], to: [f32; 3], radius: f32, finish: Finish) -> Fit {
    (part, Detail::Drum { from, to, radius, finish })
}

const fn row(part: Part, count: u8, step: [f32; 3], of: &'static Detail) -> Fit {
    (part, Detail::Row { count, step, of })
}

/// The housing of an extra lamp, with its glass at `at`.
const fn case(at: [f32; 3], radius: f32) -> Fit {
    let [x, y, z] = at;
    drum(Part::LampPod, [x, y, z + 0.1], [x, y, z + 0.008], radius, Finish::Black)
}

/// The glass of that lamp.
const fn beam(at: [f32; 3], radius: f32) -> Fit {
    let [x, y, z] = at;
    drum(Part::LampPod, [x, y, z + 0.009], [x, y, z], radius * 0.88, Finish::HeadLamp)
}

/// A flap behind a wheel.
const fn flap(across: f32, along: f32, finish: Finish) -> Fit {
    (Part::Shell, Detail::Block { at: [across, 0.25, along], size: [0.22, 0.26, 0.015], tip: 0.12, finish })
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
        slab(Part::FrontBumper, &[(-0.04, 0.2), (0.08, 0.2), (0.2, 0.41), (0.05, 0.41)], (-0.74, 0.74), Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.42), (0.3, 0.42), (0.3, 0.5), (-0.3, 0.5)], 0.012, Finish::Black),
        slab(Part::FrontBumper, &[(0.6, 0.18), (1.2, 0.18), (1.2, 0.22), (0.6, 0.22)], (-0.4, 0.4), STEEL),
        // Pins and the bonnet's folds.
        plate(Part::Bonnet, View::Top, &[(0.42, 0.12), (0.45, 0.12), (0.5, 1.12), (0.47, 1.12)], 0.006, Finish::Black),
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
        case([0.13, 0.65, -0.13], 0.1),
        beam([0.13, 0.65, -0.13], 0.1),
        case([0.36, 0.65, -0.13], 0.1),
        beam([0.36, 0.65, -0.13], 0.1),
        flap(0.75, 1.17, Finish::Black),
        flap(0.75, 3.57, Finish::Black),
    ],
    decals: &[
        Decal { view: View::Side, outline: &[(0.0, 0.68), (3.98, 0.68), (3.98, 0.74), (0.0, 0.74)], colour: WHITE },
        Decal { view: View::Side, outline: &[(0.0, 0.64), (3.98, 0.64), (3.98, 0.66), (0.0, 0.66)], colour: WHITE },
        Decal { view: View::Top, outline: &[(-0.45, 0.0), (0.45, 0.0), (0.5, 1.2), (-0.5, 1.2)], colour: BLACK },
    ],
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
        slab(Part::Bonnet, &[(0.76, 0.87), (0.8, 0.975), (1.22, 0.965), (1.3, 0.92)], (-0.26, 0.26), Finish::Paint),
        slab(Part::Bonnet, &[(0.755, 0.89), (0.79, 0.955), (0.8, 0.955), (0.8, 0.89)], (-0.225, 0.225), Finish::Black),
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
    deck: &[(0.0, 0.47), (0.08, 0.52), (0.5, 0.65), (0.9, 0.735), (1.15, 0.755), (1.7, 0.8), (2.4, 0.87), (3.2, 0.9), (3.55, 0.92), (3.71, 0.94)],
    haunch: &[(0.0, 0.0), (0.4, 0.05), (0.85, 0.05), (1.3, 0.0), (2.5, 0.0), (3.0, 0.02), (3.7, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.66), (0.25, 0.75), (0.84, 0.81), (1.5, 0.8), (2.3, 0.8), (3.0, 0.82), (3.71, 0.77)],
    section: &[(0.0, 0.07), (0.25, 0.02), (0.55, 0.0), (0.8, 0.015), (1.0, 0.08)],
    nose: &[(0.2, 0.14), (0.3, 0.03), (0.38, 0.0), (0.5, 0.06)],
    tail: &[(0.2, 0.25), (0.4, 0.12), (0.6, 0.06), (0.92, 0.0)],
    corners: [0.16, 0.08],
    arch: 0.36,
    flare: [0.075, 0.075],
    boxy: true,
    screens: [1.14, 3.1],
    roof: &[(1.74, 1.1), (1.95, 1.135), (2.15, 1.14), (2.35, 1.12)],
    roof_plan: &[(1.7, 0.5), (2.35, 0.5)],
    waist: &[(1.1, 0.7), (2.4, 0.7), (3.1, 0.66)],
    panes: &[[(1.4, 0.81), (2.22, 0.95), (2.12, 1.075), (1.8, 1.06)]],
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
        slab(Part::FrontBumper, &[(-0.05, 0.17), (0.25, 0.17), (0.25, 0.2), (-0.02, 0.24)], (-0.68, 0.68), Finish::Black),
        // Covers of the lamps that rise out of the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.33, 0.28), (0.66, 0.32), (0.66, 0.56), (0.36, 0.56)], 0.004, Finish::Black),
        plate(Part::Bonnet, View::Top, &[(0.345, 0.295), (0.645, 0.335), (0.645, 0.545), (0.375, 0.545)], 0.012, Finish::Paint),
        // The outlet of the radiator.
        plate(Part::Bonnet, View::Top, &[(-0.26, 0.62), (0.26, 0.62), (0.3, 0.92), (-0.3, 0.92)], 0.008, Finish::Black),
        row(Part::Bonnet, 4, [0.0, 0.07, 0.0], &Detail::Plate {
            view: View::Top, outline: &[(-0.27, 0.65), (0.27, 0.65), (0.27, 0.685), (-0.27, 0.685)], raise: 0.022, finish: Finish::Paint,
        }),
        plate(Part::Shell, View::Top, &[(-0.64, 1.04), (0.64, 1.04), (0.66, 1.12), (-0.66, 1.12)], 0.005, Finish::Black),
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
    ..Blueprint::PLAIN
};
