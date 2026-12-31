//! Racing cars: glued to the road, and lost without one.

use super::*;
use crate::blueprint::Line;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    built("sprint", "Sprint Junior", Class::Racing, &SPRINT,
        Drive { mass: 540.0, horsepower: 180.0, redline: 7000.0, grip: 1.68, downforce: 1.2, brakes: 17.4, drag: 0.6, top: 230.0, ..SINGLE_DRIVE }),
    built("monocle", "Monocle", Class::Racing, &MONOCLE,
        Drive { mass: 610.0, horsepower: 320.0, redline: 7800.0, downforce: 1.8, top: 250.0, ..SINGLE_DRIVE }),
    built("javelot", "Javelot", Class::Racing, &JAVELOT,
        Drive { mass: 590.0, horsepower: 420.0, redline: 7400.0, grip: 1.84, downforce: 3.0, brakes: 20.5, drag: 0.72, top: 290.0, ..SINGLE_DRIVE }),
    built("apex", "Apex One", Class::Racing, &APEX,
        Drive { mass: 760.0, horsepower: 620.0, redline: 8000.0, grip: 1.94, downforce: 4.0, brakes: 22.0, drag: 0.86, top: 330.0, voice: EngineVoice::SIX, stiff: 1.0, ..SINGLE_DRIVE }),
    built("thistle", "Thistle Cup", Class::Racing, &THISTLE,
        Drive { mass: 1080.0, horsepower: 280.0, redline: 7000.0, front: 1.0, slip: 1.0, grip: 1.62, downforce: 1.4, brakes: 16.8, top: 245.0, voice: EngineVoice::FOUR, ..RACING_DRIVE }),
    built("gale", "Gale GT", Class::Racing, &GALE,
        Drive { mass: 1200.0, redline: 6500.0, pull: Pull::Even, top: 315.0, drag: 0.6, voice: EngineVoice::EIGHT, ..RACING_DRIVE }),
    built("falchion", "Falchion GT", Class::Racing, &FALCHION,
        Drive { mass: 1240.0, horsepower: 530.0, slip: 1.6, top: 295.0, ..RACING_DRIVE }),
    built("torrent", "Torrent Saloon", Class::Racing, &TORRENT,
        Drive { mass: 1020.0, horsepower: 400.0, slip: 1.6, grip: 1.68, downforce: 1.9, top: 280.0, voice: EngineVoice::FOUR, ..RACING_DRIVE }),
    built("longtail", "Longtail", Class::Racing, &LONGTAIL,
        Drive { mass: 860.0, horsepower: 630.0, grip: 1.8, downforce: 3.0, brakes: 20.0, drag: 0.55, top: 350.0, voice: EngineVoice::TWELVE, ..RACING_DRIVE }),
    built("monsoon", "Monsoon", Class::Racing, &MONSOON,
        Drive { mass: 900.0, horsepower: 560.0, grip: 1.8, downforce: 3.4, brakes: 20.0, drag: 0.7, top: 330.0, voice: EngineVoice::TWELVE, slip: 1.6, ..RACING_DRIVE }),
];

const LICENCE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const AMBER: Finish = Finish::Plain([0.8, 0.35, 0.04]);
const STEEL: Finish = Finish::Plain([0.3, 0.3, 0.31]);
const ALLOY: Finish = Finish::Plain([0.5, 0.5, 0.5]);

// Fittings, written short.

const fn plate(
    part: Part,
    view: View,
    raise: f32,
    finish: Finish,
    outline: Line,
) -> (Part, Detail) {
    let detail = Detail::Plate {
        view,
        outline,
        raise,
        finish,
    };
    (part, detail)
}

/// A lamp that looks `turned` out of its view, with a rim around it.
const fn lamp(
    part: Part,
    view: View,
    at: (f32, f32),
    radius: f32,
    [raise, turned]: [f32; 2],
    [finish, rim]: [Finish; 2],
) -> (Part, Detail) {
    let detail = Detail::Round {
        view,
        at,
        radius,
        raise,
        turned,
        finish,
        rim,
    };
    (part, detail)
}

const fn slab(part: Part, across: (f32, f32), finish: Finish, outline: Line) -> (Part, Detail) {
    let detail = Detail::Slab {
        outline,
        across,
        finish,
    };
    (part, detail)
}

const fn bumper(
    part: Part,
    view: View,
    wrap: f32,
    finish: Finish,
    profile: Line,
) -> (Part, Detail) {
    let detail = Detail::Bumper {
        view,
        profile,
        wrap,
        finish,
    };
    (part, detail)
}

const fn block(
    part: Part,
    at: [f32; 3],
    size: [f32; 3],
    tip: f32,
    finish: Finish,
) -> (Part, Detail) {
    let detail = Detail::Block {
        at,
        size,
        tip,
        finish,
    };
    (part, detail)
}

const fn tube(
    part: Part,
    radius: f32,
    finish: Finish,
    path: &'static [[f32; 3]],
) -> (Part, Detail) {
    let detail = Detail::Tube {
        path,
        radius,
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

const fn row(count: u8, step: [f32; 3], of: &'static (Part, Detail)) -> (Part, Detail) {
    let detail = Detail::Row {
        count,
        step,
        of: &of.1,
    };
    (of.0, detail)
}

const fn decal(view: View, colour: [f32; 3], outline: Line) -> Decal {
    Decal {
        view,
        outline,
        colour,
    }
}

/// After the Formula Ford 1600 cars of the 1970s: a cigar on treaded tyres
/// with its engine in the open, and no wings.
#[rustfmt::skip]
const SPRINT: Blueprint = Blueprint {
    long: 3.82,
    wide: 1.68,
    high: 0.96,
    axles: [0.74, 3.14],
    wheel: [0.285, 0.165],
    tuck: 0.0,
    ride: 0.1,
    roof: &[(1.94, 0.96)],
    roof_plan: &[(0.0, 0.3)],
    doors: &[0.0],
    cabin: Cabin::Single,
    // The open front end is the mouth of the radiator.
    tub: &[
        (0.0, 0.17, 0.2, 0.36),
        (0.07, 0.22, 0.165, 0.41),
        (0.4, 0.265, 0.14, 0.475),
        (0.95, 0.3, 0.12, 0.55),
        (1.5, 0.335, 0.11, 0.64),
        (1.64, 0.345, 0.11, 0.665),
        (2.4, 0.345, 0.11, 0.655),
        (2.52, 0.3, 0.12, 0.69),
        (2.6, 0.24, 0.14, 0.67),
    ],
    rims: Rims::Spokes(4),
    paint: [0.25, 0.5, 0.75],
    accent: [0.72, 0.06, 0.04],
    lamps: (0.25, 0.37),
    details: &[
        // Slats in the mouth, and a small lamp on each side of it.
        row(3, [0.0, 0.045, 0.0], &block(Part::FrontBumper, [0.0, 0.235, -0.002], [0.27, 0.008, 0.01], 0.0, STEEL)),
        drum(Part::FrontBumper, [0.27, 0.36, 0.3], [0.27, 0.36, 0.2], 0.058, Finish::Black),
        drum(Part::FrontBumper, [0.27, 0.36, 0.21], [0.27, 0.36, 0.193], 0.048, Finish::HeadLamp),
        // Warm air comes out on top of the nose.
        slab(Part::Shell, (-0.13, 0.13), Finish::Black, &[(0.48, 0.488), (0.62, 0.508), (0.62, 0.516), (0.48, 0.496)]),
        // Springs and dampers at the front, and the track rods.
        tube(Part::Shell, 0.024, Finish::Accent, &[[0.24, 0.5, 0.74], [0.6, 0.22, 0.76]]),
        tube(Part::Shell, 0.01, STEEL, &[[0.2, 0.33, 0.86], [0.68, 0.3, 0.88]]),
        // Roll hoop with its stays.
        tube(Part::Shell, 0.019, Finish::Black, &[[-0.24, 0.62, 2.5], [-0.21, 0.88, 2.5], [-0.1, 0.96, 2.5], [0.1, 0.96, 2.5], [0.21, 0.88, 2.5], [0.24, 0.62, 2.5]]),
        tube(Part::Shell, 0.014, Finish::Black, &[[0.14, 0.93, 2.5], [0.17, 0.45, 3.06]]),
        // Frame around the engine.
        tube(Part::Shell, 0.014, Finish::Black, &[[0.25, 0.6, 2.55], [0.17, 0.46, 3.05], [0.15, 0.4, 3.35]]),
        tube(Part::Shell, 0.014, Finish::Black, &[[0.25, 0.17, 2.55], [0.2, 0.17, 3.0], [0.13, 0.2, 3.35]]),
        // The engine: sump, block, head and its bright cover.
        block(Part::Shell, [0.0, 0.2, 2.8], [0.24, 0.14, 0.44], 0.0, STEEL),
        block(Part::Shell, [0.0, 0.37, 2.8], [0.2, 0.24, 0.46], 0.0, Finish::Plain([0.12, 0.13, 0.15])),
        block(Part::Shell, [0.0, 0.52, 2.8], [0.19, 0.08, 0.46], 0.0, STEEL),
        block(Part::Shell, [0.0, 0.59, 2.8], [0.15, 0.07, 0.44], 0.0, Finish::Accent),
        // Carburettor with its filter, on the right.
        tube(Part::Shell, 0.04, STEEL, &[[0.0, 0.53, 2.78], [0.2, 0.55, 2.78], [0.2, 0.64, 2.78]]),
        tube(Part::Shell, 0.075, ALLOY, &[[0.0, 0.66, 2.78], [0.12, 0.66, 2.78], [0.29, 0.66, 2.78]]),
        // Exhausts, on the left.
        row(4, [0.0, 0.0, 0.11], &tube(Part::Shell, 0.017, ALLOY, &[[-0.09, 0.5, 2.63], [-0.2, 0.47, 2.66], [-0.24, 0.42, 2.8]])),
        tube(Part::Shell, 0.032, ALLOY, &[[-0.24, 0.42, 2.7], [-0.25, 0.4, 3.2], [-0.24, 0.4, 3.45]]),
        drum(Part::Shell, [-0.24, 0.4, 3.35], [-0.24, 0.4, 3.8], 0.05, ALLOY),
        // Gearbox, drive shafts and rear springs.
        block(Part::Shell, [0.0, 0.29, 3.2], [0.2, 0.22, 0.4], 0.0, ALLOY),
        block(Part::Shell, [0.0, 0.3, 3.5], [0.14, 0.17, 0.3], 0.0, STEEL),
        tube(Part::Shell, 0.022, STEEL, &[[0.08, 0.29, 3.14], [0.7, 0.285, 3.14]]),
        tube(Part::Shell, 0.026, Finish::Accent, &[[0.17, 0.5, 3.2], [0.6, 0.2, 3.18]]),
        // Rain lamp at the end of the gearbox.
        block(Part::RearBumper, [0.0, 0.32, 3.68], [0.17, 0.12, 0.05], 0.0, Finish::Black),
        block(Part::RearBumper, [0.0, 0.32, 3.71], [0.13, 0.085, 0.02], 0.0, Finish::TailLamp),
    ],
    decals: &[
        // A broad band over the nose with thin lines beside it.
        decal(View::Top, [0.9, 0.9, 0.87], &[(-0.13, 0.0), (0.13, 0.0), (0.13, 1.7), (-0.13, 1.7)]),
        decal(View::Top, [0.72, 0.06, 0.04], &[(-0.06, 0.0), (0.06, 0.0), (0.06, 1.7), (-0.06, 1.7)]),
        decal(View::Side, [0.9, 0.9, 0.87], &[(0.0, 0.29), (2.6, 0.29), (2.6, 0.36), (0.0, 0.33)]),
    ],
    // Bare metal with red pads.
    inside: Inside { dash: [0.4, 0.41, 0.43], seat: [0.12, 0.12, 0.13], bright: [0.5, 0.07, 0.05], ..Inside::PLAIN },
    ..Blueprint::PLAIN
};

/// After the Caterham Seven: a long narrow box, a nose cone, lamps on stalks
/// and wings that stand clear of it over each wheel.
#[rustfmt::skip]
const MONOCLE: Blueprint = Blueprint {
    long: 3.38,
    wide: 1.6,
    high: 1.04,
    axles: [0.48, 2.705],
    wheel: [0.29, 0.185],
    tuck: 0.02,
    ride: 0.11,
    roof: &[(1.5925, 1.04)],
    roof_plan: &[(0.0, 0.3)],
    doors: &[0.0],
    cabin: Cabin::Single,
    // The driver sits further forward than in the real one.
    tub: &[
        (0.02, 0.17, 0.25, 0.44),
        (0.09, 0.22, 0.2, 0.51),
        (0.3, 0.26, 0.16, 0.585),
        (0.62, 0.3, 0.14, 0.65),
        (1.18, 0.385, 0.13, 0.715),
        (1.26, 0.41, 0.13, 0.69),
        (2.05, 0.46, 0.13, 0.665),
        (2.3, 0.475, 0.14, 0.69),
        (3.0, 0.475, 0.22, 0.69),
        (3.24, 0.47, 0.27, 0.66),
    ],
    rims: Rims::Spokes(8),
    paint: [0.02, 0.17, 0.075],
    accent: [0.88, 0.62, 0.04],
    lamps: (0.33, 0.63),
    details: &[
        // Mesh in the mouth.
        row(4, [0.0, 0.034, 0.0], &block(Part::FrontBumper, [0.0, 0.295, 0.018], [0.26, 0.006, 0.01], 0.0, ALLOY)),
        row(5, [0.05, 0.0, 0.0], &block(Part::FrontBumper, [-0.1, 0.345, 0.018], [0.006, 0.14, 0.01], 0.0, ALLOY)),
        // Round lamps on a bar across the nose, with indicators below.
        tube(Part::LampPod, 0.014, Finish::Black, &[[0.22, 0.45, 0.5], [0.34, 0.53, 0.48], [0.34, 0.6, 0.48]]),
        drum(Part::LampPod, [0.34, 0.64, 0.56], [0.34, 0.64, 0.42], 0.088, Finish::Chrome),
        drum(Part::LampPod, [0.34, 0.64, 0.43], [0.34, 0.64, 0.408], 0.078, Finish::HeadLamp),
        drum(Part::LampPod, [0.34, 0.515, 0.5], [0.34, 0.515, 0.43], 0.034, AMBER),
        // Wings over the front wheels, on their stays.
        slab(Part::FrontBumper, (0.575, 0.785), Finish::Paint, &[(0.171, 0.454), (0.226, 0.531), (0.3, 0.59), (0.387, 0.628), (0.481, 0.64), (0.575, 0.627), (0.662, 0.589), (0.736, 0.529), (0.79, 0.452), (0.822, 0.363), (0.801, 0.358), (0.771, 0.442), (0.719, 0.514), (0.651, 0.57), (0.569, 0.606), (0.481, 0.618), (0.393, 0.606), (0.312, 0.571), (0.242, 0.516), (0.19, 0.444)]),
        tube(Part::FrontBumper, 0.011, Finish::Black, &[[0.56, 0.3, 0.52], [0.59, 0.61, 0.5]]),
        // Flared wings at the back, closed towards the body.
        slab(Part::RearBumper, (0.45, 0.8), Finish::Paint, &[(2.27, 0.2), (2.334, 0.332), (2.359, 0.438), (2.413, 0.531), (2.492, 0.605), (2.589, 0.653), (2.695, 0.672), (2.803, 0.659), (2.902, 0.616), (2.984, 0.546), (3.043, 0.455), (3.073, 0.352), (3.047, 0.348), (3.018, 0.444), (2.964, 0.528), (2.887, 0.593), (2.795, 0.633), (2.696, 0.645), (2.597, 0.628), (2.508, 0.583), (2.435, 0.514), (2.384, 0.428), (2.361, 0.33), (2.31, 0.2)]),
        // Louvres and straps on the bonnet.
        row(6, [0.0, 0.0072, 0.06], &block(Part::Bonnet, [0.16, 0.676, 0.72], [0.11, 0.014, 0.022], -0.12, Finish::Black)),
        slab(Part::Bonnet, (0.0, 0.004), Finish::Black, &[(0.62, 0.65), (1.18, 0.715), (1.18, 0.721), (0.62, 0.656)]),
        row(5, [0.0, 0.005, 0.07], &block(Part::Bonnet, [0.338, 0.42, 0.76], [0.02, 0.12, 0.02], 0.0, Finish::Black)),
        // Cockpit with room for two, and a low screen.
        slab(Part::Shell, (-0.36, 0.36), Finish::Black, &[(1.3, 0.66), (2.28, 0.66), (2.28, 0.695), (1.3, 0.695)]),
        slab(Part::Shell, (0.365, 0.4), Finish::Black, &[(1.34, 0.66), (2.28, 0.66), (2.28, 0.71), (1.34, 0.705)]),
        slab(Part::Shell, (-0.33, 0.33), Finish::Glass, &[(1.16, 0.705), (1.18, 0.705), (1.27, 0.81), (1.255, 0.81)]),
        slab(Part::Shell, (-0.34, 0.34), Finish::Black, &[(1.14, 0.7), (1.2, 0.7), (1.2, 0.722), (1.14, 0.718)]),
        // Head rests, and the roll bar with its stays.
        block(Part::Shell, [0.18, 0.76, 2.2], [0.27, 0.2, 0.09], -0.15, Finish::Black),
        tube(Part::Shell, 0.022, Finish::Black, &[[-0.4, 0.66, 2.32], [-0.38, 0.92, 2.32], [-0.28, 1.03, 2.32], [0.28, 1.03, 2.32], [0.38, 0.92, 2.32], [0.4, 0.66, 2.32]]),
        tube(Part::Shell, 0.017, Finish::Black, &[[0.34, 0.97, 2.32], [0.36, 0.68, 2.86]]),
        tube(Part::Shell, 0.015, Finish::Black, &[[-0.38, 0.92, 2.32], [0.36, 0.69, 2.34]]),
        // Exhaust along the left side.
        row(4, [0.0, 0.0, 0.1], &tube(Part::Shell, 0.019, ALLOY, &[[-0.32, 0.47, 0.78], [-0.42, 0.44, 0.82], [-0.45, 0.25, 0.98]])),
        tube(Part::Shell, 0.03, ALLOY, &[[-0.45, 0.25, 0.92], [-0.49, 0.22, 1.35]]),
        drum(Part::Shell, [-0.52, 0.22, 1.3], [-0.52, 0.22, 2.1], 0.06, ALLOY),
        drum(Part::Shell, [-0.53, 0.22, 2.08], [-0.56, 0.21, 2.24], 0.032, Finish::Chrome),
        // The tail: a lid of cloth, lamps, plate and filler.
        slab(Part::Shell, (-0.42, 0.42), Finish::Black, &[(2.4, 0.69), (3.0, 0.69), (3.16, 0.67), (3.16, 0.68), (3.0, 0.7), (2.4, 0.7)]),
        block(Part::RearBumper, [0.0, 0.46, 3.24], [0.92, 0.36, 0.02], 0.0, Finish::Paint),
        block(Part::RearBumper, [0.64, 0.42, 3.075], [0.11, 0.2, 0.05], 0.1, Finish::Black),
        block(Part::RearBumper, [0.64, 0.45, 3.1], [0.09, 0.09, 0.03], 0.1, Finish::TailLamp),
        block(Part::RearBumper, [0.64, 0.36, 3.1], [0.09, 0.05, 0.03], 0.1, AMBER),
        block(Part::RearBumper, [0.0, 0.42, 3.255], [0.5, 0.115, 0.012], 0.0, LICENCE),
        drum(Part::RearBumper, [0.33, 0.58, 3.23], [0.33, 0.58, 3.27], 0.042, Finish::Chrome),
        drum(Part::RearBumper, [0.4, 0.27, 3.2], [0.4, 0.27, 3.262], 0.035, Finish::TailLamp),
    ],
    decals: &[
        // The nose in the second colour, and a stripe up the bonnet.
        decal(View::Top, [0.88, 0.62, 0.04], &[(-0.5, 0.0), (0.5, 0.0), (0.5, 0.3), (0.12, 0.62), (0.12, 1.26), (-0.12, 1.26), (-0.12, 0.62), (-0.5, 0.3)]),
        decal(View::Side, [0.88, 0.62, 0.04], &[(0.0, 0.0), (0.3, 0.0), (0.3, 0.7), (0.0, 0.7)]),
    ],
    // Black, with brown leather.
    inside: Inside { dash: [0.1, 0.1, 0.11], seat: [0.34, 0.18, 0.09], leather: true, bright: [0.42, 0.23, 0.12], ..Inside::PLAIN },
    ..Blueprint::PLAIN
};

/// After the Dallara Formula 3 cars of about 2000: a raised nose, short pods,
/// and wings with few blades.
#[rustfmt::skip]
const JAVELOT: Blueprint = Blueprint {
    long: 4.2,
    wide: 1.845,
    high: 0.98,
    axles: [0.86, 3.535],
    wheel: [0.285, 0.245],
    tuck: 0.0,
    ride: 0.06,
    roof: &[(2.1975, 0.98)],
    roof_plan: &[(0.0, 0.3)],
    doors: &[0.0],
    cabin: Cabin::Single,
    tub: &[
        (0.06, 0.05, 0.25, 0.31),
        (0.16, 0.085, 0.215, 0.355),
        (0.5, 0.125, 0.21, 0.44),
        (0.95, 0.17, 0.2, 0.535),
        (1.5, 0.245, 0.14, 0.625),
        (1.88, 0.305, 0.08, 0.66),
        (2.62, 0.305, 0.07, 0.67),
        (2.67, 0.17, 0.07, 0.95),
        (2.8, 0.17, 0.08, 0.955),
        (3.2, 0.16, 0.1, 0.8),
        (3.6, 0.13, 0.13, 0.57),
        (3.88, 0.1, 0.18, 0.4),
    ],
    pods: &[
        (1.96, 0.5, 0.19, 0.09, 0.43),
        (2.12, 0.51, 0.23, 0.07, 0.46),
        (2.7, 0.47, 0.23, 0.07, 0.42),
        (3.15, 0.34, 0.16, 0.08, 0.33),
        (3.4, 0.25, 0.09, 0.09, 0.26),
    ],
    rims: Rims::Spokes(10),
    paint: [0.02, 0.36, 0.38],
    accent: [0.9, 0.62, 0.05],
    lamps: (0.5, 0.3),
    details: &[
        // Front wing on two stays below the nose.
        slab(Part::FrontBumper, (-0.86, 0.86), Finish::Accent, &[(0.12, 0.085), (0.14, 0.075), (0.4, 0.09), (0.4, 0.1), (0.2, 0.105)]),
        slab(Part::FrontBumper, (0.1, 0.86), Finish::Accent, &[(0.38, 0.115), (0.4, 0.11), (0.55, 0.185), (0.545, 0.195)]),
        slab(Part::FrontBumper, (0.86, 0.878), Finish::Paint, &[(0.06, 0.05), (0.56, 0.05), (0.58, 0.24), (0.3, 0.24), (0.06, 0.12)]),
        slab(Part::FrontBumper, (0.06, 0.075), Finish::Black, &[(0.18, 0.1), (0.42, 0.1), (0.46, 0.25), (0.22, 0.25)]),
        // Lamps for the night in the mouths of the pods.
        drum(Part::FrontBumper, [0.5, 0.29, 2.0], [0.5, 0.29, 1.955], 0.062, Finish::HeadLamp),
        // Boards behind the front wheels.
        slab(Part::Shell, (0.4, 0.412), Finish::Black, &[(1.36, 0.08), (1.86, 0.08), (1.86, 0.3), (1.5, 0.36), (1.36, 0.28)]),
        tube(Part::Shell, 0.01, Finish::Black, &[[0.24, 0.3, 1.6], [0.4, 0.26, 1.6]]),
        // The flat floor.
        slab(Part::Shell, (-0.68, 0.68), Finish::Black, &[(1.8, 0.05), (3.2, 0.05), (3.2, 0.066), (1.8, 0.066)]),
        // Push rods.
        tube(Part::Shell, 0.013, Finish::Black, &[[0.15, 0.48, 0.92], [0.68, 0.19, 0.86]]),
        tube(Part::Shell, 0.013, Finish::Black, &[[0.13, 0.46, 3.4], [0.68, 0.19, 3.535]]),
        tube(Part::Shell, 0.022, STEEL, &[[0.1, 0.285, 3.535], [0.7, 0.285, 3.535]]),
        // Mouth above the driver's head, and sides of the head rest.
        block(Part::Shell, [0.0, 0.885, 2.655], [0.19, 0.085, 0.03], 0.0, Finish::Black),
        slab(Part::Shell, (0.17, 0.29), Finish::Paint, &[(2.2, 0.66), (2.64, 0.66), (2.64, 0.76), (2.45, 0.76)]),
        // Slots over the radiators.
        row(4, [0.0, -0.005, 0.07], &block(Part::Shell, [0.5, 0.445, 2.42], [0.22, 0.012, 0.028], 0.15, Finish::Black)),
        // Exhaust and gearbox.
        drum(Part::Shell, [0.17, 0.4, 3.2], [0.17, 0.42, 3.62], 0.04, ALLOY),
        block(Part::Shell, [0.0, 0.27, 3.86], [0.16, 0.2, 0.26], 0.0, STEEL),
        // Diffuser.
        slab(Part::RearBumper, (-0.42, 0.42), Finish::Black, &[(3.5, 0.05), (4.0, 0.16), (4.0, 0.175), (3.5, 0.066)]),
        slab(Part::RearBumper, (0.4, 0.412), Finish::Black, &[(3.5, 0.05), (4.02, 0.06), (4.02, 0.2), (3.5, 0.08)]),
        slab(Part::RearBumper, (0.14, 0.152), Finish::Black, &[(3.6, 0.05), (4.02, 0.06), (4.02, 0.17), (3.6, 0.08)]),
        // Rear wing: a low blade, two high ones, and the plates.
        slab(Part::Wing, (-0.5, 0.5), Finish::Accent, &[(3.72, 0.36), (3.74, 0.35), (3.98, 0.37), (3.98, 0.385), (3.82, 0.385)]),
        slab(Part::Wing, (-0.5, 0.5), Finish::Accent, &[(3.76, 0.79), (3.78, 0.775), (4.02, 0.815), (4.02, 0.83), (3.86, 0.82)]),
        slab(Part::Wing, (-0.5, 0.5), Finish::Accent, &[(4.0, 0.845), (4.015, 0.84), (4.14, 0.93), (4.13, 0.94)]),
        slab(Part::Wing, (0.5, 0.518), Finish::Paint, &[(3.7, 0.32), (4.08, 0.32), (4.19, 0.6), (4.19, 0.95), (3.7, 0.92)]),
        slab(Part::Wing, (0.06, 0.075), Finish::Black, &[(3.72, 0.3), (3.95, 0.3), (3.95, 0.8), (3.82, 0.8)]),
        // Rain lamp.
        block(Part::RearBumper, [0.0, 0.29, 4.0], [0.12, 0.13, 0.03], 0.0, Finish::Black),
        block(Part::RearBumper, [0.0, 0.29, 4.02], [0.09, 0.1, 0.015], 0.0, Finish::TailLamp),
    ],
    decals: &[
        // A bright arrow from the nose to the pods.
        decal(View::Side, [0.9, 0.9, 0.87], &[(0.0, 0.2), (3.2, 0.0), (3.2, 0.3), (1.4, 0.4)]),
        decal(View::Top, [0.9, 0.62, 0.05], &[(-0.03, 0.0), (0.03, 0.0), (0.14, 1.85), (-0.14, 1.85)]),
        decal(View::Side, [0.9, 0.62, 0.05], &[(2.66, 0.74), (3.7, 0.5), (3.7, 0.58), (2.66, 0.84)]),
    ],
    // Black weave, with yellow pads.
    inside: Inside { dash: [0.11, 0.115, 0.125], seat: [0.13, 0.13, 0.14], bright: [0.66, 0.46, 0.05], ..Inside::PLAIN },
    ..Blueprint::PLAIN
};

/// After the McLaren MP4/4, the Formula 1 car of 1988: hardly higher than its
/// wheels, with a slim nose and long flat pods.
#[rustfmt::skip]
const APEX: Blueprint = Blueprint {
    long: 4.4,
    wide: 2.13,
    high: 0.95,
    axles: [0.94, 3.815],
    wheel: [0.325, 0.33],
    tuck: 0.0,
    ride: 0.05,
    roof: &[(2.3775, 0.95)],
    roof_plan: &[(0.0, 0.3)],
    doors: &[0.0],
    cabin: Cabin::Single,
    tub: &[
        (0.05, 0.06, 0.17, 0.23),
        (0.18, 0.1, 0.13, 0.285),
        (0.6, 0.15, 0.1, 0.375),
        (1.1, 0.2, 0.08, 0.47),
        (1.7, 0.27, 0.06, 0.575),
        (2.06, 0.325, 0.06, 0.64),
        (2.78, 0.33, 0.06, 0.65),
        (2.84, 0.21, 0.06, 0.9),
        (2.94, 0.2, 0.06, 0.89),
        (3.25, 0.2, 0.07, 0.71),
        (3.8, 0.15, 0.1, 0.48),
        (4.1, 0.1, 0.15, 0.38),
    ],
    pods: &[
        (2.12, 0.56, 0.24, 0.07, 0.4),
        (2.3, 0.58, 0.28, 0.06, 0.43),
        (2.95, 0.54, 0.27, 0.06, 0.41),
        (3.35, 0.4, 0.2, 0.07, 0.36),
        (3.75, 0.24, 0.1, 0.08, 0.28),
    ],
    rims: Rims::Spokes(9),
    paint: [0.88, 0.26, 0.02],
    accent: [0.04, 0.04, 0.045],
    lamps: (0.56, 0.25),
    details: &[
        // Front wing: a wide blade through the nose with a flap on each side.
        slab(Part::FrontBumper, (-0.98, 0.98), Finish::Paint, &[(0.08, 0.115), (0.1, 0.1), (0.4, 0.11), (0.4, 0.125), (0.2, 0.135)]),
        slab(Part::FrontBumper, (0.17, 0.98), Finish::Accent, &[(0.38, 0.14), (0.4, 0.13), (0.58, 0.215), (0.575, 0.23)]),
        slab(Part::FrontBumper, (0.98, 1.0), Finish::Accent, &[(0.0, 0.06), (0.6, 0.06), (0.6, 0.29), (0.35, 0.29), (0.0, 0.17)]),
        // Lamps for the night in the mouths of the pods.
        drum(Part::FrontBumper, [0.56, 0.25, 2.17], [0.56, 0.25, 2.115], 0.065, Finish::HeadLamp),
        // The flat floor.
        slab(Part::Shell, (-0.72, 0.72), Finish::Black, &[(1.9, 0.045), (3.4, 0.045), (3.4, 0.06), (1.9, 0.06)]),
        // Small boards behind the front wheels.
        slab(Part::Shell, (0.42, 0.434), Finish::Black, &[(1.42, 0.06), (1.86, 0.06), (1.86, 0.26), (1.5, 0.3), (1.42, 0.24)]),
        tube(Part::Shell, 0.01, Finish::Black, &[[0.25, 0.2, 1.65], [0.42, 0.18, 1.65]]),
        // Pull rods, and drive shafts.
        tube(Part::Shell, 0.013, Finish::Black, &[[0.17, 0.15, 1.0], [0.75, 0.45, 0.94]]),
        tube(Part::Shell, 0.024, STEEL, &[[0.1, 0.325, 3.815], [0.75, 0.325, 3.815]]),
        // Small mouth in the roll hoop over the driver's head.
        block(Part::Shell, [0.0, 0.85, 2.828], [0.2, 0.055, 0.03], 0.0, Finish::Black),
        // Raised sides of the cockpit.
        slab(Part::Shell, (0.2, 0.3), Finish::Paint, &[(2.3, 0.64), (2.8, 0.64), (2.8, 0.72), (2.55, 0.69)]),
        // Slots over the radiators, and gills in the pods.
        row(5, [0.0, -0.002, 0.07], &block(Part::Shell, [0.56, 0.428, 2.45], [0.28, 0.012, 0.03], 0.1, Finish::Black)),
        row(4, [0.0, 0.0, 0.07], &block(Part::Shell, [0.832, 0.25, 2.5], [0.02, 0.14, 0.03], 0.0, Finish::Black)),
        // Turbo pipes and gearbox.
        drum(Part::Shell, [0.24, 0.3, 3.6], [0.24, 0.32, 3.98], 0.045, ALLOY),
        block(Part::Shell, [0.0, 0.27, 4.05], [0.17, 0.2, 0.34], 0.0, STEEL),
        // Diffuser.
        slab(Part::RearBumper, (-0.6, 0.6), Finish::Black, &[(3.6, 0.045), (4.24, 0.2), (4.24, 0.215), (3.6, 0.06)]),
        row(4, [0.3, 0.0, 0.0], &slab(Part::RearBumper, (-0.457, -0.443), Finish::Black, &[(3.7, 0.05), (4.24, 0.06), (4.24, 0.2), (3.7, 0.07)])),
        // Rear wing: one deep blade, two flaps, a low blade and large plates.
        slab(Part::Wing, (-0.49, 0.49), Finish::Accent, &[(3.98, 0.4), (4.0, 0.39), (4.24, 0.42), (4.24, 0.435), (4.08, 0.43)]),
        slab(Part::Wing, (-0.49, 0.49), Finish::Accent, &[(3.86, 0.77), (3.88, 0.745), (4.14, 0.79), (4.14, 0.81), (3.98, 0.8)]),
        slab(Part::Wing, (-0.49, 0.49), Finish::Paint, &[(4.12, 0.825), (4.135, 0.815), (4.27, 0.88), (4.26, 0.895)]),
        slab(Part::Wing, (-0.49, 0.49), Finish::Paint, &[(4.25, 0.905), (4.265, 0.9), (4.34, 0.97), (4.33, 0.98)]),
        slab(Part::Wing, (0.49, 0.51), Finish::Paint, &[(3.8, 0.45), (3.96, 0.32), (4.3, 0.32), (4.39, 0.5), (4.39, 0.99), (4.2, 0.99), (3.8, 0.86)]),
        slab(Part::Wing, (0.07, 0.085), Finish::Black, &[(3.96, 0.3), (4.14, 0.3), (4.1, 0.78), (3.94, 0.78)]),
        // Rain lamp.
        block(Part::RearBumper, [0.0, 0.3, 4.23], [0.12, 0.12, 0.03], 0.0, Finish::Black),
        block(Part::RearBumper, [0.0, 0.3, 4.25], [0.09, 0.09, 0.015], 0.0, Finish::TailLamp),
    ],
    decals: &[
        // Black below, with a step up behind the driver.
        decal(View::Side, [0.04, 0.04, 0.045], &[(0.0, 0.0), (4.4, 0.0), (4.4, 0.4), (3.4, 0.28), (2.0, 0.2), (0.0, 0.17)]),
        decal(View::Side, [0.9, 0.9, 0.87], &[(0.0, 0.17), (2.0, 0.2), (3.4, 0.28), (4.4, 0.4), (4.4, 0.42), (3.4, 0.3), (2.0, 0.22), (0.0, 0.19)]),
        decal(View::Top, [0.04, 0.04, 0.045], &[(-0.03, 0.05), (0.03, 0.05), (0.1, 2.05), (-0.1, 2.05)]),
    ],
    // Black weave, with pads in a dark blue cloth.
    inside: Inside { dash: [0.09, 0.09, 0.1], seat: [0.1, 0.12, 0.2], bright: [0.14, 0.18, 0.32], ..Inside::PLAIN },
    ..Blueprint::PLAIN
};

/// After the Mini Cooper S of 2006 (R56), as raced in cups of its own.
#[rustfmt::skip]
const THISTLE: Blueprint = Blueprint {
    long: 3.72,
    wide: 1.74,
    high: 1.38,
    axles: [0.7, 3.167],
    wheel: [0.315, 0.215],
    tuck: 0.02,
    ride: 0.16,
    deck: &[(0.0, 0.74), (0.12, 0.83), (0.35, 0.89), (1.12, 0.97), (3.3, 1.02), (3.6, 1.01), (3.72, 0.97)],
    haunch: &[(0.0, -0.04), (0.35, -0.05), (1.1, -0.02), (1.4, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.72), (0.4, 0.81), (0.9, 0.83), (2.8, 0.83), (3.3, 0.82), (3.72, 0.74)],
    section: &[(0.0, 0.04), (0.2, 0.01), (0.5, 0.0), (0.75, 0.01), (0.9, 0.035), (1.0, 0.08)],
    nose: &[(0.16, 0.1), (0.3, 0.02), (0.5, 0.0), (0.66, 0.02), (0.8, 0.1)],
    tail: &[(0.16, 0.12), (0.35, 0.0), (0.55, 0.0), (1.0, 0.07)],
    corners: [0.2, 0.16],
    arch: 0.365,
    flare: [0.035, 0.035],
    screens: [1.12, 3.6],
    roof: &[(1.58, 1.33), (2.0, 1.372), (2.5, 1.38), (3.0, 1.365), (3.38, 1.335)],
    roof_plan: &[(1.6, 0.6), (2.6, 0.6), (3.4, 0.56)],
    panes: &[
        [(1.37, 1.01), (2.23, 1.03), (2.23, 1.29), (1.67, 1.28)],
        [(2.3, 1.035), (3.0, 1.05), (3.0, 1.285), (2.3, 1.29)],
        [(3.05, 1.055), (3.46, 1.06), (3.32, 1.265), (3.05, 1.285)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.2, 2.3],
    rims: Rims::Spokes(5),
    number: Some((42, 1.76, 0.63)),
    paint: [0.62, 0.03, 0.03],
    accent: WHITE,
    lamps: (0.56, 0.72),
    details: &[
        bumper(Part::FrontBumper, View::Front, 0.32, Finish::Paint, &[(0.17, 0.0), (0.2, 0.03), (0.5, 0.035), (0.53, 0.0)]),
        // Mouth of six corners in a bright frame, with thin bars.
        plate(Part::FrontBumper, View::Front, 0.036, Finish::Chrome, &[(-0.33, 0.49), (0.33, 0.49), (0.38, 0.59), (0.31, 0.69), (-0.31, 0.69), (-0.38, 0.59)]),
        plate(Part::FrontBumper, View::Front, 0.042, Finish::Black, &[(-0.305, 0.505), (0.305, 0.505), (0.35, 0.59), (0.29, 0.673), (-0.29, 0.673), (-0.35, 0.59)]),
        row(3, [0.0, 0.045, 0.0], &plate(Part::FrontBumper, View::Front, 0.05, Finish::Chrome, &[(-0.29, 0.54), (0.29, 0.54), (0.29, 0.549), (-0.29, 0.549)])),
        plate(Part::FrontBumper, View::Front, 0.042, Finish::Black, &[(-0.44, 0.23), (0.44, 0.23), (0.38, 0.39), (-0.38, 0.39)]),
        row(3, [0.0, 0.04, 0.0], &plate(Part::FrontBumper, View::Front, 0.05, STEEL, &[(-0.38, 0.265), (0.38, 0.265), (0.38, 0.273), (-0.38, 0.273)])),
        // Large round lamps leaning back, and small ones below.
        lamp(Part::FrontBumper, View::Front, (0.575, 0.725), 0.112, [0.04, 0.6], [Finish::HeadLamp, Finish::Chrome]),
        lamp(Part::FrontBumper, View::Front, (0.57, 0.4), 0.05, [0.045, 0.2], [Finish::HeadLamp, Finish::Black]),
        plate(Part::FrontBumper, View::Front, 0.04, Finish::Black, &[(0.5, 0.24), (0.66, 0.25), (0.66, 0.32), (0.5, 0.31)]),
        bumper(Part::FrontBumper, View::Front, 0.35, Finish::Black, &[(0.155, 0.0), (0.157, 0.08), (0.173, 0.08), (0.177, 0.0)]),
        // Scoop on the bonnet.
        slab(Part::Bonnet, (-0.2, 0.2), Finish::Paint, &[(0.44, 0.9), (0.45, 0.965), (0.72, 0.965), (0.72, 0.93)]),
        block(Part::Bonnet, [0.0, 0.942, 0.443], [0.35, 0.032, 0.02], 0.0, Finish::Black),
        plate(Part::Bonnet, View::Top, 0.006, Finish::Black, &[(-0.6, 1.07), (0.6, 1.07), (0.62, 1.12), (-0.62, 1.12)]),
        // Black posts, so that the pale roof floats.
        plate(Part::Shell, View::Side, 0.004, Finish::Black, &[(2.235, 1.03), (2.295, 1.035), (2.295, 1.29), (2.235, 1.29)]),
        plate(Part::Shell, View::Side, 0.004, Finish::Black, &[(3.005, 1.05), (3.045, 1.05), (3.045, 1.285), (3.005, 1.285)]),
        plate(Part::Shell, View::Side, 0.004, Finish::Black, &[(1.24, 1.0), (1.37, 1.01), (1.67, 1.28), (1.6, 1.29)]),
        plate(Part::Shell, View::Side, 0.004, Finish::Black, &[(3.46, 1.055), (3.56, 1.055), (3.4, 1.28), (3.32, 1.265)]),
        plate(Part::Shell, View::Side, 0.006, Finish::Accent, &[(1.6, 1.288), (3.38, 1.285), (3.36, 1.335), (2.6, 1.355), (1.6, 1.33)]),
        // Bright line below the windows.
        plate(Part::Shell, View::Side, 0.008, Finish::Chrome, &[(1.2, 0.965), (2.4, 0.993), (3.56, 1.005), (3.56, 1.018), (2.4, 1.007), (1.2, 0.98)]),
        slab(Part::Shell, (0.79, 0.86), Finish::Black, &[(1.16, 0.12), (2.72, 0.12), (2.72, 0.2), (1.16, 0.2)]),
        // The tail: mouth, plate, upright lamps, twin pipes.
        bumper(Part::RearBumper, View::Rear, 0.3, Finish::Paint, &[(0.17, 0.0), (0.2, 0.03), (0.5, 0.04), (0.53, 0.0)]),
        plate(Part::RearBumper, View::Rear, 0.046, Finish::Black, &[(-0.5, 0.18), (0.5, 0.18), (0.42, 0.33), (-0.42, 0.33)]),
        plate(Part::Shell, View::Rear, 0.012, Finish::Chrome, &[(0.53, 0.6), (0.68, 0.6), (0.68, 0.87), (0.56, 0.87)]),
        plate(Part::Shell, View::Rear, 0.022, Finish::TailLamp, &[(0.545, 0.615), (0.665, 0.615), (0.665, 0.855), (0.572, 0.855)]),
        plate(Part::Shell, View::Rear, 0.028, AMBER, &[(0.555, 0.7), (0.665, 0.7), (0.665, 0.75), (0.56, 0.75)]),
        plate(Part::Shell, View::Rear, 0.012, LICENCE, &[(-0.26, 0.64), (0.26, 0.64), (0.26, 0.755), (-0.26, 0.755)]),
        plate(Part::Shell, View::Rear, 0.022, Finish::Chrome, &[(-0.3, 0.785), (0.3, 0.785), (0.3, 0.815), (-0.3, 0.815)]),
        drum(Part::RearBumper, [0.07, 0.26, 3.5], [0.07, 0.26, 3.79], 0.045, Finish::Chrome),
        // Spoiler at the end of the roof, and the aerial.
        slab(Part::Wing, (-0.55, 0.55), Finish::Accent, &[(3.28, 1.34), (3.34, 1.38), (3.64, 1.4), (3.64, 1.375), (3.42, 1.33)]),
        slab(Part::Wing, (0.55, 0.57), Finish::Black, &[(3.3, 1.31), (3.32, 1.39), (3.66, 1.43), (3.66, 1.35), (3.45, 1.3)]),
        tube(Part::Shell, 0.012, Finish::Black, &[[0.0, 1.35, 1.95], [0.0, 1.5, 2.12]]),
    ],
    decals: &[
        // Pale roof, stripes on the bonnet and black around the wheels.
        decal(View::Top, WHITE, &[(-0.8, 1.56), (0.8, 1.56), (0.8, 3.42), (-0.8, 3.42)]),
        decal(View::Top, WHITE, &[(0.24, 0.0), (0.4, 0.0), (0.4, 1.13), (0.24, 1.13)]),
        decal(View::Side, BLACK, &[(0.319, 0.158), (0.285, 0.272), (0.284, 0.392), (0.317, 0.508), (0.382, 0.609), (0.472, 0.688), (0.581, 0.738), (0.7, 0.755), (0.819, 0.738), (0.928, 0.688), (1.018, 0.609), (1.083, 0.508), (1.116, 0.392), (1.115, 0.272), (1.081, 0.158), (0.881, 0.25), (0.898, 0.305), (0.898, 0.362), (0.882, 0.417), (0.852, 0.465), (0.809, 0.503), (0.757, 0.527), (0.7, 0.535), (0.643, 0.527), (0.591, 0.503), (0.548, 0.465), (0.518, 0.417), (0.502, 0.362), (0.502, 0.305), (0.519, 0.25)]),
        decal(View::Side, BLACK, &[(2.786, 0.158), (2.752, 0.272), (2.751, 0.392), (2.784, 0.508), (2.849, 0.609), (2.939, 0.688), (3.048, 0.738), (3.167, 0.755), (3.286, 0.738), (3.395, 0.688), (3.485, 0.609), (3.55, 0.508), (3.583, 0.392), (3.582, 0.272), (3.548, 0.158), (3.348, 0.25), (3.365, 0.305), (3.365, 0.362), (3.349, 0.417), (3.319, 0.465), (3.276, 0.503), (3.224, 0.527), (3.167, 0.535), (3.11, 0.527), (3.058, 0.503), (3.015, 0.465), (2.985, 0.417), (2.969, 0.362), (2.969, 0.305), (2.986, 0.25)]),
        decal(View::Side, BLACK, &[(0.0, 0.1), (3.72, 0.1), (3.72, 0.235), (0.0, 0.235)]),
        decal(View::Side, WHITE, &[(1.15, 0.25), (2.75, 0.25), (2.75, 0.33), (1.15, 0.29)]),
    ],
    // The large round dials in the middle, round vents, and a silver band.
    inside: Inside {
        cowl: Cowl::Central,
        dials: (0.062, 0.135),
        helm: Helm { radius: 0.178, thick: 0.018, rim: [0.06, 0.06, 0.07], spokes: &[180.0, 80.0, -80.0], spoke: 0.036, hub: 0.05, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.1, 0.1, 0.11],
        band: [0.48, 0.49, 0.51],
        lining: [0.6, 0.6, 0.58],
        seat: [0.4, 0.05, 0.05],
        bright: [0.75, 0.75, 0.73],
        tunnel: 0.12,
        inlays: &[
            Inlay::RoundVent((-0.6, 0.12), 0.045),
            Inlay::RoundVent((0.6, 0.12), 0.045),
            Inlay::RoundVent((0.24, 0.12), 0.036),
            Inlay::Plate((0.42, 0.19), (0.26, 0.07), [0.12, 0.12, 0.13]),
            Inlay::Plate((0.0, 0.165), (0.2, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.0, 0.22), 5, 0.036),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Ford GT40 Mk II that won at Le Mans in 1966: hardly a metre high,
/// with nostrils in the bonnet and a tail cut off square.
#[rustfmt::skip]
const GALE: Blueprint = Blueprint {
    long: 4.14,
    wide: 1.78,
    high: 1.04,
    axles: [0.8, 3.215],
    wheel: [0.335, 0.235],
    tuck: 0.02,
    ride: 0.13,
    deck: &[(0.0, 0.47), (0.3, 0.57), (0.8, 0.635), (1.28, 0.69), (2.4, 0.73), (2.8, 0.775), (3.5, 0.79), (4.14, 0.75)],
    haunch: &[(0.0, 0.0), (0.3, 0.07), (0.8, 0.1), (1.28, 0.03), (1.6, 0.0), (2.4, 0.01), (3.2, 0.04), (4.14, 0.0)],
    crown: 0.02,
    plan: &[(0.0, 0.66), (0.3, 0.8), (0.8, 0.86), (1.6, 0.835), (2.4, 0.84), (3.2, 0.87), (4.14, 0.8)],
    section: &[(0.0, 0.05), (0.3, 0.0), (0.7, 0.02), (0.88, 0.07), (1.0, 0.14)],
    nose: &[(0.13, 0.13), (0.24, 0.03), (0.33, 0.0), (0.42, 0.04), (0.55, 0.17)],
    tail: &[(0.13, 0.16), (0.3, 0.05), (0.5, 0.0), (0.8, 0.0)],
    corners: [0.3, 0.08],
    arch: 0.365,
    flare: [0.015, 0.02],
    screens: [1.28, 3.3],
    roof: &[(1.88, 0.99), (2.05, 1.025), (2.25, 1.04), (2.5, 1.025), (2.72, 0.985)],
    roof_plan: &[(1.8, 0.47), (2.3, 0.47), (2.8, 0.43)],
    waist: &[(1.2, 0.64), (1.6, 0.69), (2.4, 0.67), (2.9, 0.58), (3.4, 0.5)],
    panes: &[
        [(1.58, 0.735), (2.36, 0.755), (2.3, 0.965), (1.97, 0.965)],
        [(2.6, 0.81), (2.78, 0.82), (2.68, 0.94), (2.56, 0.94)],
    ],
    frames: [0.03, 0.05],
    doors: &[1.32, 2.42],
    rims: Rims::Spokes(6),
    number: Some((8, 1.88, 0.43)),
    paint: [0.03, 0.1, 0.34],
    accent: WHITE,
    lamps: (0.6, 0.5),
    details: &[
        // Low mouth, with a round lamp on each side of it.
        plate(Part::FrontBumper, View::Front, 0.012, Finish::Black, &[(-0.36, 0.24), (0.36, 0.24), (0.33, 0.35), (-0.33, 0.35)]),
        row(2, [0.0, 0.035, 0.0], &plate(Part::FrontBumper, View::Front, 0.02, STEEL, &[(-0.33, 0.275), (0.33, 0.275), (0.33, 0.282), (-0.33, 0.282)])),
        lamp(Part::FrontBumper, View::Front, (0.47, 0.295), 0.055, [0.02, 0.2], [Finish::HeadLamp, Finish::Black]),
        plate(Part::FrontBumper, View::Front, 0.012, AMBER, &[(0.57, 0.28), (0.64, 0.285), (0.64, 0.325), (0.57, 0.32)]),
        // Deep square lamp housings, each with a large round lamp.
        plate(Part::FrontBumper, View::Front, 0.008, Finish::Black, &[(0.44, 0.415), (0.7, 0.42), (0.72, 0.6), (0.46, 0.565)]),
        lamp(Part::FrontBumper, View::Front, (0.61, 0.5), 0.08, [0.045, 0.2], [Finish::HeadLamp, Finish::Chrome]),
        bumper(Part::FrontBumper, View::Front, 0.35, Finish::Black, &[(0.13, 0.0), (0.132, 0.03), (0.148, 0.03), (0.152, 0.0)]),
        // Two nostrils in the bonnet, where the radiator's air comes out.
        plate(Part::Bonnet, View::Top, 0.012, Finish::Black, &[(0.05, 0.6), (0.34, 0.6), (0.31, 0.82), (0.05, 0.82)]),
        plate(Part::Bonnet, View::Top, 0.03, Finish::Paint, &[(0.05, 0.72), (0.33, 0.72), (0.31, 0.84), (0.05, 0.84)]),
        plate(Part::Bonnet, View::Top, 0.006, Finish::Black, &[(-0.5, 1.22), (0.5, 1.22), (0.56, 1.28), (-0.56, 1.28)]),
        tube(Part::Shell, 0.008, Finish::Black, &[[0.05, 0.725, 1.27], [-0.1, 0.9, 1.6]]),
        // Vents behind the front wheels, and the scoops ahead of the rear ones.
        row(3, [0.05, 0.0, 0.0], &plate(Part::Shell, View::Side, 0.006, Finish::Black, &[(1.2, 0.5), (1.225, 0.5), (1.225, 0.62), (1.2, 0.62)])),
        plate(Part::Shell, View::Side, 0.008, Finish::Black, &[(2.47, 0.5), (2.68, 0.52), (2.74, 0.7), (2.52, 0.7)]),
        plate(Part::Shell, View::Side, 0.02, Finish::Paint, &[(2.62, 0.5), (2.8, 0.55), (2.84, 0.7), (2.68, 0.7)]),
        // Tall scoops on the tail for the brakes and the oil.
        slab(Part::Shell, (0.55, 0.7), Finish::Paint, &[(2.76, 0.79), (2.79, 0.9), (2.95, 0.91), (3.3, 0.82), (3.3, 0.78)]),
        block(Part::Shell, [0.625, 0.845, 2.768], [0.12, 0.08, 0.02], 0.25, Finish::Black),
        // Filler caps beside the windscreen.
        drum(Part::Shell, [0.7, 0.69, 1.36], [0.7, 0.735, 1.36], 0.05, ALLOY),
        // Slots over the engine.
        row(3, [0.0, 0.09, 0.0], &plate(Part::Shell, View::Top, 0.01, Finish::Black, &[(-0.36, 3.42), (0.36, 3.42), (0.36, 3.46), (-0.36, 3.46)])),
        // The tail: a net from side to side, round lamps, pipes in the middle.
        plate(Part::Shell, View::Rear, 0.012, Finish::Black, &[(-0.7, 0.42), (0.7, 0.42), (0.7, 0.7), (-0.7, 0.7)]),
        row(4, [0.0, 0.065, 0.0], &plate(Part::Shell, View::Rear, 0.018, STEEL, &[(-0.46, 0.45), (0.46, 0.45), (0.46, 0.456), (-0.46, 0.456)])),
        lamp(Part::Shell, View::Rear, (0.62, 0.62), 0.05, [0.03, 0.0], [Finish::TailLamp, Finish::Chrome]),
        lamp(Part::Shell, View::Rear, (0.62, 0.5), 0.045, [0.03, 0.0], [AMBER, Finish::Chrome]),
        drum(Part::Shell, [0.11, 0.56, 3.9], [0.11, 0.57, 4.28], 0.062, ALLOY),
        drum(Part::Shell, [0.11, 0.57, 4.27], [0.11, 0.57, 4.285], 0.05, Finish::Black),
        plate(Part::RearBumper, View::Rear, 0.02, LICENCE, &[(-0.25, 0.28), (0.25, 0.28), (0.25, 0.39), (-0.25, 0.39)]),
        block(Part::RearBumper, [0.0, 0.19, 3.98], [0.34, 0.13, 0.28], 0.0, STEEL),
        // Lip along the end of the tail.
        slab(Part::Wing, (-0.68, 0.68), Finish::Paint, &[(3.95, 0.765), (4.12, 0.805), (4.14, 0.805), (4.12, 0.74)]),
    ],
    decals: &[
        // Two stripes from end to end, and a band along the sills.
        decal(View::Top, WHITE, &[(0.05, 0.0), (0.25, 0.0), (0.25, 4.14), (0.05, 4.14)]),
        decal(View::Side, WHITE, &[(1.2, 0.19), (2.8, 0.19), (2.8, 0.25), (1.2, 0.25)]),
    ],
    // A flat black board with a row of round dials, between bare metal.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.052, 0.13),
        helm: Helm { radius: 0.175, thick: 0.014, rim: [0.1, 0.06, 0.04], spokes: &[180.0, 90.0, -90.0], spoke: 0.026, hub: 0.036, square: false },
        seats: Seats::Shell,
        lever: Lever::Short,
        dash: [0.08, 0.08, 0.085],
        band: [0.06, 0.06, 0.065],
        lining: [0.46, 0.47, 0.49],
        seat: [0.13, 0.15, 0.2],
        leather: true,
        bright: [0.55, 0.56, 0.58],
        tunnel: 0.05,
        inlays: &[
            Inlay::Dial((-0.13, 0.12), 0.032),
            Inlay::Dial((-0.05, 0.12), 0.032),
            Inlay::Dial((0.03, 0.12), 0.032),
            Inlay::Dial((0.11, 0.12), 0.032),
            Inlay::Knobs((0.0, 0.2), 7, 0.045),
            Inlay::Plate((0.38, 0.16), (0.2, 0.09), [0.3, 0.31, 0.33]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Porsche 911 GT3 R (991): the well-known roof on a very wide body,
/// with vents all over and a wing as wide as the car.
#[rustfmt::skip]
const FALCHION: Blueprint = Blueprint {
    long: 4.6,
    wide: 2.0,
    high: 1.25,
    axles: [1.02, 3.483],
    wheel: [0.345, 0.3],
    tuck: 0.02,
    ride: 0.11,
    deck: &[(0.0, 0.53), (0.3, 0.65), (0.8, 0.745), (1.42, 0.85), (2.5, 0.89), (3.1, 0.91), (3.8, 0.865), (4.3, 0.76), (4.6, 0.7)],
    haunch: &[(0.0, 0.02), (0.3, 0.09), (0.8, 0.1), (1.42, 0.03), (2.5, 0.0), (3.1, 0.02), (3.8, 0.03), (4.6, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.8), (0.3, 0.9), (0.8, 0.94), (1.42, 0.895), (2.5, 0.89), (3.1, 0.95), (3.8, 0.95), (4.6, 0.84)],
    section: &[(0.0, 0.04), (0.3, 0.0), (0.72, 0.015), (0.9, 0.07), (1.0, 0.14)],
    nose: &[(0.11, 0.05), (0.3, 0.0), (0.45, 0.02), (0.7, 0.2)],
    tail: &[(0.11, 0.2), (0.35, 0.03), (0.5, 0.0), (0.7, 0.08)],
    corners: [0.32, 0.26],
    arch: 0.385,
    flare: [0.03, 0.03],
    screens: [1.42, 3.95],
    roof: &[(2.02, 1.195), (2.3, 1.24), (2.55, 1.25), (2.9, 1.215), (3.2, 1.145)],
    roof_plan: &[(2.0, 0.56), (2.6, 0.55), (3.3, 0.48)],
    waist: &[(1.3, 0.74), (2.5, 0.75), (3.2, 0.68), (4.0, 0.53)],
    panes: &[
        [(1.73, 0.89), (2.62, 0.92), (2.56, 1.175), (2.11, 1.165)],
        [(2.69, 0.925), (3.26, 0.95), (3.04, 1.105), (2.63, 1.175)],
    ],
    frames: [0.04, 0.06],
    doors: &[1.52, 2.68],
    rims: Rims::Spokes(10),
    number: Some((91, 2.1, 0.55)),
    paint: [0.5, 0.52, 0.55],
    accent: [0.36, 0.62, 0.04],
    lamps: (0.7, 0.67),
    details: &[
        // One wide mouth in three parts, with a blade below.
        bumper(Part::FrontBumper, View::Front, 0.45, Finish::Paint, &[(0.12, 0.0), (0.15, 0.03), (0.48, 0.035), (0.52, 0.0)]),
        plate(Part::FrontBumper, View::Front, 0.045, Finish::Black, &[(-0.42, 0.17), (0.42, 0.17), (0.48, 0.42), (-0.48, 0.42)]),
        row(3, [0.0, 0.065, 0.0], &plate(Part::FrontBumper, View::Front, 0.052, STEEL, &[(-0.42, 0.215), (0.42, 0.215), (0.42, 0.222), (-0.42, 0.222)])),
        plate(Part::FrontBumper, View::Front, 0.045, Finish::Black, &[(0.5, 0.17), (0.8, 0.18), (0.82, 0.4), (0.56, 0.42)]),
        plate(Part::FrontBumper, View::Front, 0.055, Finish::HeadLamp, &[(0.58, 0.385), (0.8, 0.375), (0.8, 0.4), (0.58, 0.41)]),
        bumper(Part::FrontBumper, View::Front, 0.45, Finish::Black, &[(0.105, 0.0), (0.107, 0.09), (0.123, 0.09), (0.127, 0.0)]),
        // Small blades on the corners.
        slab(Part::FrontBumper, (0.86, 0.985), Finish::Black, &[(0.3, 0.3), (0.62, 0.42), (0.62, 0.435), (0.3, 0.315)]),
        // Upright round lamps.
        lamp(Part::FrontBumper, View::Front, (0.7, 0.655), 0.115, [0.02, 0.65], [Finish::Black, Finish::Paint]),
        lamp(Part::FrontBumper, View::Front, (0.7, 0.66), 0.088, [0.035, 0.65], [Finish::HeadLamp, Finish::Black]),
        // The large vent behind the radiator.
        plate(Part::Bonnet, View::Top, 0.008, Finish::Black, &[(-0.42, 0.62), (0.42, 0.62), (0.3, 0.98), (-0.3, 0.98)]),
        slab(Part::Bonnet, (-0.012, 0.012), Finish::Paint, &[(0.6, 0.72), (1.0, 0.79), (1.0, 0.83), (0.6, 0.76)]),
        plate(Part::Bonnet, View::Top, 0.035, Finish::Paint, &[(-0.43, 0.56), (0.43, 0.56), (0.42, 0.66), (-0.42, 0.66)]),
        plate(Part::Bonnet, View::Top, 0.006, Finish::Black, &[(-0.62, 1.35), (0.62, 1.35), (0.64, 1.42), (-0.64, 1.42)]),
        // Slots over the front wheels, and the outlets behind them.
        row(3, [0.0, 0.065, 0.0], &plate(Part::Shell, View::Top, 0.02, Finish::Black, &[(0.62, 0.92), (0.78, 0.92), (0.78, 0.95), (0.62, 0.95)])),
        plate(Part::Shell, View::Side, 0.01, Finish::Black, &[(1.47, 0.2), (1.62, 0.2), (1.56, 0.62), (1.47, 0.66)]),
        // Intake ahead of the rear wheel.
        plate(Part::Shell, View::Side, 0.012, Finish::Black, &[(2.8, 0.5), (3.02, 0.62), (3.05, 0.76), (2.86, 0.72)]),
        slab(Part::Shell, (0.82, 0.96), Finish::Black, &[(1.5, 0.08), (3.04, 0.08), (3.04, 0.17), (1.5, 0.17)]),
        // Slats over the engine.
        row(4, [0.0, 0.065, 0.0], &plate(Part::Shell, View::Top, 0.012, Finish::Black, &[(-0.42, 3.98), (0.42, 3.98), (0.4, 4.01), (-0.4, 4.01)])),
        // The tail: a thin lamp from side to side over black nets.
        plate(Part::Shell, View::Rear, 0.01, Finish::Black, &[(-0.8, 0.59), (0.8, 0.59), (0.79, 0.68), (-0.79, 0.68)]),
        plate(Part::Shell, View::Rear, 0.02, Finish::TailLamp, &[(0.3, 0.605), (0.79, 0.605), (0.78, 0.665), (0.36, 0.65)]),
        plate(Part::Shell, View::Rear, 0.02, Finish::TailLamp, &[(-0.3, 0.625), (0.3, 0.625), (0.3, 0.64), (-0.3, 0.64)]),
        bumper(Part::RearBumper, View::Rear, 0.4, Finish::Paint, &[(0.24, 0.0), (0.28, 0.03), (0.52, 0.035), (0.56, 0.0)]),
        plate(Part::RearBumper, View::Rear, 0.045, Finish::Black, &[(0.42, 0.3), (0.8, 0.3), (0.8, 0.5), (0.48, 0.5)]),
        plate(Part::RearBumper, View::Rear, 0.045, LICENCE, &[(-0.26, 0.42), (0.26, 0.42), (0.26, 0.53), (-0.26, 0.53)]),
        // Two pipes in the middle, and the diffuser.
        plate(Part::RearBumper, View::Rear, 0.045, Finish::Black, &[(-0.36, 0.25), (0.36, 0.25), (0.34, 0.39), (-0.34, 0.39)]),
        drum(Part::RearBumper, [0.075, 0.32, 4.4], [0.075, 0.32, 4.7], 0.058, Finish::Chrome),
        slab(Part::RearBumper, (-0.8, 0.8), Finish::Black, &[(4.0, 0.09), (4.68, 0.17), (4.68, 0.19), (4.0, 0.11)]),
        row(4, [0.36, 0.0, 0.0], &slab(Part::RearBumper, (-0.547, -0.533), Finish::Black, &[(4.1, 0.08), (4.68, 0.08), (4.68, 0.25), (4.1, 0.2)])),
        // The wing on two arms.
        slab(Part::Wing, (0.4, 0.42), Finish::Black, &[(4.06, 0.8), (4.3, 0.74), (4.5, 1.2), (4.36, 1.2)]),
        slab(Part::Wing, (-0.92, 0.92), Finish::Black, &[(4.26, 1.2), (4.29, 1.18), (4.6, 1.205), (4.61, 1.225), (4.38, 1.23)]),
        slab(Part::Wing, (-0.92, 0.92), Finish::Accent, &[(4.58, 1.235), (4.595, 1.225), (4.69, 1.29), (4.68, 1.3)]),
        slab(Part::Wing, (0.92, 0.94), Finish::Accent, &[(4.22, 1.09), (4.66, 1.09), (4.71, 1.14), (4.71, 1.31), (4.5, 1.29), (4.22, 1.24)]),
        // Hatch in the roof, and the aerial.
        plate(Part::Shell, View::Top, 0.012, Finish::Black, &[(-0.13, 2.14), (0.13, 2.14), (0.13, 2.2), (-0.13, 2.2)]),
        tube(Part::Shell, 0.01, Finish::Black, &[[0.0, 1.24, 2.75], [0.0, 1.36, 2.85]]),
    ],
    decals: &[
        // A broad green band that climbs to the hips, and one on top.
        decal(View::Side, [0.36, 0.62, 0.04], &[(0.0, 0.18), (1.5, 0.18), (2.9, 0.4), (4.6, 0.72), (4.6, 1.0), (3.6, 1.0), (2.6, 0.5), (1.5, 0.28), (0.0, 0.3)]),
        decal(View::Side, BLACK, &[(1.5, 0.29), (2.6, 0.51), (3.55, 1.0), (3.45, 1.0), (2.55, 0.53), (1.5, 0.32)]),
        decal(View::Top, [0.36, 0.62, 0.04], &[(-0.3, 0.0), (0.3, 0.0), (0.42, 1.42), (-0.42, 1.42)]),
        decal(View::Top, [0.36, 0.62, 0.04], &[(-0.3, 2.0), (0.3, 2.0), (0.24, 3.3), (-0.24, 3.3)]),
    ],
    // Black weave: a square display, a flat wheel full of buttons, and a
    // panel of switches in the middle. The gears are changed at the wheel.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.048, 0.115),
        helm: Helm { radius: 0.165, thick: 0.019, rim: [0.05, 0.05, 0.055], spokes: &[90.0, -90.0, 140.0, -140.0], spoke: 0.05, hub: 0.066, square: true },
        seats: Seats::Shell,
        lever: Lever::None,
        dash: [0.09, 0.09, 0.1],
        band: [0.12, 0.125, 0.135],
        lining: [0.5, 0.52, 0.55],
        seat: [0.08, 0.08, 0.09],
        bright: [0.36, 0.6, 0.06],
        tunnel: 0.24,
        inlays: &[
            Inlay::Screen((-0.06, 0.12), (0.15, 0.06), [0.04, 0.14, 0.24]),
            Inlay::Plate((0.0, 0.2), (0.28, 0.07), [0.04, 0.04, 0.045]),
            Inlay::Knobs((0.0, 0.185), 6, 0.042),
            Inlay::Knobs((0.0, 0.218), 6, 0.042),
            Inlay::RoundVent((0.6, 0.12), 0.036),
            Inlay::RoundVent((-0.62, 0.12), 0.036),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the BMW M3 (E30) of the German touring car races: an upright saloon
/// with two doors, square hips and a wing on the boot.
#[rustfmt::skip]
const TORRENT: Blueprint = Blueprint {
    long: 4.35,
    wide: 1.7,
    high: 1.34,
    axles: [0.79, 3.355],
    wheel: [0.32, 0.225],
    tuck: 0.01,
    ride: 0.14,
    deck: &[(0.0, 0.73), (0.05, 0.765), (0.7, 0.835), (1.3, 0.885), (3.3, 0.915), (3.66, 0.95), (4.3, 0.945), (4.35, 0.92)],
    haunch: &[(0.0, -0.015), (4.35, -0.02)],
    crown: 0.015,
    plan: &[(0.0, 0.74), (0.25, 0.775), (0.8, 0.79), (3.5, 0.79), (4.0, 0.775), (4.35, 0.735)],
    section: &[(0.0, 0.03), (0.15, 0.005), (0.6, 0.0), (0.85, 0.012), (1.0, 0.045)],
    nose: &[(0.14, 0.02), (0.4, 0.0), (0.52, 0.03), (0.73, -0.01), (0.77, 0.02)],
    tail: &[(0.14, 0.12), (0.4, 0.03), (0.55, 0.0), (0.93, 0.03)],
    corners: [0.08, 0.07],
    arch: 0.36,
    flare: [0.06, 0.06],
    boxy: true,
    screens: [1.3, 3.56],
    roof: &[(1.86, 1.295), (2.05, 1.325), (2.5, 1.34), (2.85, 1.325), (3.05, 1.295)],
    roof_plan: &[(1.8, 0.585), (3.1, 0.57)],
    panes: &[
        [(1.53, 0.925), (2.46, 0.94), (2.46, 1.245), (1.95, 1.24)],
        [(2.53, 0.94), (3.13, 0.95), (3.0, 1.235), (2.53, 1.245)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.33, 2.5],
    rims: Rims::Spokes(10),
    number: Some((5, 1.92, 0.6)),
    paint: [0.88, 0.6, 0.03],
    accent: [0.03, 0.05, 0.16],
    lamps: (0.52, 0.655),
    details: &[
        // Deep square bumper with intakes, and a blade under it.
        bumper(Part::FrontBumper, View::Front, 0.3, Finish::Paint, &[(0.14, 0.02), (0.17, 0.07), (0.38, 0.08), (0.4, 0.1), (0.52, 0.1), (0.55, 0.02)]),
        plate(Part::FrontBumper, View::Front, 0.09, Finish::Black, &[(-0.4, 0.2), (0.4, 0.2), (0.4, 0.35), (-0.4, 0.35)]),
        plate(Part::FrontBumper, View::Front, 0.09, Finish::Black, &[(0.47, 0.2), (0.68, 0.2), (0.68, 0.34), (0.47, 0.34)]),
        plate(Part::FrontBumper, View::Front, 0.105, Finish::Black, &[(-0.7, 0.4), (0.7, 0.4), (0.7, 0.425), (-0.7, 0.425)]),
        plate(Part::FrontBumper, View::Front, 0.11, AMBER, &[(0.45, 0.44), (0.68, 0.44), (0.68, 0.5), (0.45, 0.5)]),
        slab(Part::FrontBumper, (-0.76, 0.76), Finish::Black, &[(-0.13, 0.115), (0.3, 0.115), (0.3, 0.135), (-0.13, 0.135)]),
        // Black face with four round lamps and two upright grilles.
        plate(Part::FrontBumper, View::Front, 0.01, Finish::Black, &[(-0.7, 0.56), (0.7, 0.56), (0.7, 0.735), (-0.7, 0.735)]),
        row(4, [0.0, 0.036, 0.0], &plate(Part::FrontBumper, View::Front, 0.018, STEEL, &[(-0.3, 0.59), (0.3, 0.59), (0.3, 0.597), (-0.3, 0.597)])),
        lamp(Part::FrontBumper, View::Front, (0.595, 0.65), 0.075, [0.035, 0.0], [Finish::HeadLamp, Finish::Black]),
        lamp(Part::FrontBumper, View::Front, (0.415, 0.65), 0.068, [0.035, 0.0], [Finish::HeadLamp, Finish::Black]),
        plate(Part::FrontBumper, View::Front, 0.035, Finish::Chrome, &[(0.008, 0.565), (0.1, 0.565), (0.115, 0.59), (0.115, 0.725), (0.095, 0.745), (0.008, 0.745)]),
        plate(Part::FrontBumper, View::Front, 0.042, Finish::Black, &[(0.02, 0.58), (0.09, 0.58), (0.101, 0.595), (0.101, 0.72), (0.088, 0.732), (0.02, 0.732)]),
        // Slot at the end of the bonnet, and pins at its front.
        plate(Part::Bonnet, View::Top, 0.006, Finish::Black, &[(-0.6, 1.2), (0.6, 1.2), (0.62, 1.29), (-0.62, 1.29)]),
        plate(Part::Bonnet, View::Top, 0.012, Finish::Chrome, &[(0.5, 0.2), (0.53, 0.2), (0.53, 0.23), (0.5, 0.23)]),
        // Black strip along the sides, the sills and a pipe out of one.
        plate(Part::Shell, View::Side, 0.012, Finish::Black, &[(1.24, 0.47), (1.6, 0.47), (1.6, 0.5), (1.24, 0.5)]),
        plate(Part::Shell, View::Side, 0.012, Finish::Black, &[(2.24, 0.47), (2.92, 0.47), (2.92, 0.5), (2.24, 0.5)]),
        slab(Part::Shell, (0.74, 0.83), Finish::Paint, &[(1.24, 0.12), (2.92, 0.12), (2.92, 0.22), (1.24, 0.22)]),
        drum(Part::RearBumper, [-0.5, 0.21, 4.1], [-0.5, 0.21, 4.46], 0.05, Finish::Chrome),
        // Black around the windows.
        plate(Part::Shell, View::Side, 0.004, Finish::Black, &[(2.465, 0.94), (2.525, 0.94), (2.525, 1.245), (2.465, 1.245)]),
        plate(Part::Shell, View::Side, 0.008, Finish::Black, &[(1.42, 0.895), (3.2, 0.92), (3.2, 0.94), (1.42, 0.92)]),
        // The tail: lamps like an L, a plate, and the bumper.
        bumper(Part::RearBumper, View::Rear, 0.32, Finish::Paint, &[(0.2, 0.02), (0.23, 0.06), (0.4, 0.09), (0.53, 0.09), (0.56, 0.02)]),
        plate(Part::RearBumper, View::Rear, 0.095, Finish::Black, &[(-0.7, 0.4), (0.7, 0.4), (0.7, 0.425), (-0.7, 0.425)]),
        plate(Part::RearBumper, View::Rear, 0.075, Finish::Black, &[(-0.45, 0.24), (0.45, 0.24), (0.45, 0.34), (-0.45, 0.34)]),
        plate(Part::Shell, View::Rear, 0.01, Finish::Black, &[(-0.7, 0.61), (0.7, 0.61), (0.69, 0.84), (0.42, 0.84), (0.36, 0.76), (-0.36, 0.76), (-0.42, 0.84), (-0.69, 0.84)]),
        plate(Part::Shell, View::Rear, 0.02, Finish::TailLamp, &[(0.3, 0.63), (0.68, 0.63), (0.675, 0.825), (0.44, 0.825), (0.42, 0.73), (0.3, 0.73)]),
        plate(Part::Shell, View::Rear, 0.028, AMBER, &[(0.56, 0.72), (0.675, 0.72), (0.67, 0.815), (0.56, 0.815)]),
        plate(Part::Shell, View::Rear, 0.028, Finish::Plain([0.75, 0.75, 0.75]), &[(0.31, 0.64), (0.4, 0.64), (0.4, 0.72), (0.31, 0.72)]),
        plate(Part::Shell, View::Rear, 0.02, LICENCE, &[(-0.26, 0.63), (0.26, 0.63), (0.26, 0.74), (-0.26, 0.74)]),
        // The wing: a blade on two ends that stand on the boot.
        slab(Part::Wing, (-0.7, 0.7), Finish::Paint, &[(4.0, 1.135), (4.03, 1.12), (4.36, 1.165), (4.36, 1.185), (4.12, 1.165)]),
        slab(Part::Wing, (0.66, 0.7), Finish::Paint, &[(4.0, 0.93), (4.32, 0.93), (4.37, 1.12), (4.37, 1.2), (4.0, 1.15)]),
        slab(Part::Wing, (-0.7, 0.7), Finish::Accent, &[(4.33, 1.18), (4.345, 1.17), (4.42, 1.215), (4.41, 1.225)]),
        tube(Part::Shell, 0.01, Finish::Black, &[[0.0, 1.32, 2.7], [0.0, 1.47, 2.85]]),
    ],
    decals: &[
        // Dark blue from the rear wheels up over the boot, with a pale edge.
        decal(View::Side, [0.03, 0.05, 0.16], &[(2.75, 0.0), (4.35, 0.0), (4.35, 1.0), (3.65, 1.0)]),
        decal(View::Side, WHITE, &[(2.65, 0.0), (2.75, 0.0), (3.65, 1.0), (3.55, 1.0)]),
        decal(View::Top, [0.03, 0.05, 0.16], &[(-1.0, 3.6), (1.0, 3.6), (1.0, 4.4), (-1.0, 4.4)]),
        decal(View::Top, [0.03, 0.05, 0.16], &[(-0.36, 0.0), (0.0, 0.0), (0.42, 1.3), (-0.1, 1.3)]),
        decal(View::Top, WHITE, &[(0.0, 0.0), (0.08, 0.0), (0.51, 1.3), (0.42, 1.3)]),
    ],
    // The dashboard of the road car, turned towards the driver, around a cage.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.056, 0.145),
        helm: Helm { radius: 0.18, thick: 0.017, rim: [0.06, 0.06, 0.065], spokes: &[180.0, 75.0, -75.0], spoke: 0.034, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.14, 0.145, 0.155],
        band: [0.1, 0.1, 0.11],
        lining: [0.62, 0.6, 0.52],
        seat: [0.07, 0.1, 0.26],
        bright: [0.7, 0.7, 0.68],
        tunnel: 0.16,
        inlays: &[
            Inlay::Vent((-0.04, 0.11), (0.17, 0.042)),
            Inlay::Vent((0.6, 0.11), (0.1, 0.042)),
            Inlay::Vent((-0.62, 0.11), (0.06, 0.042)),
            Inlay::Dial((-0.09, 0.175), 0.027),
            Inlay::Dial((-0.03, 0.175), 0.027),
            Inlay::Dial((0.03, 0.175), 0.027),
            Inlay::Knobs((-0.03, 0.222), 4, 0.045),
            Inlay::Plate((0.38, 0.19), (0.34, 0.085), [0.17, 0.175, 0.185]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Porsche 917 with the long tail, as at Le Mans in 1971: the driver
/// sits close behind the front axle, and a third of the car is tail.
#[rustfmt::skip]
const LONGTAIL: Blueprint = Blueprint {
    long: 4.78,
    wide: 1.88,
    high: 0.94,
    axles: [0.92, 3.22],
    wheel: [0.315, 0.27],
    tuck: 0.03,
    ride: 0.1,
    deck: &[(0.0, 0.33), (0.3, 0.46), (0.75, 0.56), (1.12, 0.62), (2.2, 0.68), (3.0, 0.74), (3.7, 0.725), (4.78, 0.6)],
    haunch: &[(0.0, 0.0), (0.4, 0.09), (0.9, 0.13), (1.4, 0.05), (2.4, 0.02), (3.2, 0.04), (4.0, 0.03), (4.78, 0.03)],
    crown: 0.02,
    plan: &[(0.0, 0.7), (0.3, 0.86), (0.9, 0.92), (1.8, 0.89), (2.5, 0.9), (3.2, 0.93), (4.0, 0.9), (4.78, 0.82)],
    section: &[(0.0, 0.05), (0.2, 0.01), (0.45, 0.0), (0.7, 0.025), (0.88, 0.08), (1.0, 0.16)],
    nose: &[(0.1, 0.06), (0.2, 0.0), (0.28, 0.02), (0.42, 0.2)],
    tail: &[(0.1, 0.3), (0.3, 0.12), (0.5, 0.0), (0.7, 0.0)],
    corners: [0.4, 0.06],
    arch: 0.345,
    flare: [0.012, 0.012],
    screens: [1.12, 3.3],
    roof: &[(1.68, 0.885), (1.85, 0.925), (2.05, 0.94), (2.3, 0.93), (2.55, 0.89)],
    roof_plan: &[(1.6, 0.42), (2.1, 0.43), (2.6, 0.37)],
    waist: &[(1.0, 0.6), (1.5, 0.66), (2.3, 0.62), (3.4, 0.42)],
    panes: &[
        [(1.42, 0.665), (2.2, 0.7), (2.15, 0.875), (1.76, 0.87)],
        [(2.27, 0.71), (2.68, 0.745), (2.5, 0.835), (2.22, 0.87)],
    ],
    frames: [0.025, 0.05],
    doors: &[1.36, 2.25],
    rims: Rims::Spokes(5),
    number: Some((17, 1.82, 0.4)),
    paint: [0.85, 0.83, 0.76],
    accent: [0.05, 0.36, 0.13],
    lamps: (0.62, 0.42),
    details: &[
        // Wide low mouth, with slots for the brakes beside it.
        plate(Part::FrontBumper, View::Front, 0.022, Finish::Black, &[(-0.3, 0.17), (0.3, 0.17), (0.28, 0.265), (-0.28, 0.265)]),
        plate(Part::FrontBumper, View::Front, 0.022, Finish::Black, &[(0.38, 0.18), (0.56, 0.185), (0.56, 0.26), (0.38, 0.26)]),
        bumper(Part::FrontBumper, View::Front, 0.35, Finish::Black, &[(0.1, 0.0), (0.102, 0.02), (0.118, 0.02), (0.122, 0.0)]),
        // Long clear covers in the wings, with two lamps under each.
        plate(Part::FrontBumper, View::Front, 0.006, Finish::Black, &[(0.47, 0.33), (0.72, 0.33), (0.73, 0.53), (0.55, 0.52)]),
        lamp(Part::FrontBumper, View::Front, (0.64, 0.43), 0.066, [0.035, 0.45], [Finish::HeadLamp, ALLOY]),
        lamp(Part::FrontBumper, View::Front, (0.54, 0.365), 0.046, [0.03, 0.45], [Finish::HeadLamp, ALLOY]),
        plate(Part::FrontBumper, View::Front, 0.012, AMBER, &[(0.62, 0.275), (0.7, 0.28), (0.7, 0.305), (0.62, 0.3)]),
        // Vents over the front wheels and in the bonnet.
        row(4, [0.0, 0.055, 0.0], &plate(Part::Shell, View::Top, 0.014, Finish::Black, &[(0.62, 0.84), (0.8, 0.84), (0.8, 0.865), (0.62, 0.865)])),
        plate(Part::Bonnet, View::Top, 0.01, Finish::Black, &[(0.08, 0.46), (0.34, 0.46), (0.3, 0.58), (0.08, 0.58)]),
        tube(Part::Shell, 0.008, Finish::Black, &[[0.0, 0.65, 1.12], [-0.08, 0.84, 1.5]]),
        // Outlets behind the front wheels.
        plate(Part::Shell, View::Side, 0.02, Finish::Black, &[(1.3, 0.2), (1.42, 0.2), (1.38, 0.5), (1.3, 0.52)]),
        // Inlets on the shoulders behind the doors.
        plate(Part::Shell, View::Top, 0.012, Finish::Black, &[(0.6, 2.6), (0.76, 2.6), (0.76, 2.84), (0.68, 2.84)]),
        // The fan over the engine, and slots behind it.
        drum(Part::Shell, [0.0, 0.745, 3.42], [0.0, 0.79, 3.42], 0.19, Finish::Black),
        drum(Part::Shell, [0.0, 0.79, 3.42], [0.0, 0.8, 3.42], 0.06, ALLOY),
        row(5, [0.0, 0.1, 0.0], &plate(Part::Shell, View::Top, 0.01, Finish::Black, &[(0.26, 3.62), (0.56, 3.62), (0.56, 3.66), (0.26, 3.66)])),
        // Low fins along the edges of the tail, and the blade between them.
        slab(Part::Wing, (0.755, 0.785), Finish::Paint, &[(3.45, 0.7), (3.9, 0.81), (4.5, 0.87), (4.86, 0.87), (4.8, 0.45), (4.6, 0.55)]),
        slab(Part::Wing, (-0.77, 0.77), Finish::Accent, &[(4.5, 0.775), (4.53, 0.765), (4.84, 0.815), (4.84, 0.83), (4.62, 0.805)]),
        // The end of the tail: open, with two round lamps on each side.
        plate(Part::Shell, View::Rear, 0.01, Finish::Black, &[(-0.7, 0.32), (0.7, 0.32), (0.72, 0.56), (-0.72, 0.56)]),
        lamp(Part::Shell, View::Rear, (0.62, 0.45), 0.05, [0.025, 0.0], [Finish::TailLamp, ALLOY]),
        lamp(Part::Shell, View::Rear, (0.48, 0.45), 0.05, [0.025, 0.0], [Finish::TailLamp, ALLOY]),
        plate(Part::RearBumper, View::Rear, 0.02, LICENCE, &[(-0.25, 0.4), (0.25, 0.4), (0.25, 0.51), (-0.25, 0.51)]),
        drum(Part::Shell, [0.3, 0.27, 4.2], [0.3, 0.27, 4.74], 0.05, ALLOY),
        drum(Part::Shell, [0.43, 0.27, 4.2], [0.43, 0.27, 4.74], 0.05, ALLOY),
    ],
    decals: &[
        // Green nose and tail, with a stripe between them.
        decal(View::Top, [0.05, 0.36, 0.13], &[(-1.0, 0.0), (1.0, 0.0), (1.0, 0.35), (0.45, 1.13), (-0.45, 1.13), (-1.0, 0.35)]),
        decal(View::Side, [0.05, 0.36, 0.13], &[(0.0, 0.0), (0.2, 0.0), (0.4, 0.9), (0.0, 0.9)]),
        decal(View::Top, [0.05, 0.36, 0.13], &[(-0.45, 1.6), (0.45, 1.6), (0.4, 3.3), (1.0, 4.2), (1.0, 4.8), (-1.0, 4.8), (-1.0, 4.2), (-0.4, 3.3)]),
        decal(View::Side, [0.05, 0.36, 0.13], &[(4.15, 0.9), (4.5, 0.0), (4.78, 0.0), (4.78, 0.94)]),
    ],
    // Next to nothing: round dials on a thin tray, bare tubes, a light knob.
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.054, 0.15),
        helm: Helm { radius: 0.17, thick: 0.014, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 60.0, -60.0], spoke: 0.024, hub: 0.034, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.16, 0.16, 0.17],
        band: [0.5, 0.51, 0.53],
        lining: [0.55, 0.54, 0.48],
        seat: [0.38, 0.07, 0.05],
        bright: [0.6, 0.48, 0.3],
        thin: true,
        tunnel: 0.0,
        inlays: &[
            Inlay::Dial((-0.16, 0.125), 0.036),
            Inlay::Knobs((0.03, 0.125), 5, 0.045),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// After the Mazda 787B, which won at Le Mans in 1991: a round canopy between
/// high wings, sides as straight as a wall, and a blade across the tail.
#[rustfmt::skip]
const MONSOON: Blueprint = Blueprint {
    long: 4.78,
    wide: 1.99,
    high: 1.01,
    axles: [0.98, 3.64],
    wheel: [0.335, 0.32],
    tuck: 0.02,
    ride: 0.09,
    deck: &[(0.0, 0.3), (0.3, 0.42), (0.8, 0.52), (1.4, 0.615), (2.5, 0.68), (3.2, 0.71), (4.2, 0.7), (4.78, 0.66)],
    haunch: &[(0.0, 0.02), (0.3, 0.14), (0.8, 0.22), (1.4, 0.11), (1.75, 0.03), (2.5, 0.02), (3.2, 0.07), (4.2, 0.05), (4.78, 0.02)],
    crown: 0.015,
    plan: &[(0.0, 0.84), (0.3, 0.95), (0.8, 0.985), (1.4, 0.96), (2.5, 0.965), (3.2, 0.985), (4.78, 0.94)],
    section: &[(0.0, 0.02), (0.15, 0.005), (0.6, 0.0), (0.8, 0.015), (0.92, 0.06), (1.0, 0.12)],
    nose: &[(0.09, 0.03), (0.18, 0.0), (0.26, 0.03), (0.4, 0.2)],
    tail: &[(0.09, 0.3), (0.35, 0.05), (0.5, 0.0), (0.7, 0.0)],
    corners: [0.38, 0.05],
    arch: 0.365,
    flare: [0.006, 0.006],
    screens: [1.45, 3.15],
    roof: &[(2.0, 0.945), (2.15, 0.985), (2.35, 1.01), (2.6, 0.995), (2.8, 0.945)],
    roof_plan: &[(1.9, 0.4), (2.4, 0.42), (2.9, 0.36)],
    waist: &[(1.3, 0.52), (1.8, 0.64), (2.4, 0.64), (3.2, 0.46)],
    panes: &[
        [(1.76, 0.67), (2.44, 0.71), (2.4, 0.935), (2.06, 0.925)],
        [(2.5, 0.72), (2.78, 0.75), (2.66, 0.9), (2.46, 0.93)],
    ],
    frames: [0.025, 0.05],
    doors: &[1.66, 2.5],
    rims: Rims::Spokes(5),
    number: Some((33, 2.06, 0.33)),
    paint: [0.36, 0.02, 0.06],
    accent: CREAM,
    lamps: (0.72, 0.45),
    details: &[
        // Wide low mouth over a blade.
        plate(Part::FrontBumper, View::Front, 0.01, Finish::Black, &[(-0.5, 0.14), (0.5, 0.14), (0.46, 0.22), (-0.46, 0.22)]),
        bumper(Part::FrontBumper, View::Front, 0.4, Finish::Black, &[(0.09, 0.0), (0.092, 0.04), (0.108, 0.04), (0.112, 0.0)]),
        // Lamps under clear covers in the wings.
        plate(Part::FrontBumper, View::Front, 0.006, Finish::Black, &[(0.54, 0.33), (0.86, 0.31), (0.86, 0.5), (0.62, 0.52)]),
        lamp(Part::FrontBumper, View::Front, (0.78, 0.42), 0.066, [0.045, 0.35], [Finish::HeadLamp, ALLOY]),
        lamp(Part::FrontBumper, View::Front, (0.655, 0.41), 0.056, [0.045, 0.35], [Finish::HeadLamp, ALLOY]),
        plate(Part::FrontBumper, View::Front, 0.012, AMBER, &[(0.68, 0.235), (0.82, 0.235), (0.82, 0.265), (0.68, 0.265)]),
        // Outlet of the radiator in the bonnet, and slots over the wheels.
        plate(Part::Bonnet, View::Top, 0.008, Finish::Black, &[(-0.36, 0.72), (0.36, 0.72), (0.3, 0.94), (-0.3, 0.94)]),
        plate(Part::Bonnet, View::Top, 0.026, Finish::Paint, &[(-0.36, 0.64), (0.36, 0.64), (0.35, 0.76), (-0.35, 0.76)]),
        row(5, [0.0, 0.055, 0.0], &plate(Part::Shell, View::Top, 0.016, Finish::Black, &[(0.64, 0.86), (0.86, 0.86), (0.86, 0.885), (0.64, 0.885)])),
        tube(Part::Shell, 0.009, Finish::Black, &[[0.0, 0.65, 1.46], [0.0, 0.88, 1.86]]),
        // Outlets behind the front wheels, and the mouths ahead of the rear.
        plate(Part::Shell, View::Side, 0.02, Finish::Black, &[(1.38, 0.13), (1.62, 0.13), (1.58, 0.44), (1.4, 0.5)]),
        plate(Part::Shell, View::Side, 0.014, Finish::Black, &[(2.68, 0.28), (3.0, 0.28), (3.06, 0.6), (2.76, 0.6)]),
        plate(Part::Shell, View::Side, 0.03, Finish::Paint, &[(2.9, 0.28), (3.12, 0.28), (3.14, 0.6), (2.98, 0.6)]),
        slab(Part::Shell, (0.86, 0.97), Finish::Black, &[(1.4, 0.06), (3.2, 0.06), (3.2, 0.11), (1.4, 0.11)]),
        // Pipe of the engine's air intake behind the canopy.
        slab(Part::Shell, (-0.13, 0.13), Finish::Paint, &[(2.72, 0.94), (2.74, 1.04), (2.95, 1.03), (3.5, 0.76), (3.5, 0.7)]),
        block(Part::Shell, [0.0, 0.995, 2.728], [0.21, 0.065, 0.02], 0.2, Finish::Black),
        // Slots over the engine and the rear wheels.
        row(5, [0.0, 0.08, 0.0], &plate(Part::Shell, View::Top, 0.01, Finish::Black, &[(0.24, 3.4), (0.56, 3.4), (0.56, 3.43), (0.24, 3.43)])),
        row(4, [0.0, 0.055, 0.0], &plate(Part::Shell, View::Top, 0.014, Finish::Black, &[(0.66, 3.55), (0.84, 3.55), (0.84, 3.575), (0.66, 3.575)])),
        // The tail: open below, lamps at the edges.
        plate(Part::Shell, View::Rear, 0.01, Finish::Black, &[(-0.86, 0.3), (0.86, 0.3), (0.86, 0.6), (-0.86, 0.6)]),
        lamp(Part::Shell, View::Rear, (0.76, 0.5), 0.055, [0.025, 0.0], [Finish::TailLamp, ALLOY]),
        lamp(Part::Shell, View::Rear, (0.62, 0.5), 0.055, [0.025, 0.0], [Finish::TailLamp, ALLOY]),
        lamp(Part::Shell, View::Rear, (0.76, 0.375), 0.035, [0.025, 0.0], [AMBER, ALLOY]),
        plate(Part::RearBumper, View::Rear, 0.02, LICENCE, &[(-0.25, 0.45), (0.25, 0.45), (0.25, 0.56), (-0.25, 0.56)]),
        // Tunnels of the floor.
        slab(Part::RearBumper, (-0.8, 0.8), Finish::Black, &[(4.0, 0.08), (4.78, 0.28), (4.78, 0.3), (4.0, 0.1)]),
        row(4, [0.4, 0.0, 0.0], &slab(Part::RearBumper, (-0.608, -0.592), Finish::Black, &[(4.1, 0.08), (4.78, 0.1), (4.78, 0.3), (4.1, 0.12)])),
        // The wing between tall plates.
        slab(Part::Wing, (-0.93, 0.93), Finish::Accent, &[(4.36, 0.9), (4.39, 0.88), (4.7, 0.92), (4.7, 0.94), (4.48, 0.93)]),
        slab(Part::Wing, (-0.93, 0.93), Finish::Accent, &[(4.68, 0.95), (4.695, 0.94), (4.8, 1.0), (4.79, 1.01)]),
        slab(Part::Wing, (0.93, 0.95), Finish::Paint, &[(4.2, 0.6), (4.76, 0.45), (4.83, 0.6), (4.83, 1.02), (4.62, 1.02), (4.3, 0.95)]),
        slab(Part::Wing, (0.2, 0.22), Finish::Black, &[(4.4, 0.66), (4.62, 0.66), (4.62, 0.9), (4.46, 0.9)]),
    ],
    decals: &[
        // A pale wedge along the sides, and an arrow over the nose.
        decal(View::Side, CREAM, &[(0.0, 0.3), (4.78, 0.16), (4.78, 0.42), (3.2, 0.36)]),
        decal(View::Side, CREAM, &[(2.6, 0.5), (4.78, 0.52), (4.78, 0.58), (2.8, 0.55)]),
        decal(View::Top, CREAM, &[(-0.5, 0.0), (0.5, 0.0), (0.12, 1.45), (-0.12, 1.45)]),
        decal(View::Top, CREAM, &[(0.62, 0.3), (0.74, 0.3), (0.74, 4.78), (0.62, 4.78)]),
    ],
    // A display and switches in black weave, in a tub of yellow fibre.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.046, 0.11),
        helm: Helm { radius: 0.165, thick: 0.017, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 90.0, -90.0], spoke: 0.036, hub: 0.042, square: false },
        seats: Seats::Shell,
        lever: Lever::Short,
        dash: [0.1, 0.1, 0.11],
        band: [0.07, 0.07, 0.08],
        lining: [0.5, 0.4, 0.14],
        seat: [0.1, 0.12, 0.24],
        bright: [0.62, 0.62, 0.6],
        tunnel: 0.03,
        inlays: &[
            Inlay::Screen((-0.1, 0.12), (0.11, 0.045), [0.32, 0.12, 0.02]),
            Inlay::Knobs((0.1, 0.12), 5, 0.04),
            Inlay::Knobs((0.1, 0.17), 5, 0.04),
            Inlay::Plate((0.4, 0.16), (0.2, 0.09), [0.5, 0.4, 0.14]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};
