//! Sports cars: low and quick, and nervous when the road is wet.

use super::*;
use crate::blueprint::Line;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    // After the Mazda RX-7 of the 1990s, the FD.
    built("swallowtail", "Swallowtail", Class::Sports, &SWALLOWTAIL,
        Drive { mass: 1280.0, horsepower: 280.0, redline: 8000.0, drag: 0.5, top: 255.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    // After the Porsche 911 of the 1990s.
    built("lancet", "Lancet", Class::Sports, &LANCET,
        Drive { mass: 1370.0, horsepower: 285.0, redline: 6800.0, grip: 1.56, downforce: 0.4, brakes: 15.8, drag: 0.58, top: 270.0, ..SPORTS_DRIVE }),
    // After the first Mazda MX-5, the NA.
    built("cicada", "Cicada", Class::Sports, &CICADA,
        Drive { mass: 960.0, horsepower: 175.0, redline: 7200.0, grip: 1.47, downforce: 0.3, brakes: 14.8, stiff: 1.05, top: 215.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    // After the first Lotus Elise.
    built("damsel", "Damsel", Class::Sports, &DAMSEL,
        Drive { mass: 740.0, horsepower: 165.0, redline: 7000.0, grip: 1.54, downforce: 0.4, brakes: 15.4, stiff: 1.15, top: 220.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    // After the Lamborghini Countach LP500 S.
    built("needle", "Needle", Class::Sports, &NEEDLE,
        Drive { mass: 1480.0, horsepower: 375.0, redline: 7500.0, grip: 1.6, downforce: 1.1, brakes: 16.4, stiff: 1.4, top: 293.0, voice: EngineVoice::TWELVE, ..SPORTS_DRIVE }),
    // After the Toyota Sprinter Trueno of the 1980s, the AE86.
    built("quill", "Quill", Class::Sports, &QUILL,
        Drive { mass: 940.0, horsepower: 180.0, redline: 7800.0, grip: 1.47, downforce: 0.4, brakes: 14.9, slip: 1.6, top: 215.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    // After the Aston Martin DB9.
    built("vesper", "Vesper", Class::Sports, &VESPER,
        Drive { mass: 1710.0, horsepower: 450.0, redline: 6800.0, pull: Pull::Even, grip: 1.54, downforce: 0.7, brakes: 16.4, slip: 1.7, top: 300.0, voice: EngineVoice::TWELVE, ..SPORTS_DRIVE }),
    // After the Nissan Skyline GT-R of 1999, the R34.
    built("adderley", "Adderley", Class::Sports, &ADDERLEY,
        Drive { mass: 1560.0, horsepower: 330.0, redline: 8000.0, front: 0.4, grip: 1.57, downforce: 0.9, brakes: 16.6, slip: 1.0, top: 265.0, ..SPORTS_DRIVE }),
    // After the Ferrari F40.
    built("peregrine", "Peregrine", Class::Sports, &PEREGRINE,
        Drive { mass: 1250.0, horsepower: 478.0, redline: 7750.0, grip: 1.6, downforce: 1.2, brakes: 17.2, stiff: 1.4, top: 324.0, voice: EngineVoice::TWELVE, ..SPORTS_DRIVE }),
    // After the Toyota Supra of the 1990s, the A80.
    built("flint", "Flint", Class::Sports, &FLINT,
        Drive { mass: 1550.0, horsepower: 326.0, redline: 6800.0, pull: Pull::Even, grip: 1.55, downforce: 1.0, brakes: 16.2, slip: 1.6, top: 285.0, ..SPORTS_DRIVE }),
];

/// Round lamps on tall wings, and one curve from the roof to the tail.
const LANCET: Blueprint = Blueprint {
    long: 4.25,
    wide: 1.74,
    high: 1.3,
    axles: [0.93, 3.2],
    wheel: [0.32, 0.235],
    tuck: 0.02,
    ride: 0.2,
    deck: &[
        (0.0, 0.56),
        (0.2, 0.64),
        (0.6, 0.73),
        (1.2, 0.83),
        (1.5, 0.86),
        (3.3, 0.89),
        (3.8, 0.8),
        (4.1, 0.7),
        (4.25, 0.62),
    ],
    haunch: &[
        (0.0, 0.02),
        (0.3, 0.07),
        (0.8, 0.07),
        (1.4, 0.03),
        (2.4, 0.0),
        (3.0, 0.03),
        (3.6, 0.03),
        (4.25, 0.0),
    ],
    crown: 0.03,
    plan: &[
        (0.0, 0.68),
        (0.4, 0.78),
        (0.9, 0.82),
        (1.6, 0.81),
        (2.4, 0.81),
        (3.1, 0.865),
        (3.7, 0.85),
        (4.25, 0.72),
    ],
    section: &[
        (0.0, 0.06),
        (0.2, 0.02),
        (0.5, 0.0),
        (0.75, 0.015),
        (0.92, 0.06),
        (1.0, 0.11),
    ],
    nose: &[(0.2, 0.12), (0.32, 0.02), (0.42, 0.0), (0.6, 0.08)],
    tail: &[(0.2, 0.12), (0.4, 0.0), (0.6, 0.06)],
    corners: [0.3, 0.28],
    arch: 0.365,
    flare: [0.012, 0.012],
    screens: [1.4, 3.75],
    roof: &[
        (2.02, 1.255),
        (2.3, 1.295),
        (2.55, 1.3),
        (2.9, 1.255),
        (3.15, 1.18),
    ],
    roof_plan: &[(2.0, 0.55), (2.6, 0.54), (3.2, 0.48)],
    waist: &[(1.3, 0.72), (2.4, 0.72), (3.1, 0.66), (3.8, 0.52)],
    panes: &[
        [(1.7, 0.9), (2.62, 0.91), (2.56, 1.23), (2.1, 1.22)],
        [(2.68, 0.92), (3.2, 0.95), (3.0, 1.15), (2.62, 1.23)],
    ],
    frames: [0.04, 0.05],
    doors: &[1.5, 2.66],
    rims: Rims::Spokes(5),
    paint: SILVER,
    accent: BLACK,
    lamps: (0.62, 0.64),
    details: &[
        (
            Part::FrontBumper,
            Detail::Bumper {
                view: View::Front,
                profile: &[(0.21, 0.0), (0.26, 0.03), (0.46, 0.035), (0.5, 0.005)],
                wrap: 0.35,
                finish: Finish::Paint,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(-0.32, 0.25), (0.32, 0.25), (0.3, 0.32), (-0.3, 0.32)],
                raise: 0.04,
                finish: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(0.4, 0.27), (0.64, 0.29), (0.64, 0.36), (0.4, 0.33)],
                raise: 0.045,
                finish: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(0.4, 0.39), (0.66, 0.4), (0.64, 0.445), (0.4, 0.43)],
                raise: 0.04,
                finish: Finish::Plain([0.8, 0.35, 0.04]),
            },
        ),
        (
            Part::FrontBumper,
            Detail::Round {
                view: View::Front,
                at: (0.56, 0.615),
                radius: 0.095,
                raise: 0.02,
                turned: 0.6,
                finish: Finish::HeadLamp,
                rim: Finish::Paint,
            },
        ),
        // Wipers' cowl and the slats over the engine.
        (
            Part::Shell,
            Detail::Plate {
                view: View::Top,
                outline: &[(-0.6, 1.33), (0.6, 1.33), (0.62, 1.4), (-0.62, 1.4)],
                raise: 0.006,
                finish: Finish::Black,
            },
        ),
        (
            Part::Shell,
            Detail::Row {
                count: 4,
                step: [0.0, 0.06, 0.0],
                of: &Detail::Plate {
                    view: View::Top,
                    outline: &[(-0.36, 3.82), (0.36, 3.82), (0.36, 3.85), (-0.36, 3.85)],
                    raise: 0.008,
                    finish: Finish::Black,
                },
            },
        ),
        (
            Part::RearBumper,
            Detail::Bumper {
                view: View::Rear,
                profile: &[(0.21, 0.0), (0.26, 0.03), (0.46, 0.05), (0.5, 0.005)],
                wrap: 0.4,
                finish: Finish::Paint,
            },
        ),
        // One lamp from side to side.
        (
            Part::Shell,
            Detail::Plate {
                view: View::Rear,
                outline: &[(-0.66, 0.51), (0.66, 0.51), (0.66, 0.585), (-0.66, 0.585)],
                raise: 0.012,
                finish: Finish::TailLamp,
            },
        ),
        (
            Part::RearBumper,
            Detail::Plate {
                view: View::Rear,
                outline: &[(-0.26, 0.34), (0.26, 0.34), (0.26, 0.44), (-0.26, 0.44)],
                raise: 0.05,
                finish: Finish::Plain([0.8, 0.8, 0.76]),
            },
        ),
        (
            Part::Shell,
            Detail::Drum {
                from: [0.5, 0.23, 4.0],
                to: [0.5, 0.23, 4.27],
                radius: 0.05,
                finish: Finish::Chrome,
            },
        ),
    ],
    // Round dials side by side in an upright dashboard, and no tunnel to speak of.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.052, 0.115),
        helm: Helm {
            radius: 0.185,
            thick: 0.016,
            rim: [0.07, 0.07, 0.08],
            spokes: &[180.0, 100.0, -100.0],
            spoke: 0.05,
            hub: 0.062,
            square: true,
        },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.15, 0.155, 0.17],
        band: [0.12, 0.125, 0.14],
        lining: [0.5, 0.5, 0.5],
        seat: [0.23, 0.26, 0.32],
        leather: true,
        bright: [0.55, 0.55, 0.58],
        tunnel: 0.07,
        inlays: &[
            Inlay::Vent((0.03, 0.1), (0.16, 0.035)),
            Inlay::Vent((0.55, 0.1), (0.1, 0.035)),
            Inlay::Plate((0.03, 0.165), (0.17, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.03, 0.215), 3, 0.05),
            Inlay::Plate((0.38, 0.19), (0.36, 0.08), [0.19, 0.195, 0.21]),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

const AMBER: Finish = Finish::Plain([0.8, 0.35, 0.04]);
/// Number plates.
const PALE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const DARK: [f32; 3] = [0.02, 0.02, 0.022];
/// A thin lip under the nose.
const LIP: Line = &[(0.165, 0.0), (0.17, 0.035), (0.195, 0.035), (0.2, 0.0)];

/// All curves: a low nose with its lamps shut, two bumps in the roof, and a
/// glass hatch.
#[rustfmt::skip]
const SWALLOWTAIL: Blueprint = Blueprint {
    long: 4.29,
    wide: 1.76,
    high: 1.23,
    axles: [0.95, 3.375],
    wheel: [0.316, 0.225],
    tuck: 0.02,
    ride: 0.18,
    deck: &[(0.0, 0.5), (0.15, 0.565), (0.5, 0.645), (1.0, 0.725), (1.42, 0.79), (2.6, 0.83), (3.3, 0.88), (3.86, 0.88), (4.15, 0.85), (4.29, 0.79)],
    haunch: &[(0.0, 0.0), (0.4, 0.03), (0.9, 0.055), (1.4, 0.03), (2.2, 0.0), (2.9, 0.02), (3.4, 0.03), (4.0, 0.0)],
    crown: 0.035,
    plan: &[(0.0, 0.7), (0.4, 0.82), (0.9, 0.865), (1.5, 0.84), (2.2, 0.825), (2.8, 0.85), (3.3, 0.865), (3.8, 0.84), (4.29, 0.73)],
    section: &[(0.0, 0.07), (0.18, 0.02), (0.45, 0.0), (0.7, 0.015), (0.88, 0.05), (1.0, 0.11)],
    nose: &[(0.18, 0.12), (0.28, 0.03), (0.4, 0.0), (0.52, 0.06)],
    tail: &[(0.2, 0.14), (0.42, 0.01), (0.6, 0.0), (0.8, 0.05)],
    corners: [0.34, 0.26],
    arch: 0.355,
    screens: [1.42, 3.8],
    roof: &[(2.03, 1.165), (2.25, 1.22), (2.45, 1.23), (2.7, 1.21), (2.95, 1.15)],
    roof_plan: &[(2.0, 0.53), (2.5, 0.53), (2.95, 0.47)],
    waist: &[(1.4, 0.71), (2.4, 0.71), (3.0, 0.68), (3.8, 0.58)],
    panes: &[
        [(1.63, 0.85), (2.62, 0.87), (2.56, 1.15), (2.07, 1.105)],
        [(2.68, 0.875), (3.15, 0.92), (2.9, 1.06), (2.63, 1.14)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.5, 2.62],
    rims: Rims::Spokes(5),
    paint: [0.5, 0.02, 0.03],
    lamps: (0.58, 0.42),
    details: &[
        // Seals where the arched bonnet and tail meet the flat glass.
        slab(Part::Shell, &[(1.415, 0.76), (1.44, 0.76), (1.44, 0.821), (1.415, 0.821)], (-0.47, 0.47), Finish::Black),
        slab(Part::Shell, &[(1.415, 0.76), (1.44, 0.76), (1.44, 0.806), (1.415, 0.806)], (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, &[(3.775, 0.85), (3.8, 0.85), (3.8, 0.91), (3.775, 0.91)], (-0.32, 0.32), Finish::Paint),
        slab(Part::Shell, &[(3.775, 0.85), (3.8, 0.85), (3.8, 0.894), (3.775, 0.894)], (-0.48, 0.48), Finish::Paint),
        // A wide mouth, with a duct and a lamp on each side of it.
        plate(Part::FrontBumper, View::Front, &[(-0.4, 0.25), (0.4, 0.25), (0.47, 0.31), (0.4, 0.375), (-0.4, 0.375), (-0.47, 0.31)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.53, 0.25), (0.7, 0.26), (0.7, 0.33), (0.55, 0.32)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.385), (0.62, 0.39), (0.62, 0.455), (0.5, 0.44)], 0.014, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.63, 0.39), (0.77, 0.4), (0.77, 0.465), (0.63, 0.455)], 0.014, AMBER),
        bumper(Part::FrontBumper, View::Front, LIP, 0.3, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.6, 1.35), (0.6, 1.35), (0.62, 1.42), (-0.62, 1.42)], 0.006, Finish::Black),
        plate(Part::Shell, View::Top, &[(0.08, 2.2), (0.42, 2.2), (0.4, 2.8), (0.08, 2.8)], 0.01, Finish::Paint),
        plate(Part::Shell, View::Side, &[(2.625, 0.875), (2.675, 0.875), (2.625, 1.14), (2.575, 1.14)], 0.008, Finish::Black),
        // One dark band across the tail, with round-ended lamps in it.
        plate(Part::Shell, View::Rear, &[(-0.74, 0.6), (-0.66, 0.565), (0.66, 0.565), (0.74, 0.6), (0.74, 0.69), (0.64, 0.735), (-0.64, 0.735), (-0.74, 0.69)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.4, 0.6), (0.44, 0.585), (0.65, 0.585), (0.71, 0.61), (0.71, 0.685), (0.63, 0.715), (0.44, 0.715), (0.4, 0.7)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.3, 0.6), (0.38, 0.6), (0.38, 0.7), (0.3, 0.7)], 0.02, AMBER),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.4), (0.26, 0.4), (0.26, 0.5), (-0.26, 0.5)], 0.012, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.5, 0.2), (0.5, 0.2), (0.46, 0.3), (-0.46, 0.3)], 0.012, Finish::Black),
        drum(Part::Shell, [0.52, 0.22, 4.0], [0.52, 0.22, 4.3], 0.05, Finish::Chrome),
        // A low wing.
        slab(Part::Wing, &[(4.0, 0.925), (4.2, 0.945), (4.22, 0.965), (4.02, 0.955)], (-0.62, 0.62), Finish::Paint),
        slab(Part::Wing, &[(3.9, 0.85), (4.2, 0.8), (4.22, 0.965), (4.02, 0.955)], (0.56, 0.63), Finish::Paint),
    ],
    decals: &[
        top([0.015, 0.0, 0.0], &[(0.3, 0.38), (0.62, 0.44), (0.6, 0.68), (0.3, 0.62)]),
        top([0.5, 0.02, 0.03], &[(0.315, 0.4), (0.605, 0.455), (0.585, 0.662), (0.315, 0.603)]),
        side(DARK, &[(1.34, 0.42), (1.43, 0.42), (1.43, 0.58), (1.37, 0.58)]),
    ],
    // A dark dashboard full of round things, and light brown leather.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.054, 0.118),
        helm: Helm { radius: 0.183, thick: 0.017, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 82.0, -82.0], spoke: 0.044, hub: 0.06, square: false },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.13, 0.13, 0.14],
        band: [0.1, 0.1, 0.11],
        lining: [0.42, 0.4, 0.37],
        seat: [0.46, 0.29, 0.15],
        leather: true,
        bright: [0.55, 0.55, 0.57],
        thin: false,
        tunnel: 0.24,
        inlays: &[
            Inlay::RoundVent((-0.045, 0.11), 0.036),
            Inlay::RoundVent((0.045, 0.11), 0.036),
            Inlay::RoundVent((0.6, 0.115), 0.036),
            Inlay::Plate((0.0, 0.18), (0.18, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.0, 0.225), 3, 0.055),
            Inlay::Plate((0.35, 0.19), (0.32, 0.08), [0.15, 0.15, 0.16]),
        ],
    },
    ..Blueprint::PLAIN
};

/// A small open car with a smile, its lamps up.
#[rustfmt::skip]
const CICADA: Blueprint = Blueprint {
    long: 3.96,
    wide: 1.675,
    high: 1.21,
    axles: [0.79, 3.055],
    wheel: [0.29, 0.19],
    tuck: 0.03,
    ride: 0.19,
    deck: &[(0.0, 0.55), (0.12, 0.615), (0.4, 0.67), (0.9, 0.745), (1.28, 0.8), (2.4, 0.8), (3.2, 0.82), (3.7, 0.8), (3.88, 0.77), (3.96, 0.7)],
    haunch: &[(0.0, 0.0), (0.4, 0.015), (0.8, 0.03), (1.25, 0.0), (2.2, 0.0), (3.0, 0.01), (3.6, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.66), (0.35, 0.78), (0.8, 0.82), (1.5, 0.8), (2.2, 0.8), (3.0, 0.825), (3.5, 0.8), (3.96, 0.66)],
    section: &[(0.0, 0.05), (0.2, 0.015), (0.5, 0.0), (0.75, 0.012), (0.9, 0.045), (1.0, 0.1)],
    nose: &[(0.19, 0.12), (0.3, 0.02), (0.42, 0.0), (0.56, 0.06)],
    tail: &[(0.2, 0.12), (0.4, 0.01), (0.55, 0.0), (0.74, 0.05)],
    corners: [0.3, 0.3],
    arch: 0.33,
    screens: [1.28, 2.7],
    roof: &[(1.82, 1.21)],
    roof_plan: &[(0.0, 0.57)],
    doors: &[1.42, 2.3],
    cabin: Cabin::Open,
    rims: Rims::Spokes(7),
    paint: [0.02, 0.17, 0.5],
    lamps: (0.52, 0.76),
    details: &[
        slab(Part::Shell, &[(1.27, 0.77), (1.295, 0.77), (1.295, 0.826), (1.27, 0.826)], (-0.48, 0.48), Finish::Black),
        // The mouth, an oval that turns up at its ends.
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.27), (0.3, 0.27), (0.43, 0.3), (0.48, 0.35), (0.42, 0.395), (0.3, 0.41), (-0.3, 0.41), (-0.42, 0.395), (-0.48, 0.35), (-0.43, 0.3)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.26, 0.31), (0.26, 0.31), (0.26, 0.325), (-0.26, 0.325)], 0.02, Finish::Plain([0.2, 0.2, 0.21])),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.425), (0.58, 0.41), (0.72, 0.43), (0.72, 0.48), (0.58, 0.49), (0.5, 0.475)], 0.012, AMBER),
        // Lamps in their lifted lids.
        slab(Part::FrontBumper, &[(0.33, 0.62), (0.35, 0.815), (0.42, 0.825), (0.62, 0.68)], (0.4, 0.64), Finish::Paint),
        slab(Part::FrontBumper, &[(0.325, 0.66), (0.34, 0.8), (0.35, 0.8), (0.35, 0.66)], (0.415, 0.625), Finish::Black),
        drum(Part::FrontBumper, [0.52, 0.735, 0.3], [0.52, 0.735, 0.35], 0.075, Finish::HeadLamp),
        plate(Part::Shell, View::Top, &[(-0.58, 1.2), (0.58, 1.2), (0.6, 1.28), (-0.6, 1.28)], 0.006, Finish::Black),
        // The frame of the windscreen.
        tube(Part::Shell, &[[0.65, 0.8, 1.285], [0.57, 1.2, 1.82]], 0.024, Finish::Paint),
        tube(Part::Shell, &[[-0.57, 1.2, 1.82], [0.57, 1.2, 1.82]], 0.02, Finish::Black),
        // The folded roof.
        slab(Part::Shell, &[(2.56, 0.8), (2.6, 0.89), (2.7, 0.92), (2.88, 0.89), (2.94, 0.83)], (-0.58, 0.58), Finish::Black),
        // The tail: oval lamps, and the plate in its hollow.
        plate(Part::Shell, View::Rear, &[(0.38, 0.54), (0.43, 0.5), (0.62, 0.5), (0.7, 0.535), (0.71, 0.6), (0.66, 0.645), (0.45, 0.65), (0.38, 0.62)], 0.008, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.5, 0.515), (0.62, 0.515), (0.69, 0.545), (0.7, 0.6), (0.65, 0.632), (0.5, 0.635)], 0.045, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.4, 0.545), (0.43, 0.515), (0.49, 0.515), (0.49, 0.575), (0.4, 0.575)], 0.04, Finish::Plain([0.75, 0.75, 0.72])),
        plate(Part::Shell, View::Rear, &[(0.4, 0.585), (0.49, 0.585), (0.49, 0.635), (0.45, 0.635), (0.4, 0.615)], 0.04, AMBER),
        plate(Part::RearBumper, View::Rear, &[(-0.27, 0.4), (0.27, 0.4), (0.27, 0.51), (-0.27, 0.51)], 0.01, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.5, 0.2), (0.5, 0.2), (0.46, 0.25), (-0.46, 0.25)], 0.01, Finish::Black),
        drum(Part::Shell, [0.48, 0.22, 3.7], [0.48, 0.22, 3.98], 0.035, Finish::Chrome),
    ],
    // Black and simple: four round vents with bright rims, a small lever, black seats.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.05, 0.112),
        helm: Helm { radius: 0.18, thick: 0.016, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 90.0, -90.0], spoke: 0.042, hub: 0.06, square: false },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.12, 0.12, 0.125],
        band: [0.1, 0.1, 0.105],
        lining: [0.2, 0.2, 0.2],
        seat: [0.13, 0.13, 0.14],
        leather: false,
        bright: [0.66, 0.66, 0.68],
        thin: false,
        tunnel: 0.22,
        inlays: &[
            Inlay::RoundVent((0.0, 0.11), 0.036),
            Inlay::RoundVent((0.09, 0.11), 0.036),
            Inlay::RoundVent((0.58, 0.115), 0.036),
            Inlay::RoundVent((-0.6, 0.115), 0.034),
            Inlay::Plate((0.045, 0.175), (0.18, 0.045), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.045, 0.22), 3, 0.055),
            Inlay::Plate((0.36, 0.19), (0.32, 0.07), [0.15, 0.15, 0.155]),
        ],
    },
    ..Blueprint::PLAIN
};

/// Small and wide, with the engine behind the seats and scoops beside it.
#[rustfmt::skip]
const DAMSEL: Blueprint = Blueprint {
    long: 3.73,
    wide: 1.72,
    high: 1.15,
    axles: [0.76, 3.06],
    wheel: [0.3, 0.205],
    tuck: 0.02,
    ride: 0.17,
    deck: &[(0.0, 0.46), (0.15, 0.545), (0.45, 0.62), (0.8, 0.685), (1.12, 0.74), (2.2, 0.77), (2.8, 0.85), (3.3, 0.85), (3.6, 0.85), (3.73, 0.87)],
    haunch: &[(0.0, 0.0), (0.3, 0.035), (0.75, 0.065), (1.2, 0.02), (2.0, 0.0), (2.6, 0.015), (3.1, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.66), (0.35, 0.8), (0.75, 0.845), (1.3, 0.8), (1.9, 0.79), (2.5, 0.835), (3.0, 0.845), (3.4, 0.82), (3.73, 0.74)],
    section: &[(0.0, 0.03), (0.2, 0.05), (0.45, 0.01), (0.65, 0.0), (0.85, 0.035), (1.0, 0.1)],
    nose: &[(0.17, 0.12), (0.26, 0.03), (0.36, 0.0), (0.5, 0.08)],
    tail: &[(0.2, 0.16), (0.4, 0.04), (0.6, 0.03), (0.86, 0.0)],
    corners: [0.32, 0.2],
    arch: 0.34,
    screens: [1.12, 2.5],
    roof: &[(1.72, 1.13)],
    roof_plan: &[(0.0, 0.52)],
    doors: &[1.25, 2.02],
    cabin: Cabin::Open,
    rims: Rims::Spokes(6),
    paint: [0.02, 0.16, 0.06],
    lamps: (0.56, 0.58),
    details: &[
        // A small mouth, wider ducts below it, and two lamps in each hollow.
        plate(Part::FrontBumper, View::Front, &[(-0.2, 0.385), (0.2, 0.385), (0.26, 0.415), (0.2, 0.45), (-0.2, 0.45), (-0.26, 0.415)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.42, 0.21), (0.42, 0.21), (0.36, 0.3), (-0.36, 0.3)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.24), (0.68, 0.26), (0.66, 0.31), (0.5, 0.31)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Top, &[(0.4, 0.22), (0.55, 0.22), (0.7, 0.36), (0.72, 0.56), (0.6, 0.6), (0.44, 0.46)], 0.006, Finish::Black),
        round(Part::FrontBumper, View::Front, (0.6, 0.625), 0.075, 0.015, 0.45, Finish::HeadLamp, Finish::Chrome),
        round(Part::FrontBumper, View::Front, (0.46, 0.575), 0.052, 0.015, 0.45, Finish::HeadLamp, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(0.6, 0.38), (0.72, 0.39), (0.72, 0.42), (0.6, 0.41)], 0.012, AMBER),
        // Air from the radiator leaves through the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.05, 0.5), (0.3, 0.56), (0.27, 0.72), (0.05, 0.7)], 0.008, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.56, 1.05), (0.56, 1.05), (0.58, 1.12), (-0.58, 1.12)], 0.006, Finish::Black),
        // The frame of the windscreen.
        tube(Part::Shell, &[[0.65, 0.76, 1.13], [0.52, 1.12, 1.73]], 0.024, Finish::Black),
        tube(Part::Shell, &[[-0.52, 1.12, 1.73], [0.52, 1.12, 1.73]], 0.02, Finish::Black),
        // The hoop, and its buttresses down to the tail.
        slab(Part::Shell, &[(2.36, 0.78), (2.4, 1.08), (2.46, 1.12), (2.62, 1.11), (3.36, 0.87), (3.36, 0.8)], (0.42, 0.6), Finish::Paint),
        slab(Part::Shell, &[(2.4, 1.05), (2.46, 1.125), (2.62, 1.115), (2.62, 1.05)], (-0.5, 0.5), Finish::Paint),
        slab(Part::Shell, &[(2.5, 0.8), (2.5, 1.06), (2.52, 1.06), (2.52, 0.8)], (-0.44, 0.44), Finish::Glass),
        row(Part::Shell, 5, [0.0, 0.08, 0.0], &Detail::Plate { view: View::Top, outline: &[(-0.34, 2.76), (0.34, 2.76), (0.34, 2.81), (-0.34, 2.81)], raise: 0.01, finish: Finish::Black }),
        // The tail: four round lamps and a dark lower half.
        round(Part::Shell, View::Rear, (0.6, 0.665), 0.062, 0.014, 0.0, Finish::TailLamp, Finish::Black),
        round(Part::Shell, View::Rear, (0.44, 0.665), 0.062, 0.014, 0.0, Finish::TailLamp, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(-0.6, 0.22), (0.6, 0.22), (0.62, 0.36), (-0.62, 0.36)], 0.025, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.45), (0.26, 0.45), (0.26, 0.55), (-0.26, 0.55)], 0.01, PALE),
        drum(Part::Shell, [0.06, 0.27, 3.5], [0.06, 0.27, 3.73], 0.04, Finish::Chrome),
    ],
    // Scoops ahead of the rear wheels, and vents behind the front ones.
    decals: &[
        side(DARK, &[(2.1, 0.5), (2.62, 0.4), (2.66, 0.64), (2.52, 0.7)]),
        side(DARK, &[(1.16, 0.36), (1.27, 0.36), (1.22, 0.56), (1.14, 0.56)]),
    ],
    // Bare aluminium: a thin shelf with a small box of dials, and thin shells.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.046, 0.1),
        helm: Helm { radius: 0.162, thick: 0.015, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 90.0, -90.0], spoke: 0.026, hub: 0.042, square: false },
        seats: Seats::Shell,
        lever: Lever::Short,
        dash: [0.13, 0.13, 0.135],
        band: [0.5, 0.51, 0.53],
        lining: [0.3, 0.3, 0.3],
        seat: [0.2, 0.05, 0.05],
        leather: true,
        bright: [0.7, 0.7, 0.72],
        thin: true,
        tunnel: 0.07,
        inlays: &[
            Inlay::RoundVent((0.02, 0.11), 0.032),
            Inlay::RoundVent((0.6, 0.11), 0.032),
            Inlay::Plate((0.16, 0.115), (0.15, 0.045), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.17), 3, 0.045),
        ],
    },
    ..Blueprint::PLAIN
};

/// A wedge: one line from the nose over the windscreen to the roof.
#[rustfmt::skip]
const NEEDLE: Blueprint = Blueprint {
    long: 4.14,
    wide: 2.0,
    high: 1.09,
    axles: [0.92, 3.37],
    wheel: [0.31, 0.29],
    tuck: 0.035,
    ride: 0.17,
    deck: &[(0.0, 0.42), (0.1, 0.46), (0.6, 0.57), (1.12, 0.675), (2.3, 0.78), (2.9, 0.86), (3.5, 0.88), (4.14, 0.87)],
    haunch: &[(0.0, 0.0), (0.6, 0.02), (0.92, 0.04), (1.2, 0.02), (1.7, 0.0), (3.0, 0.0)],
    crown: 0.012,
    plan: &[(0.0, 0.8), (0.3, 0.85), (0.9, 0.9), (1.6, 0.9), (2.3, 0.92), (3.0, 0.94), (3.4, 0.94), (4.14, 0.86)],
    section: &[(0.0, 0.1), (0.35, 0.02), (0.42, 0.0), (0.5, 0.0), (0.8, 0.07), (1.0, 0.12)],
    nose: &[(0.17, 0.14), (0.3, 0.03), (0.38, 0.0), (0.42, 0.01)],
    tail: &[(0.18, 0.24), (0.45, 0.08), (0.62, 0.0), (0.84, 0.05)],
    corners: [0.12, 0.05],
    arch: 0.34,
    flare: [0.075, 0.05],
    boxy: true,
    screens: [1.12, 3.0],
    roof: &[(2.0, 1.055), (2.2, 1.085), (2.55, 1.09)],
    roof_plan: &[(2.0, 0.53), (2.55, 0.52)],
    waist: &[(1.1, 0.72), (2.0, 0.76), (3.0, 0.7)],
    panes: &[
        [(1.42, 0.735), (1.86, 0.785), (1.86, 0.965), (1.8, 0.945)],
        [(1.9, 0.79), (2.42, 0.85), (2.3, 1.02), (1.9, 0.98)],
        [(2.5, 0.87), (2.66, 0.89), (2.5, 1.02), (2.4, 1.02)],
    ],
    frames: [0.03, 0.06],
    doors: &[1.38, 2.42],
    rims: Rims::Spokes(5),
    paint: [0.86, 0.6, 0.02],
    lamps: (0.6, 0.4),
    details: &[
        // The lip, and the lamps in one line above it.
        bumper(Part::FrontBumper, View::Front, LIP, 0.3, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.38, 0.23), (0.38, 0.23), (0.38, 0.29), (-0.38, 0.29)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.46, 0.23), (0.74, 0.23), (0.74, 0.29), (0.46, 0.29)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.335), (0.79, 0.335), (0.79, 0.4), (0.42, 0.4)], 0.008, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.44, 0.345), (0.63, 0.345), (0.63, 0.39), (0.44, 0.39)], 0.016, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.65, 0.345), (0.78, 0.345), (0.78, 0.39), (0.65, 0.39)], 0.016, AMBER),
        // Slats in the bonnet, and one wiper.
        plate(Part::Bonnet, View::Top, &[(0.5, 0.86), (0.66, 0.86), (0.66, 1.0), (0.5, 1.0)], 0.008, Finish::Black),
        // Boxes that take in air behind the windows.
        slab(Part::Shell, &[(2.58, 0.8), (2.7, 1.0), (2.98, 1.0), (3.24, 0.85), (3.24, 0.8)], (0.55, 0.8), Finish::Paint),
        slab(Part::Shell, &[(2.575, 0.86), (2.68, 1.0), (2.7, 1.0), (2.6, 0.86)], (0.575, 0.775), Finish::Black),
        row(Part::Shell, 3, [0.0, 0.0, 0.09], &Detail::Slab { outline: &[(2.86, 0.99), (2.92, 0.99), (2.92, 1.005), (2.86, 1.005)], across: (0.58, 0.77), finish: Finish::Black }),
        row(Part::Shell, 5, [0.0, 0.1, 0.0], &Detail::Plate { view: View::Top, outline: &[(-0.36, 3.15), (0.36, 3.15), (0.36, 3.2), (-0.36, 3.2)], raise: 0.01, finish: Finish::Black }),
        // The tail leans back under its edge, with slanted lamps.
        plate(Part::Shell, View::Rear, &[(-0.76, 0.5), (0.76, 0.5), (0.8, 0.72), (-0.8, 0.72)], 0.008, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.4, 0.54), (0.7, 0.54), (0.77, 0.61), (0.77, 0.69), (0.46, 0.69)], 0.03, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.6, 0.54), (0.7, 0.54), (0.77, 0.61), (0.77, 0.625), (0.6, 0.6)], 0.038, AMBER),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.55), (0.26, 0.55), (0.26, 0.66), (-0.26, 0.66)], 0.018, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.7, 0.2), (0.7, 0.2), (0.74, 0.36), (-0.74, 0.36)], 0.012, Finish::Black),
        drum(Part::Shell, [0.18, 0.27, 3.8], [0.18, 0.27, 4.12], 0.04, Finish::Chrome),
        drum(Part::Shell, [0.3, 0.27, 3.8], [0.3, 0.27, 4.12], 0.04, Finish::Chrome),
        // The wing, bent like an arrow.
        row(Part::Wing, 6, [0.143, 0.0, 0.045], &Detail::Slab { outline: &[(3.66, 1.08), (3.92, 1.11), (3.92, 1.135), (3.66, 1.11)], across: (0.0, 0.143), finish: Finish::Paint }),
        slab(Part::Wing, &[(3.86, 1.0), (4.2, 1.04), (4.2, 1.17), (3.86, 1.13)], (0.85, 0.875), Finish::Paint),
        slab(Part::Wing, &[(3.88, 0.82), (4.04, 0.82), (4.06, 1.115), (3.9, 1.1)], (0.56, 0.6), Finish::Black),
    ],
    // A duct cut into each door and the wing behind it.
    decals: &[
        side(DARK, &[(1.7, 0.56), (2.46, 0.44), (2.74, 0.46), (2.74, 0.68), (2.5, 0.68)]),
    ],
    // Brown leather all over, one square box of dials, and a wide tunnel with a long lever.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.056, 0.15),
        helm: Helm { radius: 0.18, thick: 0.0165, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 100.0, -100.0], spoke: 0.04, hub: 0.05, square: true },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.36, 0.21, 0.1],
        band: [0.4, 0.24, 0.12],
        lining: [0.55, 0.44, 0.31],
        seat: [0.5, 0.31, 0.16],
        leather: true,
        bright: [0.7, 0.7, 0.72],
        thin: false,
        tunnel: 0.26,
        inlays: &[
            Inlay::Vent((0.0, 0.11), (0.18, 0.035)),
            Inlay::Plate((0.0, 0.175), (0.2, 0.06), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.0, 0.175), 4, 0.045),
            Inlay::Vent((0.58, 0.11), (0.1, 0.035)),
            Inlay::Grip((0.36, 0.17), 0.24),
        ],
    },
    ..Blueprint::PLAIN
};

/// A light, square coupe in white and black, its lamps up.
#[rustfmt::skip]
const QUILL: Blueprint = Blueprint {
    long: 4.2,
    wide: 1.63,
    high: 1.335,
    axles: [0.8, 3.2],
    wheel: [0.295, 0.19],
    tuck: 0.02,
    ride: 0.2,
    deck: &[(0.0, 0.67), (0.1, 0.7), (0.7, 0.79), (1.4, 0.88), (2.8, 0.91), (3.9, 0.94), (4.2, 0.92)],
    crown: 0.015,
    plan: &[(0.0, 0.75), (0.35, 0.79), (0.9, 0.8), (3.3, 0.8), (4.2, 0.75)],
    section: &[(0.0, 0.03), (0.2, 0.005), (0.6, 0.0), (0.66, 0.012), (0.9, 0.025), (1.0, 0.05)],
    nose: &[(0.2, 0.12), (0.34, 0.03), (0.5, 0.0), (0.7, 0.06)],
    tail: &[(0.2, 0.12), (0.42, 0.0), (0.6, 0.0), (0.92, 0.05)],
    corners: [0.12, 0.1],
    arch: 0.335,
    flare: [0.012, 0.012],
    screens: [1.42, 3.92],
    roof: &[(2.0, 1.29), (2.3, 1.33), (2.6, 1.335), (3.0, 1.3)],
    roof_plan: &[(2.0, 0.56), (3.0, 0.54)],
    panes: &[
        [(1.68, 0.93), (2.56, 0.945), (2.56, 1.255), (2.04, 1.225)],
        [(2.64, 0.95), (3.36, 0.965), (3.02, 1.225), (2.64, 1.25)],
    ],
    frames: [0.04, 0.06],
    doors: &[1.46, 2.62],
    rims: Rims::Spokes(8),
    paint: [0.86, 0.86, 0.84],
    lamps: (0.55, 0.79),
    details: &[
        // Black bumper, the slim grille above it, and the lifted lamps.
        bumper(Part::FrontBumper, View::Front, &[(0.21, 0.0), (0.26, 0.03), (0.47, 0.04), (0.51, 0.005)], 0.36, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.215), (0.77, 0.215), (0.785, 0.5), (0.5, 0.5)], 0.03, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.44, 0.27), (0.44, 0.27), (0.44, 0.35), (-0.44, 0.35)], 0.05, Finish::Plain([0.1, 0.1, 0.105])),
        plate(Part::FrontBumper, View::Front, &[(0.5, 0.4), (0.71, 0.4), (0.71, 0.455), (0.5, 0.455)], 0.05, AMBER),
        plate(Part::FrontBumper, View::Front, &[(-0.72, 0.535), (0.72, 0.535), (0.71, 0.61), (-0.71, 0.61)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.55), (0.7, 0.55), (0.7, 0.595), (0.42, 0.595)], 0.018, Finish::Plain([0.62, 0.62, 0.6])),
        slab(Part::FrontBumper, &[(0.14, 0.68), (0.15, 0.87), (0.2, 0.88), (0.46, 0.74)], (0.4, 0.69), Finish::Paint),
        slab(Part::FrontBumper, &[(0.132, 0.7), (0.142, 0.86), (0.15, 0.86), (0.15, 0.7)], (0.415, 0.675), Finish::Black),
        slab(Part::FrontBumper, &[(0.122, 0.72), (0.13, 0.845), (0.14, 0.845), (0.14, 0.72)], (0.435, 0.655), Finish::HeadLamp),
        plate(Part::Shell, View::Top, &[(-0.6, 1.33), (0.6, 1.33), (0.62, 1.41), (-0.62, 1.41)], 0.006, Finish::Black),
        // Rubber along the sides, and the dark post behind the door.
        slab(Part::Shell, &[(1.2, 0.505), (2.8, 0.505), (2.8, 0.545), (1.2, 0.545)], (0.76, 0.812), Finish::Black),
        plate(Part::Shell, View::Side, &[(2.565, 0.945), (2.635, 0.95), (2.635, 1.25), (2.565, 1.255)], 0.006, Finish::Black),
        slab(Part::Shell, &[(1.2, 0.17), (2.8, 0.17), (2.8, 0.25), (1.2, 0.25)], (0.72, 0.805), Finish::Black),
        // The tail: one band of lamps, with the plate between them.
        bumper(Part::RearBumper, View::Rear, &[(0.21, 0.0), (0.26, 0.03), (0.48, 0.04), (0.52, 0.005)], 0.4, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(0.5, 0.215), (0.75, 0.215), (0.77, 0.51), (0.5, 0.51)], 0.03, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.72, 0.6), (0.72, 0.6), (0.71, 0.78), (-0.71, 0.78)], 0.008, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.32, 0.67), (0.7, 0.67), (0.695, 0.765), (0.32, 0.765)], 0.018, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.44, 0.615), (0.7, 0.615), (0.7, 0.66), (0.44, 0.66)], 0.018, AMBER),
        plate(Part::Shell, View::Rear, &[(0.32, 0.615), (0.43, 0.615), (0.43, 0.66), (0.32, 0.66)], 0.018, Finish::Plain([0.75, 0.75, 0.72])),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.63), (0.26, 0.63), (0.26, 0.74), (-0.26, 0.74)], 0.02, PALE),
        slab(Part::Wing, &[(4.0, 0.92), (4.18, 0.92), (4.19, 0.99), (4.0, 0.965)], (-0.62, 0.62), Finish::Black),
        drum(Part::Shell, [0.45, 0.22, 3.9], [0.45, 0.22, 4.24], 0.035, Finish::Chrome),
    ],
    decals: &[
        side(DARK, &[(0.0, 0.0), (4.2, 0.0), (4.2, 0.51), (0.0, 0.51)]),
    ],
    // Square and plain, black over dark red cloth.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.054, 0.13),
        helm: Helm { radius: 0.182, thick: 0.015, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 75.0, -75.0], spoke: 0.044, hub: 0.048, square: true },
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.14, 0.135, 0.14],
        band: [0.1, 0.1, 0.105],
        lining: [0.45, 0.43, 0.41],
        seat: [0.3, 0.07, 0.07],
        leather: false,
        bright: [0.5, 0.5, 0.52],
        thin: false,
        tunnel: 0.12,
        inlays: &[
            Inlay::Vent((0.0, 0.105), (0.2, 0.04)),
            Inlay::Vent((0.6, 0.105), (0.1, 0.04)),
            Inlay::Vent((-0.62, 0.105), (0.08, 0.04)),
            Inlay::Plate((0.0, 0.165), (0.19, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Screen((0.0, 0.165), (0.09, 0.014), [0.1, 0.35, 0.2]),
            Inlay::Knobs((0.0, 0.215), 4, 0.045),
            Inlay::Plate((0.36, 0.19), (0.34, 0.07), [0.17, 0.165, 0.17]),
        ],
    },
    ..Blueprint::PLAIN
};

/// A long bonnet, a wide grille with a stepped top, and one line to the tail.
#[rustfmt::skip]
const VESPER: Blueprint = Blueprint {
    long: 4.7,
    wide: 1.88,
    high: 1.28,
    axles: [0.86, 3.6],
    wheel: [0.345, 0.25],
    tuck: 0.02,
    ride: 0.18,
    deck: &[(0.0, 0.62), (0.12, 0.69), (0.5, 0.77), (1.1, 0.85), (1.7, 0.9), (2.8, 0.92), (3.5, 0.97), (4.2, 0.95), (4.58, 0.96), (4.7, 0.95)],
    haunch: &[(0.0, 0.0), (0.4, 0.01), (0.9, 0.02), (1.5, 0.0), (2.8, 0.0), (3.4, 0.01), (4.0, 0.0)],
    crown: 0.045,
    plan: &[(0.0, 0.76), (0.4, 0.87), (0.9, 0.915), (1.6, 0.88), (2.4, 0.87), (3.1, 0.91), (3.6, 0.925), (4.2, 0.88), (4.7, 0.76)],
    section: &[(0.0, 0.06), (0.15, 0.02), (0.35, 0.02), (0.6, 0.0), (0.8, 0.02), (0.92, 0.055), (1.0, 0.1)],
    nose: &[(0.18, 0.1), (0.3, 0.02), (0.45, 0.0), (0.64, 0.07)],
    tail: &[(0.2, 0.14), (0.42, 0.02), (0.65, 0.0), (0.9, 0.07)],
    corners: [0.3, 0.26],
    arch: 0.385,
    flare: [0.012, 0.012],
    screens: [1.66, 4.0],
    roof: &[(2.32, 1.215), (2.6, 1.27), (2.8, 1.28), (3.05, 1.26), (3.3, 1.2)],
    roof_plan: &[(2.3, 0.57), (2.8, 0.56), (3.3, 0.5)],
    waist: &[(1.6, 0.75), (2.6, 0.75), (3.3, 0.71), (4.0, 0.6)],
    panes: &[
        [(1.94, 0.955), (2.84, 0.975), (2.84, 1.205), (2.38, 1.165)],
        [(2.89, 0.98), (3.42, 1.02), (3.22, 1.13), (2.89, 1.2)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.72, 2.92],
    rims: Rims::Spokes(10),
    paint: [0.1, 0.13, 0.17],
    lamps: (0.66, 0.66),
    details: &[
        // Seals where the arched bonnet and tail meet the flat glass.
        slab(Part::Shell, &[(1.655, 0.867), (1.68, 0.867), (1.68, 0.937), (1.655, 0.937)], (-0.47, 0.47), Finish::Black),
        slab(Part::Shell, &[(1.655, 0.867), (1.68, 0.867), (1.68, 0.917), (1.655, 0.917)], (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, &[(3.975, 0.926), (4.0, 0.926), (4.0, 0.994), (3.975, 0.994)], (-0.32, 0.32), Finish::Paint),
        slab(Part::Shell, &[(3.975, 0.926), (4.0, 0.926), (4.0, 0.974), (3.975, 0.974)], (-0.48, 0.48), Finish::Paint),
        // The grille: wide below, with shoulders, and bright bars across.
        plate(Part::FrontBumper, View::Front, &[(-0.42, 0.4), (0.42, 0.4), (0.46, 0.5), (0.34, 0.545), (0.24, 0.6), (-0.24, 0.6), (-0.34, 0.545), (-0.46, 0.5)], 0.012, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.4, 0.415), (0.4, 0.415), (0.435, 0.495), (0.325, 0.535), (0.23, 0.585), (-0.23, 0.585), (-0.325, 0.535), (-0.435, 0.495)], 0.018, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.028, 0.0], &Detail::Plate { view: View::Front, outline: &[(-0.4, 0.434), (0.4, 0.434), (0.4, 0.442), (-0.4, 0.442)], raise: 0.026, finish: Finish::Chrome }),
        row(Part::FrontBumper, 2, [0.0, 0.028, 0.0], &Detail::Plate { view: View::Front, outline: &[(-0.26, 0.518), (0.26, 0.518), (0.26, 0.526), (-0.26, 0.526)], raise: 0.026, finish: Finish::Chrome }),
        plate(Part::FrontBumper, View::Front, &[(-0.38, 0.23), (0.38, 0.23), (0.44, 0.34), (-0.44, 0.34)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.54, 0.25), (0.76, 0.27), (0.74, 0.35), (0.56, 0.34)], 0.012, Finish::Black),
        // Lamps swept back into the wings.
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.58), (0.6, 0.555), (0.76, 0.59), (0.8, 0.68), (0.74, 0.73), (0.6, 0.67)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.545, 0.585), (0.605, 0.57), (0.74, 0.605), (0.78, 0.68), (0.735, 0.71), (0.61, 0.655)], 0.035, Finish::HeadLamp),
        plate(Part::Bonnet, View::Top, &[(0.34, 1.0), (0.44, 1.0), (0.42, 1.24), (0.34, 1.24)], 0.008, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.66, 1.58), (0.66, 1.58), (0.68, 1.65), (-0.68, 1.65)], 0.006, Finish::Black),
        // The bright strake in the vent.
        plate(Part::Shell, View::Side, &[(1.38, 0.64), (2.02, 0.655), (2.02, 0.665), (1.38, 0.665)], 0.014, Finish::Chrome),
        plate(Part::Shell, View::Side, &[(2.84, 0.98), (2.89, 0.98), (2.89, 1.2), (2.84, 1.2)], 0.008, Finish::Black),
        // The tail: lamps like brackets on its corners.
        plate(Part::Shell, View::Rear, &[(0.5, 0.66), (0.78, 0.64), (0.8, 0.78), (0.74, 0.82), (0.5, 0.8)], 0.008, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.52, 0.675), (0.77, 0.655), (0.785, 0.775), (0.735, 0.805), (0.52, 0.785), (0.52, 0.755), (0.68, 0.755), (0.68, 0.705), (0.52, 0.705)], 0.035, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.53, 0.715), (0.67, 0.715), (0.67, 0.745), (0.53, 0.745)], 0.03, Finish::Plain([0.7, 0.7, 0.68])),
        plate(Part::Shell, View::Rear, &[(-0.3, 0.56), (0.3, 0.56), (0.34, 0.7), (-0.34, 0.7)], 0.006, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.575), (0.26, 0.575), (0.26, 0.68), (-0.26, 0.68)], 0.016, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.56, 0.21), (0.56, 0.21), (0.52, 0.32), (-0.52, 0.32)], 0.012, Finish::Black),
        drum(Part::Shell, [0.6, 0.27, 4.4], [0.6, 0.27, 4.68], 0.055, Finish::Chrome),
    ],
    // The vent behind the front wheel.
    decals: &[
        side(DARK, &[(1.34, 0.58), (1.62, 0.6), (1.66, 0.71), (1.38, 0.73)]),
    ],
    // Cream leather under a dark top, a walnut band, and a silver panel in the middle.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.056, 0.135),
        helm: Helm { radius: 0.185, thick: 0.018, rim: [0.1, 0.08, 0.07], spokes: &[180.0, 80.0, -80.0], spoke: 0.045, hub: 0.06, square: false },
        seats: Seats::High,
        lever: Lever::None,
        dash: [0.14, 0.12, 0.115],
        band: [0.26, 0.11, 0.045],
        lining: [0.66, 0.6, 0.5],
        seat: [0.64, 0.54, 0.4],
        leather: true,
        bright: [0.66, 0.66, 0.68],
        thin: false,
        tunnel: 0.26,
        inlays: &[
            Inlay::Plate((0.0, 0.165), (0.24, 0.15), [0.42, 0.42, 0.44]),
            Inlay::Vent((-0.055, 0.112), (0.085, 0.03)),
            Inlay::Vent((0.055, 0.112), (0.085, 0.03)),
            Inlay::Screen((0.0, 0.158), (0.15, 0.022), [0.5, 0.2, 0.04]),
            Inlay::Knobs((0.0, 0.205), 4, 0.05),
            Inlay::Vent((0.61, 0.11), (0.09, 0.035)),
        ],
    },
    ..Blueprint::PLAIN
};

/// Square and wide-hipped, with four round lamps under a tall wing.
#[rustfmt::skip]
const ADDERLEY: Blueprint = Blueprint {
    long: 4.6,
    wide: 1.8,
    high: 1.36,
    axles: [0.9, 3.565],
    wheel: [0.33, 0.245],
    tuck: 0.0,
    ride: 0.18,
    deck: &[(0.0, 0.67), (0.1, 0.72), (0.6, 0.8), (1.5, 0.92), (2.8, 0.95), (3.7, 0.98), (4.45, 0.98), (4.6, 0.95)],
    haunch: &[(0.0, 0.0), (0.5, 0.015), (1.5, 0.0), (3.2, 0.015), (3.8, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.76), (0.35, 0.83), (0.9, 0.85), (1.5, 0.84), (2.9, 0.84), (3.5, 0.85), (4.2, 0.84), (4.6, 0.79)],
    section: &[(0.0, 0.03), (0.2, 0.005), (0.6, 0.0), (0.68, 0.01), (0.9, 0.03), (1.0, 0.06)],
    nose: &[(0.18, 0.04), (0.3, 0.0), (0.5, 0.0), (0.7, 0.08)],
    tail: &[(0.2, 0.1), (0.42, 0.0), (0.65, 0.01), (0.95, 0.05)],
    corners: [0.16, 0.08],
    arch: 0.37,
    flare: [0.045, 0.045],
    screens: [1.5, 3.72],
    roof: &[(2.12, 1.31), (2.4, 1.35), (2.7, 1.36), (3.12, 1.315)],
    roof_plan: &[(2.1, 0.58), (3.1, 0.56)],
    waist: &[(1.5, 0.76), (2.8, 0.75), (3.7, 0.69)],
    panes: &[
        [(1.78, 0.97), (2.7, 0.985), (2.7, 1.275), (2.17, 1.245)],
        [(2.76, 0.99), (3.26, 1.0), (3.1, 1.24), (2.76, 1.275)],
    ],
    frames: [0.04, 0.05],
    doors: &[1.56, 2.76],
    rims: Rims::Spokes(6),
    paint: [0.012, 0.09, 0.42],
    lamps: (0.62, 0.62),
    details: &[
        // Seals where the arched bonnet and tail meet the flat glass.
        slab(Part::Shell, &[(1.495, 0.89), (1.52, 0.89), (1.52, 0.946), (1.495, 0.946)], (-0.47, 0.47), Finish::Black),
        slab(Part::Shell, &[(1.495, 0.89), (1.52, 0.89), (1.52, 0.933), (1.495, 0.933)], (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, &[(3.695, 0.95), (3.72, 0.95), (3.72, 1.006), (3.695, 1.006)], (-0.32, 0.32), Finish::Paint),
        slab(Part::Shell, &[(3.695, 0.95), (3.72, 0.95), (3.72, 0.992), (3.695, 0.992)], (-0.48, 0.48), Finish::Paint),
        // The big mouth, with ducts beside it, and a lip.
        bumper(Part::FrontBumper, View::Front, &[(0.19, 0.0), (0.24, 0.05), (0.48, 0.05), (0.53, 0.005)], 0.3, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.46, 0.235), (0.46, 0.235), (0.42, 0.43), (-0.42, 0.43)], 0.06, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.25), (0.74, 0.27), (0.74, 0.38), (0.5, 0.36)], 0.06, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.42), (0.74, 0.42), (0.74, 0.46), (0.52, 0.46)], 0.06, AMBER),
        bumper(Part::FrontBumper, View::Front, &[(0.155, 0.0), (0.16, 0.08), (0.185, 0.08), (0.19, 0.0)], 0.3, Finish::Black),
        // A slim grille between slanted lamps.
        plate(Part::FrontBumper, View::Front, &[(-0.36, 0.565), (0.36, 0.565), (0.38, 0.635), (-0.38, 0.635)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.35, 0.595), (0.35, 0.595), (0.35, 0.607), (-0.35, 0.607)], 0.02, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(0.41, 0.555), (0.77, 0.555), (0.785, 0.7), (0.7, 0.7), (0.41, 0.645)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.43, 0.57), (0.75, 0.57), (0.765, 0.685), (0.7, 0.685), (0.43, 0.632)], 0.022, Finish::HeadLamp),
        plate(Part::Bonnet, View::Top, &[(-0.42, 0.2), (0.42, 0.2), (0.52, 1.3), (-0.52, 1.3)], 0.014, Finish::Paint),
        plate(Part::Bonnet, View::Top, &[(0.3, 0.28), (0.36, 0.28), (0.4, 0.42), (0.28, 0.42)], 0.02, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.66, 1.42), (0.66, 1.42), (0.68, 1.49), (-0.68, 1.49)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.7, 0.99), (2.76, 0.99), (2.76, 1.275), (2.7, 1.275)], 0.008, Finish::Black),
        // Sills, and a vent behind the front wheel.
        slab(Part::Shell, &[(1.32, 0.15), (3.15, 0.15), (3.15, 0.27), (1.32, 0.27)], (0.76, 0.87), Finish::Paint),
        plate(Part::Shell, View::Side, &[(1.34, 0.4), (1.42, 0.4), (1.42, 0.62), (1.36, 0.62)], 0.006, Finish::Black),
        // The tail: two round lamps on each side.
        round(Part::Shell, View::Rear, (0.62, 0.755), 0.095, 0.012, 0.0, Finish::TailLamp, Finish::Black),
        round(Part::Shell, View::Rear, (0.4, 0.755), 0.075, 0.012, 0.0, Finish::TailLamp, Finish::Black),
        bumper(Part::RearBumper, View::Rear, &[(0.21, 0.0), (0.26, 0.03), (0.55, 0.045), (0.6, 0.005)], 0.36, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.27, 0.42), (0.27, 0.42), (0.27, 0.53), (-0.27, 0.53)], 0.056, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.6, 0.2), (0.6, 0.2), (0.56, 0.32), (-0.56, 0.32)], 0.05, Finish::Black),
        drum(Part::Shell, [0.5, 0.25, 4.3], [0.5, 0.25, 4.68], 0.06, Finish::Chrome),
        // Two blades on posts.
        slab(Part::Wing, &[(4.2, 1.2), (4.46, 1.235), (4.5, 1.265), (4.44, 1.265), (4.2, 1.225)], (-0.76, 0.76), Finish::Paint),
        slab(Part::Wing, &[(4.16, 1.09), (4.44, 1.2), (4.52, 1.29), (4.44, 1.29), (4.16, 1.21)], (0.75, 0.78), Finish::Paint),
        slab(Part::Wing, &[(4.12, 0.96), (4.36, 0.96), (4.44, 1.23), (4.24, 1.21)], (0.56, 0.61), Finish::Paint),
    ],
    // Dark grey, with a screen of its own for the engine on top in the middle.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.058, 0.14),
        helm: Helm { radius: 0.183, thick: 0.018, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 85.0, -85.0], spoke: 0.045, hub: 0.055, square: false },
        seats: Seats::Shell,
        lever: Lever::Short,
        dash: [0.16, 0.165, 0.18],
        band: [0.12, 0.12, 0.13],
        lining: [0.47, 0.48, 0.5],
        seat: [0.17, 0.2, 0.28],
        leather: false,
        bright: [0.55, 0.56, 0.6],
        thin: false,
        tunnel: 0.22,
        inlays: &[
            Inlay::Screen((0.02, 0.105), (0.15, 0.055), [0.06, 0.22, 0.5]),
            Inlay::Plate((0.02, 0.185), (0.18, 0.045), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.225), 3, 0.055),
            Inlay::Vent((0.17, 0.11), (0.09, 0.045)),
            Inlay::Vent((0.6, 0.11), (0.1, 0.04)),
            Inlay::Vent((-0.62, 0.11), (0.08, 0.04)),
            Inlay::Plate((0.4, 0.195), (0.28, 0.065), [0.2, 0.205, 0.22]),
        ],
    },
    ..Blueprint::PLAIN
};

/// Low and wide, a dark line all round, and a wing that grows out of the tail.
#[rustfmt::skip]
const PEREGRINE: Blueprint = Blueprint {
    long: 4.38,
    wide: 1.97,
    high: 1.13,
    axles: [0.99, 3.44],
    wheel: [0.325, 0.29],
    tuck: 0.02,
    ride: 0.17,
    deck: &[(0.0, 0.44), (0.12, 0.5), (0.5, 0.585), (0.95, 0.655), (1.36, 0.72), (2.4, 0.79), (2.9, 0.86), (3.5, 0.89), (4.38, 0.88)],
    haunch: &[(0.0, 0.0), (0.4, 0.04), (0.95, 0.09), (1.34, 0.01), (2.2, 0.0)],
    crown: 0.02,
    plan: &[(0.0, 0.74), (0.35, 0.86), (0.9, 0.945), (1.5, 0.92), (2.3, 0.92), (3.0, 0.96), (3.6, 0.965), (4.38, 0.92)],
    section: &[(0.0, 0.05), (0.2, 0.02), (0.45, 0.0), (0.55, 0.0), (0.85, 0.045), (1.0, 0.1)],
    nose: &[(0.17, 0.06), (0.26, 0.0), (0.36, 0.0), (0.46, 0.06)],
    tail: &[(0.2, 0.14), (0.4, 0.02), (0.6, 0.0), (0.88, 0.02)],
    corners: [0.26, 0.08],
    arch: 0.355,
    flare: [0.012, 0.012],
    screens: [1.36, 3.7],
    roof: &[(2.04, 1.08), (2.28, 1.125), (2.5, 1.13), (2.76, 1.1)],
    roof_plan: &[(2.0, 0.54), (2.76, 0.52)],
    waist: &[(1.3, 0.74), (2.3, 0.76), (3.0, 0.72), (3.7, 0.62)],
    panes: &[
        [(1.66, 0.8), (2.4, 0.84), (2.4, 1.055), (2.1, 1.015)],
        [(2.47, 0.85), (2.78, 0.88), (2.7, 1.03), (2.47, 1.05)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.52, 2.46],
    rims: Rims::Spokes(5),
    paint: [0.62, 0.015, 0.012],
    lamps: (0.62, 0.48),
    details: &[
        // Seals where the arched bonnet and tail meet the flat glass.
        slab(Part::Shell, &[(1.355, 0.69), (1.38, 0.69), (1.38, 0.738), (1.355, 0.738)], (-0.47, 0.47), Finish::Black),
        slab(Part::Shell, &[(1.355, 0.69), (1.38, 0.69), (1.38, 0.729), (1.355, 0.729)], (-0.62, 0.62), Finish::Black),
        // Three intakes over a dark lip, and lamps behind clear covers.
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.225), (0.3, 0.225), (0.3, 0.32), (-0.3, 0.32)], 0.02, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.38, 0.225), (0.68, 0.225), (0.7, 0.32), (0.38, 0.32)], 0.025, Finish::Black),
        bumper(Part::FrontBumper, View::Front, LIP, 0.3, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.4, 0.405), (0.72, 0.41), (0.73, 0.52), (0.42, 0.5)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.42), (0.59, 0.42), (0.6, 0.5), (0.435, 0.488)], 0.03, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.61, 0.42), (0.7, 0.425), (0.71, 0.508), (0.62, 0.503)], 0.03, AMBER),
        // Ducts in the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.2, 0.5), (0.25, 0.5), (0.32, 0.8), (0.14, 0.8)], 0.008, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.64, 1.28), (0.64, 1.28), (0.66, 1.35), (-0.66, 1.35)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.4, 0.85), (2.47, 0.85), (2.47, 1.05), (2.4, 1.05)], 0.008, Finish::Black),
        // Slats over the engine, in the clear cover and behind it.
        row(Part::Shell, 5, [0.0, -0.034, 0.13], &Detail::Block { at: [0.0, 1.075, 2.98], size: [0.84, 0.012, 0.05], tip: -0.28, finish: Finish::Black }),
        row(Part::Shell, 3, [0.0, 0.09, 0.0], &Detail::Plate { view: View::Top, outline: &[(-0.5, 3.78), (0.5, 3.78), (0.5, 3.82), (-0.5, 3.82)], raise: 0.01, finish: Finish::Black }),
        // The tail: dark mesh, round lamps, and three pipes in the middle.
        plate(Part::Shell, View::Rear, &[(-0.82, 0.5), (0.82, 0.5), (0.82, 0.78), (-0.82, 0.78)], 0.008, Finish::Black),
        round(Part::Shell, View::Rear, (0.69, 0.65), 0.082, 0.02, 0.0, Finish::TailLamp, Finish::Paint),
        round(Part::Shell, View::Rear, (0.49, 0.65), 0.082, 0.02, 0.0, Finish::TailLamp, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.58), (0.26, 0.58), (0.26, 0.69), (-0.26, 0.69)], 0.018, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.8, 0.2), (0.8, 0.2), (0.8, 0.38), (-0.8, 0.38)], 0.012, Finish::Black),
        row(Part::Shell, 3, [0.13, 0.0, 0.0], &Detail::Drum { from: [-0.13, 0.29, 4.0], to: [-0.13, 0.29, 4.44], radius: 0.052, finish: Finish::Chrome }),
        // The wing and the fins that carry it.
        slab(Part::Wing, &[(3.98, 1.1), (4.3, 1.12), (4.4, 1.15), (4.38, 1.165), (3.98, 1.13)], (-0.86, 0.86), Finish::Paint),
        slab(Part::Wing, &[(3.5, 0.86), (3.94, 1.13), (4.4, 1.165), (4.36, 0.86)], (0.8, 0.86), Finish::Paint),
    ],
    decals: &[
        side(DARK, &[(0.0, 0.485), (4.38, 0.485), (4.38, 0.51), (0.0, 0.51)]),
        // Ducts ahead of the rear wheels, one above the line and one below.
        side(DARK, &[(2.4, 0.64), (2.76, 0.58), (2.84, 0.6), (2.84, 0.76), (2.76, 0.77)]),
        side(DARK, &[(2.5, 0.38), (2.86, 0.28), (2.95, 0.29), (2.95, 0.44), (2.86, 0.45)]),
        side(DARK, &[(1.42, 0.28), (1.56, 0.28), (1.56, 0.42), (1.46, 0.42)]),
    ],
    // Grey felt and nothing to spare, red cloth shells, and a long lever in its gate.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.054, 0.13),
        helm: Helm { radius: 0.176, thick: 0.0165, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 90.0, -90.0], spoke: 0.028, hub: 0.045, square: false },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.26, 0.26, 0.27],
        band: [0.22, 0.22, 0.23],
        lining: [0.3, 0.3, 0.31],
        seat: [0.5, 0.03, 0.025],
        leather: false,
        bright: [0.68, 0.68, 0.7],
        thin: false,
        tunnel: 0.08,
        inlays: &[
            Inlay::Dial((-0.08, 0.115), 0.033),
            Inlay::Dial((0.0, 0.115), 0.033),
            Inlay::Dial((0.08, 0.115), 0.033),
            Inlay::Knobs((0.0, 0.18), 3, 0.05),
            Inlay::RoundVent((0.24, 0.115), 0.034),
            Inlay::RoundVent((0.59, 0.115), 0.034),
        ],
    },
    ..Blueprint::PLAIN
};

/// Round and muscular, a wide mouth, and a hoop of a wing on its tail.
#[rustfmt::skip]
const FLINT: Blueprint = Blueprint {
    long: 4.52,
    wide: 1.81,
    high: 1.27,
    axles: [0.93, 3.48],
    wheel: [0.325, 0.245],
    tuck: 0.02,
    ride: 0.18,
    deck: &[(0.0, 0.56), (0.15, 0.63), (0.5, 0.71), (1.0, 0.785), (1.6, 0.86), (2.7, 0.89), (3.4, 0.95), (4.1, 0.95), (4.4, 0.92), (4.52, 0.86)],
    haunch: &[(0.0, 0.0), (0.4, 0.02), (0.9, 0.04), (1.5, 0.01), (2.6, 0.0), (3.4, 0.02), (4.0, 0.0)],
    crown: 0.05,
    plan: &[(0.0, 0.72), (0.35, 0.84), (0.9, 0.885), (1.5, 0.86), (2.3, 0.845), (2.9, 0.875), (3.4, 0.89), (4.0, 0.86), (4.52, 0.74)],
    section: &[(0.0, 0.06), (0.16, 0.015), (0.4, 0.0), (0.65, 0.01), (0.86, 0.045), (1.0, 0.11)],
    nose: &[(0.18, 0.1), (0.28, 0.02), (0.42, 0.0), (0.58, 0.07)],
    tail: &[(0.2, 0.14), (0.42, 0.01), (0.65, 0.0), (0.88, 0.07)],
    corners: [0.32, 0.28],
    arch: 0.365,
    screens: [1.58, 4.0],
    roof: &[(2.22, 1.205), (2.45, 1.26), (2.7, 1.27), (2.95, 1.245), (3.2, 1.18)],
    roof_plan: &[(2.2, 0.55), (2.7, 0.55), (3.2, 0.49)],
    waist: &[(1.5, 0.73), (2.6, 0.73), (3.2, 0.69), (4.0, 0.58)],
    panes: &[
        [(1.82, 0.915), (2.76, 0.935), (2.76, 1.195), (2.28, 1.15)],
        [(2.82, 0.94), (3.34, 0.99), (3.12, 1.11), (2.82, 1.185)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.64, 2.8],
    rims: Rims::Spokes(5),
    paint: [0.78, 0.22, 0.015],
    lamps: (0.62, 0.6),
    details: &[
        // Seals where the arched bonnet and tail meet the flat glass.
        slab(Part::Shell, &[(1.575, 0.828), (1.6, 0.828), (1.6, 0.902), (1.575, 0.902)], (-0.47, 0.47), Finish::Black),
        slab(Part::Shell, &[(1.575, 0.828), (1.6, 0.828), (1.6, 0.88), (1.575, 0.88)], (-0.62, 0.62), Finish::Black),
        slab(Part::Shell, &[(3.975, 0.92), (4.0, 0.92), (4.0, 0.992), (3.975, 0.992)], (-0.32, 0.32), Finish::Paint),
        slab(Part::Shell, &[(3.975, 0.92), (4.0, 0.92), (4.0, 0.97), (3.975, 0.97)], (-0.48, 0.48), Finish::Paint),
        // The mouth, with a duct and an indicator on each side.
        plate(Part::FrontBumper, View::Front, &[(-0.42, 0.23), (0.42, 0.23), (0.46, 0.3), (0.42, 0.4), (-0.42, 0.4), (-0.46, 0.3)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.23), (0.72, 0.25), (0.72, 0.35), (0.54, 0.35)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.38), (0.72, 0.385), (0.72, 0.425), (0.52, 0.42)], 0.02, Finish::Plain([0.75, 0.75, 0.72])),
        bumper(Part::FrontBumper, View::Front, LIP, 0.3, Finish::Black),
        // Large clear lamps with round ones inside.
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.53), (0.52, 0.505), (0.74, 0.53), (0.78, 0.61), (0.74, 0.67), (0.6, 0.645), (0.45, 0.59)], 0.008, Finish::Black),
        round(Part::FrontBumper, View::Front, (0.67, 0.595), 0.06, 0.02, 0.3, Finish::HeadLamp, Finish::Chrome),
        round(Part::FrontBumper, View::Front, (0.535, 0.56), 0.05, 0.02, 0.3, Finish::HeadLamp, Finish::Chrome),
        plate(Part::Shell, View::Top, &[(-0.64, 1.5), (0.64, 1.5), (0.66, 1.57), (-0.66, 1.57)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.76, 0.94), (2.82, 0.94), (2.82, 1.195), (2.76, 1.195)], 0.008, Finish::Black),
        // The tail: round lamps under one cover on each side.
        plate(Part::Shell, View::Rear, &[(0.3, 0.68), (0.4, 0.635), (0.66, 0.635), (0.76, 0.68), (0.76, 0.76), (0.68, 0.8), (0.38, 0.8), (0.3, 0.76)], 0.008, Finish::Black),
        round(Part::Shell, View::Rear, (0.64, 0.717), 0.066, 0.012, 0.35, Finish::TailLamp, Finish::Black),
        round(Part::Shell, View::Rear, (0.48, 0.717), 0.066, 0.012, 0.35, Finish::TailLamp, Finish::Black),
        round(Part::Shell, View::Rear, (0.36, 0.717), 0.04, 0.012, 0.35, AMBER, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(-0.27, 0.44), (0.27, 0.44), (0.27, 0.55), (-0.27, 0.55)], 0.012, PALE),
        plate(Part::RearBumper, View::Rear, &[(-0.5, 0.2), (0.5, 0.2), (0.46, 0.3), (-0.46, 0.3)], 0.012, Finish::Black),
        drum(Part::Shell, [0.55, 0.25, 4.2], [0.55, 0.25, 4.54], 0.06, Finish::Chrome),
        // The tall hoop of a wing.
        slab(Part::Wing, &[(4.14, 1.2), (4.4, 1.215), (4.5, 1.24), (4.46, 1.265), (4.16, 1.24)], (-0.66, 0.66), Finish::Paint),
        slab(Part::Wing, &[(3.98, 0.93), (4.3, 0.92), (4.36, 1.1), (4.5, 1.24), (4.46, 1.265), (4.18, 1.24)], (0.62, 0.68), Finish::Paint),
    ],
    // Vents behind the front wheels.
    decals: &[
        side(DARK, &[(1.37, 0.36), (1.5, 0.36), (1.5, 0.62), (1.42, 0.62)]),
    ],
    // Black, wrapped round the driver, with much of it in one large panel.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.057, 0.12),
        helm: Helm { radius: 0.185, thick: 0.0175, rim: [0.07, 0.07, 0.08], spokes: &[180.0, 88.0, -88.0], spoke: 0.05, hub: 0.065, square: true },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.115, 0.115, 0.125],
        band: [0.15, 0.15, 0.16],
        lining: [0.4, 0.4, 0.41],
        seat: [0.12, 0.12, 0.13],
        leather: true,
        bright: [0.6, 0.6, 0.62],
        thin: false,
        tunnel: 0.26,
        inlays: &[
            Inlay::Plate((0.02, 0.165), (0.25, 0.16), [0.05, 0.05, 0.055]),
            Inlay::Vent((-0.04, 0.108), (0.1, 0.035)),
            Inlay::Vent((0.08, 0.108), (0.1, 0.035)),
            Inlay::Screen((0.02, 0.158), (0.17, 0.02), [0.1, 0.4, 0.22]),
            Inlay::Knobs((0.02, 0.21), 3, 0.06),
            Inlay::Vent((0.6, 0.11), (0.1, 0.035)),
            Inlay::Plate((0.38, 0.19), (0.3, 0.075), [0.14, 0.14, 0.15]),
        ],
    },
    ..Blueprint::PLAIN
};

// Short ways to write the details above.

const fn plate(
    part: Part,
    view: View,
    outline: Line,
    raise: f32,
    finish: Finish,
) -> (Part, Detail) {
    let plate = Detail::Plate {
        view,
        outline,
        raise,
        finish,
    };
    (part, plate)
}

#[allow(clippy::too_many_arguments)]
const fn round(
    part: Part,
    view: View,
    at: (f32, f32),
    radius: f32,
    raise: f32,
    turned: f32,
    finish: Finish,
    rim: Finish,
) -> (Part, Detail) {
    let round = Detail::Round {
        view,
        at,
        radius,
        raise,
        turned,
        finish,
        rim,
    };
    (part, round)
}

const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> (Part, Detail) {
    let slab = Detail::Slab {
        outline,
        across,
        finish,
    };
    (part, slab)
}

const fn bumper(
    part: Part,
    view: View,
    profile: Line,
    wrap: f32,
    finish: Finish,
) -> (Part, Detail) {
    let bumper = Detail::Bumper {
        view,
        profile,
        wrap,
        finish,
    };
    (part, bumper)
}

const fn drum(
    part: Part,
    from: [f32; 3],
    to: [f32; 3],
    radius: f32,
    finish: Finish,
) -> (Part, Detail) {
    let drum = Detail::Drum {
        from,
        to,
        radius,
        finish,
    };
    (part, drum)
}

const fn tube(
    part: Part,
    path: &'static [[f32; 3]],
    radius: f32,
    finish: Finish,
) -> (Part, Detail) {
    let tube = Detail::Tube {
        path,
        radius,
        finish,
    };
    (part, tube)
}

const fn row(part: Part, count: u8, step: [f32; 3], of: &'static Detail) -> (Part, Detail) {
    (part, Detail::Row { count, step, of })
}

const fn top(colour: [f32; 3], outline: Line) -> Decal {
    Decal {
        view: View::Top,
        outline,
        colour,
    }
}

const fn side(colour: [f32; 3], outline: Line) -> Decal {
    Decal {
        view: View::Side,
        outline,
        colour,
    }
}
