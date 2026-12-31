//! Hatchbacks: light, and pulled along by their front wheels.

use super::*;
use crate::blueprint::Line;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    // After the Lancia Delta HF Integrale.
    Car {
        id: "hatch", name: "Rally hatch", class: Class::Hatchback,
        make: Make::Tuned(&RALLY_HATCH, CarSpec::rally_hatch, EngineVoice::FOUR),
    },
    built("pip", "Pip", Class::Hatchback, &PIP,
        Drive { mass: 650.0, horsepower: 105.0, redline: 7000.0, pull: Pull::High, grip: 1.38, brakes: 13.6, drag: 0.56, top: 180.0, ..HATCH_DRIVE }),
    built("bramble", "Bramble", Class::Hatchback, &BRAMBLE,
        Drive { mass: 800.0, horsepower: 120.0, redline: 6200.0, pull: Pull::Even, top: 185.0, ..HATCH_DRIVE }),
    built("wicket", "Wicket GTi", Class::Hatchback, &WICKET,
        Drive { mass: 840.0, horsepower: 160.0, redline: 7000.0, pull: Pull::High, grip: 1.43, top: 205.0, ..HATCH_DRIVE }),
    built("tansy", "Tansy", Class::Hatchback, &TANSY,
        Drive { mass: 540.0, horsepower: 90.0, redline: 6000.0, pull: Pull::Even, front: 0.0, grip: 1.38, slip: 1.3, drag: 0.56, top: 165.0, ..HATCH_DRIVE }),
    built("jolt", "Jolt", Class::Hatchback, &JOLT,
        Drive { mass: 1520.0, horsepower: 205.0, redline: 6400.0, pull: Pull::Low, front: 0.0, grip: 1.42, slip: 1.6, top: 205.0, voice: EngineVoice::ELECTRIC, ..HATCH_DRIVE }),
    built("thimble", "Thimble Turbo", Class::Hatchback, &THIMBLE,
        Drive { mass: 970.0, horsepower: 200.0, redline: 6600.0, front: 0.0, grip: 1.46, slip: 1.4, top: 220.0, ..HATCH_DRIVE }),
    built("marten", "Marten S", Class::Hatchback, &MARTEN,
        Drive { mass: 900.0, horsepower: 185.0, redline: 6800.0, grip: 1.47, downforce: 0.4, brakes: 14.6, stiff: 1.1, top: 220.0, ..HATCH_DRIVE }),
    built("zinnia", "Zinnia Quattuor", Class::Hatchback, &ZINNIA,
        Drive { mass: 1280.0, horsepower: 280.0, redline: 7200.0, front: 0.45, grip: 1.5, downforce: 0.6, brakes: 15.4, stiff: 1.15, top: 235.0, slip: 1.3, ..HATCH_DRIVE }),
    built("hornbill", "Hornbill R", Class::Hatchback, &HORNBILL,
        Drive { mass: 1380.0, horsepower: 320.0, redline: 7000.0, grip: 1.56, downforce: 1.1, brakes: 16.2, stiff: 1.3, travel: 0.2, top: 270.0, ..HATCH_DRIVE }),
];

/// Upright and square, with boxes for arches and four round lamps.
const RALLY_HATCH: Blueprint = Blueprint {
    long: 3.96,
    wide: 1.77,
    high: 1.38,
    axles: [0.78, 3.32],
    wheel: [0.325, 0.23],
    tuck: -0.02,
    ride: 0.25,
    deck: &[
        (0.0, 0.77),
        (0.1, 0.81),
        (1.18, 0.93),
        (3.7, 0.97),
        (3.96, 0.95),
    ],
    crown: 0.03,
    plan: &[(0.0, 0.79), (0.35, 0.82), (3.6, 0.83), (3.96, 0.79)],
    section: &[
        (0.0, 0.03),
        (0.2, 0.005),
        (0.62, 0.0),
        (0.66, 0.012),
        (0.9, 0.025),
        (1.0, 0.05),
    ],
    nose: &[(0.25, 0.1), (0.35, 0.03), (0.55, 0.0), (0.8, 0.05)],
    tail: &[(0.25, 0.08), (0.45, 0.0), (0.95, 0.06)],
    corners: [0.07, 0.05],
    arch: 0.4,
    flare: [0.055, 0.055],
    boxy: true,
    screens: [1.2, 3.84],
    roof: &[(1.86, 1.34), (2.2, 1.375), (2.9, 1.38), (3.42, 1.34)],
    roof_plan: &[(1.8, 0.6), (3.4, 0.57)],
    panes: &[
        [(1.46, 0.98), (2.16, 0.98), (2.16, 1.29), (1.9, 1.29)],
        [(2.23, 0.98), (2.86, 0.98), (2.98, 1.29), (2.23, 1.29)],
        [(2.93, 0.99), (3.24, 1.0), (3.24, 1.24), (3.05, 1.28)],
    ],
    frames: [0.045, 0.07],
    doors: &[1.24, 2.19, 2.98],
    rims: Rims::Spokes(8),
    number: Some((27, 1.72, 0.62)),
    paint: [0.93, 0.93, 0.9],
    accent: [0.62, 0.05, 0.04],
    lamps: (0.6, 0.665),
    details: &[
        (
            Part::FrontBumper,
            Detail::Bumper {
                view: View::Front,
                profile: &[(0.24, 0.02), (0.27, 0.07), (0.5, 0.08), (0.545, 0.02)],
                wrap: 0.3,
                finish: Finish::Paint,
            },
        ),
        // The wide mouth, the ducts beside it, and the lip.
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(-0.42, 0.29), (0.42, 0.29), (0.42, 0.42), (-0.42, 0.42)],
                raise: 0.09,
                finish: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(0.47, 0.3), (0.7, 0.3), (0.7, 0.42), (0.47, 0.42)],
                raise: 0.09,
                finish: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Slab {
                outline: &[(-0.1, 0.235), (0.12, 0.235), (0.12, 0.26), (-0.1, 0.26)],
                across: (-0.74, 0.74),
                finish: Finish::Black,
            },
        ),
        // Grille and lamps in one black band.
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(-0.77, 0.575), (0.77, 0.575), (0.75, 0.745), (-0.75, 0.745)],
                raise: 0.012,
                finish: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Row {
                count: 3,
                step: [0.0, 0.045, 0.0],
                of: &Detail::Plate {
                    view: View::Front,
                    outline: &[(-0.31, 0.605), (0.31, 0.605), (0.31, 0.615), (-0.31, 0.615)],
                    raise: 0.024,
                    finish: Finish::Plain([0.3, 0.3, 0.31]),
                },
            },
        ),
        (
            Part::FrontBumper,
            Detail::Round {
                view: View::Front,
                at: (0.63, 0.66),
                radius: 0.083,
                raise: 0.035,
                turned: 0.0,
                finish: Finish::HeadLamp,
                rim: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Round {
                view: View::Front,
                at: (0.43, 0.66),
                radius: 0.068,
                raise: 0.03,
                turned: 0.0,
                finish: Finish::HeadLamp,
                rim: Finish::Black,
            },
        ),
        (
            Part::FrontBumper,
            Detail::Plate {
                view: View::Front,
                outline: &[(0.5, 0.505), (0.74, 0.505), (0.74, 0.545), (0.5, 0.545)],
                raise: 0.075,
                finish: Finish::Plain([0.75, 0.3, 0.03]),
            },
        ),
        // Louvres and the raised middle of the bonnet.
        (
            Part::Bonnet,
            Detail::Plate {
                view: View::Top,
                outline: &[(-0.33, 0.42), (0.33, 0.42), (0.4, 1.1), (-0.4, 1.1)],
                raise: 0.025,
                finish: Finish::Paint,
            },
        ),
        (
            Part::Bonnet,
            Detail::Row {
                count: 4,
                step: [0.0, 0.075, 0.0],
                of: &Detail::Plate {
                    view: View::Top,
                    outline: &[(0.09, 0.52), (0.28, 0.52), (0.28, 0.55), (0.09, 0.55)],
                    raise: 0.032,
                    finish: Finish::Black,
                },
            },
        ),
        // Doors, wing vents and sills.
        (
            Part::Shell,
            Detail::Row {
                count: 3,
                step: [0.0, 0.05, 0.0],
                of: &Detail::Plate {
                    view: View::Side,
                    outline: &[(1.24, 0.62), (1.36, 0.62), (1.36, 0.64), (1.24, 0.64)],
                    raise: 0.006,
                    finish: Finish::Black,
                },
            },
        ),
        (
            Part::Shell,
            Detail::Slab {
                outline: &[(1.24, 0.2), (2.88, 0.2), (2.88, 0.29), (1.24, 0.29)],
                across: (0.76, 0.86),
                finish: Finish::Black,
            },
        ),
        // The tail: bumper, lamps, plate and exhaust.
        (
            Part::RearBumper,
            Detail::Bumper {
                view: View::Rear,
                profile: &[(0.25, 0.02), (0.29, 0.06), (0.5, 0.075), (0.54, 0.015)],
                wrap: 0.28,
                finish: Finish::Paint,
            },
        ),
        (
            Part::RearBumper,
            Detail::Plate {
                view: View::Rear,
                outline: &[(-0.6, 0.27), (0.6, 0.27), (0.6, 0.35), (-0.6, 0.35)],
                raise: 0.08,
                finish: Finish::Black,
            },
        ),
        (
            Part::Shell,
            Detail::Plate {
                view: View::Rear,
                outline: &[(0.42, 0.62), (0.74, 0.62), (0.73, 0.82), (0.42, 0.82)],
                raise: 0.012,
                finish: Finish::Black,
            },
        ),
        (
            Part::Shell,
            Detail::Plate {
                view: View::Rear,
                outline: &[(0.44, 0.64), (0.72, 0.64), (0.71, 0.8), (0.44, 0.8)],
                raise: 0.022,
                finish: Finish::TailLamp,
            },
        ),
        (
            Part::Shell,
            Detail::Plate {
                view: View::Rear,
                outline: &[(-0.26, 0.64), (0.26, 0.64), (0.26, 0.76), (-0.26, 0.76)],
                raise: 0.012,
                finish: Finish::Plain([0.8, 0.8, 0.76]),
            },
        ),
        (
            Part::Shell,
            Detail::Drum {
                from: [0.45, 0.235, 3.7],
                to: [0.45, 0.235, 4.05],
                radius: 0.045,
                finish: Finish::Chrome,
            },
        ),
        // The spoiler at the end of the roof.
        (
            Part::Wing,
            Detail::Slab {
                outline: &[
                    (3.3, 1.37),
                    (3.36, 1.42),
                    (3.62, 1.47),
                    (3.62, 1.45),
                    (3.4, 1.385),
                ],
                across: (-0.56, 0.56),
                finish: Finish::Paint,
            },
        ),
        (
            Part::Wing,
            Detail::Slab {
                outline: &[
                    (3.3, 1.34),
                    (3.36, 1.43),
                    (3.64, 1.48),
                    (3.6, 1.4),
                    (3.44, 1.33),
                ],
                across: (0.555, 0.58),
                finish: Finish::Paint,
            },
        ),
        // Lamps for the night, and flaps behind the wheels.
        (
            Part::LampPod,
            Detail::Slab {
                outline: &[(-0.02, 0.8), (0.06, 0.8), (0.06, 0.83), (-0.02, 0.83)],
                across: (-0.52, 0.52),
                finish: Finish::Black,
            },
        ),
        (
            Part::LampPod,
            Detail::Row {
                count: 4,
                step: [0.255, 0.0, 0.0],
                of: &Detail::Drum {
                    from: [-0.383, 0.92, 0.08],
                    to: [-0.383, 0.92, -0.03],
                    radius: 0.1,
                    finish: Finish::Black,
                },
            },
        ),
        (
            Part::LampPod,
            Detail::Row {
                count: 4,
                step: [0.255, 0.0, 0.0],
                of: &Detail::Drum {
                    from: [-0.383, 0.92, -0.028],
                    to: [-0.383, 0.92, -0.04],
                    radius: 0.088,
                    finish: Finish::HeadLamp,
                },
            },
        ),
        (
            Part::Shell,
            Detail::Block {
                at: [0.79, 0.26, 1.22],
                size: [0.24, 0.26, 0.015],
                tip: 0.12,
                finish: Finish::Accent,
            },
        ),
        (
            Part::Shell,
            Detail::Block {
                at: [0.79, 0.26, 3.76],
                size: [0.24, 0.26, 0.015],
                tip: 0.12,
                finish: Finish::Accent,
            },
        ),
    ],
    decals: &[
        // Three stripes along the sides and over the bonnet.
        Decal {
            view: View::Side,
            outline: &[(0.0, 0.5), (3.96, 0.5), (3.96, 0.56), (0.0, 0.56)],
            colour: [0.62, 0.05, 0.04],
        },
        Decal {
            view: View::Side,
            outline: &[(0.0, 0.46), (3.96, 0.46), (3.96, 0.485), (0.0, 0.485)],
            colour: [0.03, 0.08, 0.3],
        },
        Decal {
            view: View::Top,
            outline: &[(0.08, 0.0), (0.2, 0.0), (0.2, 4.0), (0.08, 4.0)],
            colour: [0.62, 0.05, 0.04],
        },
        Decal {
            view: View::Top,
            outline: &[(0.23, 0.0), (0.26, 0.0), (0.26, 4.0), (0.23, 4.0)],
            colour: [0.03, 0.08, 0.3],
        },
    ],
    // Angular, with yellow figures, a row of small dials and high-backed seats.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.05, 0.125),
        helm: Helm {
            radius: 0.178,
            thick: 0.017,
            rim: [0.07, 0.07, 0.08],
            spokes: &[180.0, 90.0, -90.0],
            spoke: 0.04,
            hub: 0.05,
            square: false,
        },
        seats: Seats::Shell,
        lever: Lever::Long,
        dash: [0.16, 0.16, 0.18],
        band: [0.11, 0.11, 0.12],
        lining: [0.42, 0.43, 0.45],
        seat: [0.2, 0.24, 0.25],
        bright: [0.7, 0.12, 0.08],
        tunnel: 0.14,
        inlays: &[
            Inlay::Vent((0.02, 0.105), (0.14, 0.045)),
            Inlay::Vent((0.6, 0.105), (0.11, 0.045)),
            Inlay::Vent((-0.6, 0.105), (0.11, 0.045)),
            Inlay::Plate((0.36, 0.19), (0.34, 0.09), [0.2, 0.2, 0.215]),
            Inlay::Plate((0.02, 0.175), (0.18, 0.05), [0.05, 0.05, 0.055]),
            Inlay::Knobs((0.02, 0.225), 4, 0.045),
        ],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};

/// Short ways to write the details of the cars below.
type Fitting = (Part, Detail);

#[rustfmt::skip]
const fn plate(part: Part, view: View, outline: Line, raise: f32, finish: Finish) -> Fitting {
    (part, Detail::Plate { view, outline, raise, finish })
}

/// Several plates or slabs, each moved on by a step.
const fn row(part: Part, count: u8, step: [f32; 3], of: &'static Detail) -> Fitting {
    (part, Detail::Row { count, step, of })
}

/// A thin plate for a [`row`].
#[rustfmt::skip]
const fn slat(view: View, outline: Line, raise: f32, finish: Finish) -> Detail {
    Detail::Plate { view, outline, raise, finish }
}

/// A round lamp that faces straight ahead or back.
#[rustfmt::skip]
const fn lamp(part: Part, view: View, at: (f32, f32), radius: f32, raise: f32, finish: Finish, rim: Finish) -> Fitting {
    (part, Detail::Round { view, at, radius, raise, turned: 0.15, finish, rim })
}

#[rustfmt::skip]
const fn bumper(part: Part, view: View, profile: Line, wrap: f32, finish: Finish) -> Fitting {
    (part, Detail::Bumper { view, profile, wrap, finish })
}

#[rustfmt::skip]
const fn slab(part: Part, outline: Line, across: (f32, f32), finish: Finish) -> Fitting {
    (part, Detail::Slab { outline, across, finish })
}

#[rustfmt::skip]
const fn block(part: Part, at: [f32; 3], size: [f32; 3], finish: Finish) -> Fitting {
    (part, Detail::Block { at, size, tip: 0.0, finish })
}

#[rustfmt::skip]
const fn tube(part: Part, path: &'static [[f32; 3]], radius: f32, finish: Finish) -> Fitting {
    (part, Detail::Tube { path, radius, finish })
}

#[rustfmt::skip]
const fn pipe(from: [f32; 3], to: [f32; 3], radius: f32) -> Fitting {
    (Part::Shell, Detail::Drum { from, to, radius, finish: Finish::Chrome })
}

/// The edge of a wheel arch as a band, for flares of black plastic. The middle
/// is a little above the axle, as that of the arches.
#[rustfmt::skip]
const fn band(along: f32, height: f32, inner: f32, outer: f32) -> [(f32, f32); 18] {
    // Cosine and sine at even steps over a half turn.
    const TURN: [(f32, f32); 9] = [
        (1.0, 0.0), (0.924, 0.383), (0.707, 0.707), (0.383, 0.924), (0.0, 1.0),
        (-0.383, 0.924), (-0.707, 0.707), (-0.924, 0.383), (-1.0, 0.0),
    ];
    let mut line = [(0.0, 0.0); 18];
    let mut k = 0;
    while k < 9 {
        let (cos, sin) = TURN[k];
        line[k] = (along + outer * cos, height + outer * sin);
        line[17 - k] = (along + inner * cos, height + inner * sin);
        k += 1;
    }
    line
}

const AMBER: Finish = Finish::Plain([0.8, 0.33, 0.03]);
const NUMBER_PLATE: Finish = Finish::Plain([0.8, 0.8, 0.76]);
const SILVERY: Finish = Finish::Plain([0.42, 0.42, 0.43]);

/// After the Mini Cooper S of the 1960s: tiny wheels at the very corners, a
/// flat white roof and a wide chrome mouth.
#[rustfmt::skip]
const PIP: Blueprint = Blueprint {
    long: 3.05,
    wide: 1.41,
    high: 1.35,
    axles: [0.52, 2.556],
    wheel: [0.255, 0.155],
    tuck: 0.015,
    ride: 0.2,
    deck: &[(0.0, 0.67), (0.06, 0.75), (0.2, 0.8), (0.86, 0.875), (2.87, 0.88), (2.97, 0.82), (3.05, 0.72)],
    haunch: &[(0.0, -0.01), (0.3, -0.025), (0.9, 0.0)],
    crown: 0.035,
    plan: &[(0.0, 0.63), (0.25, 0.68), (0.6, 0.695), (2.5, 0.695), (2.85, 0.67), (3.05, 0.62)],
    section: &[(0.0, 0.05), (0.3, 0.01), (0.55, 0.0), (0.8, 0.02), (1.0, 0.06)],
    nose: &[(0.2, 0.1), (0.34, 0.02), (0.5, 0.0), (0.7, 0.04)],
    tail: &[(0.2, 0.1), (0.36, 0.02), (0.5, 0.0), (0.85, 0.05)],
    corners: [0.13, 0.13],
    arch: 0.29,
    flare: [0.012, 0.012],
    screens: [0.86, 2.84],
    roof: &[(1.31, 1.305), (1.5, 1.34), (1.9, 1.35), (2.3, 1.34), (2.63, 1.29)],
    roof_plan: &[(1.2, 0.54), (2.7, 0.52)],
    panes: &[
        [(1.11, 0.93), (1.86, 0.93), (1.87, 1.25), (1.35, 1.25)],
        [(1.93, 0.93), (2.65, 0.93), (2.52, 1.25), (1.94, 1.25)],
    ],
    frames: [0.04, 0.07],
    doors: &[1.02, 1.9],
    rims: Rims::Steel,
    classic: true,
    paint: [0.025, 0.17, 0.085],
    accent: WHITE,
    lamps: (0.51, 0.63),
    details: &[
        // The mouth: a chrome frame around black, with thin slats.
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.44), (0.3, 0.44), (0.385, 0.5), (0.37, 0.61), (0.27, 0.69), (-0.27, 0.69), (-0.37, 0.61), (-0.385, 0.5)], 0.014, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.28, 0.46), (0.28, 0.46), (0.36, 0.51), (0.345, 0.6), (0.26, 0.665), (-0.26, 0.665), (-0.345, 0.6), (-0.36, 0.51)], 0.022, Finish::Black),
        row(Part::FrontBumper, 5, [0.0, 0.036, 0.0], &slat(View::Front, &[(-0.3, 0.485), (0.3, 0.485), (0.3, 0.497), (-0.3, 0.497)], 0.03, Finish::Chrome)),
        lamp(Part::FrontBumper, View::Front, (0.515, 0.63), 0.088, 0.05, Finish::HeadLamp, Finish::Chrome),
        lamp(Part::FrontBumper, View::Front, (0.525, 0.475), 0.034, 0.025, AMBER, Finish::Chrome),
        bumper(Part::FrontBumper, View::Front, &[(0.335, 0.02), (0.345, 0.055), (0.395, 0.06), (0.405, 0.02)], 0.16, Finish::Chrome),
        block(Part::FrontBumper, [0.33, 0.4, -0.06], [0.045, 0.15, 0.05], Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.24, 0.24), (0.24, 0.24), (0.24, 0.32), (-0.24, 0.32)], 0.012, Finish::Black),
        // Edge of the bonnet.
        plate(Part::Bonnet, View::Top, &[(0.4, 0.14), (0.412, 0.14), (0.47, 0.82), (0.458, 0.82)], 0.004, Finish::Black),
        // The welded seams on the outside, and chrome along the sills.
        plate(Part::Shell, View::Side, &[(0.86, 0.5), (0.885, 0.5), (0.935, 0.87), (0.91, 0.87)], 0.014, Finish::Paint),
        plate(Part::Shell, View::Side, &[(2.86, 0.4), (2.885, 0.4), (2.865, 0.86), (2.84, 0.86)], 0.014, Finish::Paint),
        plate(Part::Shell, View::Side, &[(0.84, 0.215), (2.24, 0.215), (2.24, 0.24), (0.84, 0.24)], 0.012, Finish::Chrome),
        plate(Part::Shell, View::Side, &[(1.0, 0.885), (2.78, 0.885), (2.78, 0.9), (1.0, 0.9)], 0.006, Finish::Chrome),
        plate(Part::Shell, View::Side, &[(1.485, 0.93), (1.51, 0.93), (1.51, 1.25), (1.485, 1.25)], 0.004, Finish::Chrome),
        // The gutter around the roof.
        tube(Part::Shell, &[[0.548, 1.27, 1.31], [0.55, 1.305, 1.5], [0.545, 1.312, 1.9], [0.54, 1.302, 2.3], [0.53, 1.25, 2.64]], 0.012, Finish::Chrome),
        // The tail: upright lamps, a small lid with the plate, and the bumper.
        plate(Part::Shell, View::Rear, &[(0.47, 0.5), (0.59, 0.5), (0.6, 0.56), (0.59, 0.71), (0.55, 0.74), (0.5, 0.74), (0.47, 0.7)], 0.012, Finish::Chrome),
        plate(Part::Shell, View::Rear, &[(0.485, 0.58), (0.58, 0.58), (0.575, 0.7), (0.545, 0.725), (0.505, 0.725), (0.485, 0.7)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.485, 0.515), (0.575, 0.515), (0.58, 0.57), (0.485, 0.57)], 0.022, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.4, 0.46), (0.4, 0.46), (0.4, 0.472), (-0.4, 0.472)], 0.004, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.4, 0.46), (0.412, 0.46), (0.36, 0.8), (0.348, 0.8)], 0.004, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.25, 0.52), (0.25, 0.52), (0.25, 0.63), (-0.25, 0.63)], 0.012, NUMBER_PLATE),
        plate(Part::Shell, View::Rear, &[(-0.12, 0.66), (0.12, 0.66), (0.1, 0.69), (-0.1, 0.69)], 0.02, Finish::Chrome),
        bumper(Part::RearBumper, View::Rear, &[(0.335, 0.02), (0.345, 0.055), (0.395, 0.06), (0.405, 0.02)], 0.16, Finish::Chrome),
        block(Part::RearBumper, [0.33, 0.4, 3.11], [0.045, 0.15, 0.05], Finish::Chrome),
        pipe([0.06, 0.2, 2.8], [0.06, 0.2, 3.08], 0.024),
    ],
    decals: &[
        Decal { view: View::Top, outline: &[(-0.7, 1.2), (0.7, 1.2), (0.7, 2.66), (-0.7, 2.66)], colour: WHITE },
        Decal { view: View::Top, outline: &[(0.17, -0.1), (0.29, -0.1), (0.29, 0.95), (0.17, 0.95)], colour: WHITE },
    ],
    inside: PIP_INSIDE,
    ..Blueprint::PLAIN
};

/// After the first Renault 5: a straight slope from the roof down to the
/// bumper, tall lamps beside the hatch, and grey plastic shields.
#[rustfmt::skip]
const BRAMBLE: Blueprint = Blueprint {
    long: 3.51,
    wide: 1.525,
    high: 1.4,
    axles: [0.56, 2.98],
    wheel: [0.28, 0.155],
    tuck: 0.03,
    ride: 0.24,
    deck: &[(0.0, 0.73), (0.06, 0.78), (0.9, 0.92), (3.32, 0.93), (3.51, 0.91)],
    haunch: &[(0.0, -0.01), (0.9, 0.0)],
    crown: 0.025,
    plan: &[(0.0, 0.68), (0.4, 0.73), (0.9, 0.755), (2.9, 0.755), (3.51, 0.7)],
    section: &[(0.0, 0.05), (0.25, 0.015), (0.55, 0.0), (0.8, 0.02), (1.0, 0.055)],
    nose: &[(0.24, 0.05), (0.35, 0.0), (0.55, 0.0), (0.75, 0.07)],
    tail: &[(0.24, 0.05), (0.35, 0.0), (0.55, 0.0), (0.93, 0.19)],
    corners: [0.08, 0.04],
    arch: 0.33,
    screens: [0.94, 3.29],
    roof: &[(1.42, 1.335), (1.8, 1.385), (2.3, 1.4), (2.94, 1.35)],
    roof_plan: &[(1.4, 0.57), (3.0, 0.55)],
    panes: &[
        [(1.18, 0.97), (2.02, 0.97), (2.02, 1.3), (1.51, 1.3)],
        [(2.08, 0.97), (2.86, 0.97), (2.66, 1.3), (2.08, 1.3)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.03, 2.05],
    rims: Rims::Steel,
    paint: [0.8, 0.27, 0.025],
    lamps: (0.52, 0.66),
    details: &[
        // Shields of grey plastic instead of bumpers.
        bumper(Part::FrontBumper, View::Front, &[(0.25, 0.0), (0.28, 0.05), (0.5, 0.07), (0.545, 0.01)], 0.24, SHIELD),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.3), (0.3, 0.3), (0.3, 0.36), (-0.3, 0.36)], 0.075, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.44), (0.62, 0.44), (0.62, 0.49), (0.42, 0.49)], 0.075, AMBER),
        plate(Part::FrontBumper, View::Front, &[(-0.25, 0.4), (0.25, 0.4), (0.25, 0.49), (-0.25, 0.49)], 0.08, NUMBER_PLATE),
        // Square lamps in black, with a low grille between them.
        plate(Part::FrontBumper, View::Front, &[(-0.42, 0.6), (0.42, 0.6), (0.42, 0.7), (-0.42, 0.7)], 0.01, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.028, 0.0], &slat(View::Front, &[(-0.4, 0.616), (0.4, 0.616), (0.4, 0.626), (-0.4, 0.626)], 0.018, SILVERY)),
        plate(Part::FrontBumper, View::Front, &[(0.39, 0.575), (0.645, 0.575), (0.645, 0.735), (0.39, 0.735)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.405, 0.59), (0.6, 0.59), (0.63, 0.61), (0.63, 0.705), (0.6, 0.723), (0.405, 0.723)], 0.024, Finish::HeadLamp),
        plate(Part::Bonnet, View::Top, &[(-0.3, 0.76), (0.3, 0.76), (0.3, 0.83), (-0.3, 0.83)], 0.008, Finish::Black),
        // A strip along the doors, and their hidden handles.
        plate(Part::Shell, View::Side, &[(0.92, 0.5), (2.62, 0.5), (2.62, 0.54), (0.92, 0.54)], 0.014, SHIELD),
        plate(Part::Shell, View::Side, &[(1.9, 0.83), (2.02, 0.83), (2.02, 0.9), (1.9, 0.9)], 0.006, Finish::Black),
        // The tail.
        bumper(Part::RearBumper, View::Rear, &[(0.25, 0.0), (0.28, 0.05), (0.51, 0.07), (0.555, 0.01)], 0.24, SHIELD),
        plate(Part::Shell, View::Rear, &[(0.555, 0.58), (0.68, 0.58), (0.665, 0.89), (0.555, 0.89)], 0.012, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.565, 0.7), (0.67, 0.7), (0.655, 0.88), (0.565, 0.88)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.565, 0.59), (0.67, 0.59), (0.67, 0.69), (0.565, 0.69)], 0.022, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.62), (0.26, 0.62), (0.26, 0.73), (-0.26, 0.73)], 0.014, NUMBER_PLATE),
        plate(Part::Shell, View::Rear, &[(-0.08, 0.78), (0.08, 0.78), (0.08, 0.81), (-0.08, 0.81)], 0.02, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.525, 0.56), (0.535, 0.56), (0.535, 0.92), (0.525, 0.92)], 0.004, Finish::Black),
        pipe([-0.42, 0.22, 3.2], [-0.42, 0.22, 3.54], 0.024),
    ],
    inside: BRAMBLE_INSIDE,
    ..Blueprint::PLAIN
};
const SHIELD: Finish = Finish::Plain([0.2, 0.2, 0.21]);

/// After the first Golf GTI: sharp and upright, a black grille framed in red,
/// black arches and a wide post behind the side windows.
#[rustfmt::skip]
const WICKET: Blueprint = Blueprint {
    long: 3.71,
    wide: 1.63,
    high: 1.39,
    axles: [0.68, 3.08],
    wheel: [0.292, 0.18],
    tuck: 0.02,
    ride: 0.235,
    deck: &[(0.0, 0.79), (0.05, 0.815), (1.03, 0.94), (3.5, 0.97), (3.71, 0.94)],
    crown: 0.02,
    plan: &[(0.0, 0.74), (0.4, 0.785), (1.0, 0.795), (3.1, 0.795), (3.71, 0.74)],
    section: &[(0.0, 0.05), (0.25, 0.015), (0.62, 0.0), (0.66, 0.012), (1.0, 0.045)],
    nose: &[(0.24, 0.09), (0.38, 0.03), (0.58, 0.03), (0.8, 0.0)],
    tail: &[(0.24, 0.08), (0.4, 0.0), (0.6, 0.0), (0.95, 0.07)],
    corners: [0.05, 0.05],
    arch: 0.335,
    screens: [1.06, 3.56],
    roof: &[(1.68, 1.335), (2.0, 1.375), (2.6, 1.39), (3.27, 1.355)],
    roof_plan: &[(1.6, 0.6), (3.3, 0.58)],
    panes: &[
        [(1.34, 0.99), (2.2, 0.99), (2.2, 1.3), (1.76, 1.3)],
        [(2.27, 0.99), (3.0, 0.99), (2.87, 1.3), (2.27, 1.3)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.13, 2.23],
    paint: [0.42, 0.43, 0.44],
    lamps: (0.52, 0.69),
    details: &[
        // The grille: a thin red frame, black inside, and one lamp at each end.
        plate(Part::FrontBumper, View::Front, &[(-0.69, 0.585), (0.69, 0.585), (0.69, 0.785), (-0.69, 0.785)], 0.01, Finish::Plain([0.75, 0.04, 0.03])),
        plate(Part::FrontBumper, View::Front, &[(-0.675, 0.6), (0.675, 0.6), (0.675, 0.77), (-0.675, 0.77)], 0.016, Finish::Black),
        row(Part::FrontBumper, 4, [0.0, 0.035, 0.0], &slat(View::Front, &[(-0.4, 0.625), (0.4, 0.625), (0.4, 0.634), (-0.4, 0.634)], 0.024, Finish::Plain([0.16, 0.16, 0.17]))),
        lamp(Part::FrontBumper, View::Front, (0.53, 0.686), 0.086, 0.04, Finish::HeadLamp, Finish::Black),
        // Black bumper with lamps in it, slots below, and the spoiler.
        bumper(Part::FrontBumper, View::Front, &[(0.43, 0.01), (0.44, 0.075), (0.53, 0.08), (0.545, 0.01)], 0.2, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.455), (0.62, 0.455), (0.62, 0.51), (0.42, 0.51)], 0.086, AMBER),
        plate(Part::FrontBumper, View::Front, &[(-0.45, 0.33), (0.45, 0.33), (0.45, 0.4), (-0.45, 0.4)], 0.01, Finish::Black),
        bumper(Part::FrontBumper, View::Front, &[(0.236, 0.05), (0.24, 0.06), (0.3, 0.02), (0.31, 0.0)], 0.22, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.24, 0.43), (0.24, 0.43), (0.24, 0.53), (-0.24, 0.53)], 0.09, NUMBER_PLATE),
        // Arches and the stripe between them.
        plate(Part::Shell, View::Side, &band(0.68, 0.312, 0.33, 0.385), 0.024, Finish::Black),
        plate(Part::Shell, View::Side, &band(3.08, 0.312, 0.33, 0.385), 0.024, Finish::Black),
        plate(Part::Shell, View::Side, &[(1.06, 0.245), (2.7, 0.245), (2.7, 0.3), (1.06, 0.3)], 0.014, Finish::Black),
        plate(Part::Shell, View::Side, &[(1.05, 0.52), (2.71, 0.52), (2.71, 0.55), (1.05, 0.55)], 0.012, Finish::Black),
        // A black edge around the rear window.
        tube(Part::Shell, &[[0.0, 0.985, 3.575], [0.68, 0.985, 3.55], [0.56, 1.33, 3.31], [0.0, 1.365, 3.29]], 0.02, Finish::Black),
        tube(Part::Shell, &[[0.0, 0.985, 3.575], [-0.68, 0.985, 3.55], [-0.56, 1.33, 3.31], [0.0, 1.365, 3.29]], 0.02, Finish::Black),
        // The tail.
        plate(Part::Shell, View::Rear, &[(0.42, 0.66), (0.71, 0.66), (0.7, 0.81), (0.42, 0.81)], 0.012, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.43, 0.67), (0.59, 0.67), (0.59, 0.8), (0.43, 0.8)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.6, 0.67), (0.7, 0.67), (0.69, 0.8), (0.6, 0.8)], 0.022, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.27, 0.66), (0.27, 0.66), (0.27, 0.78), (-0.27, 0.78)], 0.012, NUMBER_PLATE),
        plate(Part::Shell, View::Rear, &[(-0.05, 0.85), (0.05, 0.85), (0.05, 0.875), (-0.05, 0.875)], 0.018, Finish::Black),
        bumper(Part::RearBumper, View::Rear, &[(0.43, 0.01), (0.44, 0.075), (0.53, 0.08), (0.545, 0.01)], 0.22, Finish::Black),
        pipe([-0.45, 0.23, 3.4], [-0.45, 0.23, 3.76], 0.028),
    ],
    inside: WICKET_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Fiat 500 of the 1960s: a little egg with a cloth roof, no grille,
/// and its engine behind louvres in the tail.
#[rustfmt::skip]
const TANSY: Blueprint = Blueprint {
    long: 2.97,
    wide: 1.32,
    high: 1.325,
    axles: [0.54, 2.38],
    wheel: [0.262, 0.14],
    tuck: 0.015,
    ride: 0.215,
    deck: &[(0.0, 0.6), (0.05, 0.68), (0.2, 0.77), (0.5, 0.86), (0.78, 0.905), (2.5, 0.925), (2.62, 0.88), (2.8, 0.78), (2.92, 0.67), (2.97, 0.58)],
    haunch: &[(0.0, -0.02), (0.3, -0.05), (0.8, 0.0), (2.5, 0.0), (2.7, -0.04), (2.97, -0.02)],
    crown: 0.035,
    plan: &[(0.0, 0.55), (0.3, 0.63), (0.7, 0.65), (2.3, 0.65), (2.7, 0.62), (2.97, 0.54)],
    section: &[(0.0, 0.05), (0.3, 0.01), (0.6, 0.0), (0.74, 0.0), (0.78, 0.015), (1.0, 0.055)],
    nose: &[(0.21, 0.12), (0.35, 0.03), (0.48, 0.0), (0.65, 0.05)],
    tail: &[(0.21, 0.1), (0.35, 0.02), (0.45, 0.0), (0.65, 0.03)],
    corners: [0.18, 0.2],
    arch: 0.295,
    flare: [0.012, 0.012],
    screens: [0.78, 2.5],
    roof: &[(1.21, 1.275), (1.45, 1.315), (1.65, 1.325), (1.95, 1.305), (2.27, 1.24)],
    roof_plan: &[(1.1, 0.49), (1.7, 0.49), (2.2, 0.46)],
    panes: &[
        [(1.0, 0.965), (1.73, 0.965), (1.73, 1.235), (1.24, 1.23)],
        [(1.79, 0.965), (2.32, 0.965), (2.19, 1.19), (1.79, 1.235)],
    ],
    frames: [0.04, 0.05],
    doors: &[0.9, 1.76],
    rims: Rims::Steel,
    classic: true,
    paint: [0.4, 0.62, 0.68],
    lamps: (0.45, 0.65),
    details: &[
        lamp(Part::FrontBumper, View::Front, (0.445, 0.655), 0.083, 0.055, Finish::HeadLamp, Finish::Chrome),
        lamp(Part::FrontBumper, View::Front, (0.45, 0.515), 0.032, 0.03, AMBER, Finish::Chrome),
        // Chrome whiskers where others have a grille.
        plate(Part::FrontBumper, View::Front, &[(-0.21, 0.575), (0.21, 0.575), (0.21, 0.59), (-0.21, 0.59)], 0.014, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.055, 0.555), (0.055, 0.555), (0.055, 0.61), (-0.055, 0.61)], 0.022, Finish::Chrome),
        plate(Part::FrontBumper, View::Front, &[(-0.2, 0.43), (0.2, 0.43), (0.2, 0.5), (-0.2, 0.5)], 0.012, NUMBER_PLATE),
        bumper(Part::FrontBumper, View::Front, &[(0.335, 0.02), (0.345, 0.05), (0.39, 0.055), (0.4, 0.02)], 0.2, Finish::Chrome),
        // Edges of the lid, and a chrome line down its middle.
        plate(Part::Bonnet, View::Top, &[(0.33, 0.14), (0.342, 0.14), (0.43, 0.73), (0.418, 0.73)], 0.004, Finish::Black),
        plate(Part::Bonnet, View::Top, &[(-0.008, 0.1), (0.008, 0.1), (0.008, 0.72), (-0.008, 0.72)], 0.01, Finish::Chrome),
        // The cloth roof.
        plate(Part::Shell, View::Top, &[(-0.4, 1.27), (0.4, 1.27), (0.4, 2.2), (-0.4, 2.2)], 0.014, Finish::Plain([0.07, 0.065, 0.06])),
        row(Part::Shell, 2, [0.0, 0.31, 0.0], &slat(View::Top, &[(-0.39, 1.5), (0.39, 1.5), (0.39, 1.52), (-0.39, 1.52)], 0.022, Finish::Plain([0.13, 0.12, 0.11]))),
        // The crease along the sides, chrome sills, and the opening front pane.
        plate(Part::Shell, View::Side, &[(0.2, 0.7), (0.9, 0.735), (2.4, 0.735), (2.8, 0.66), (2.8, 0.645), (2.4, 0.72), (0.9, 0.72), (0.2, 0.685)], 0.012, Finish::Paint),
        plate(Part::Shell, View::Side, &[(0.86, 0.225), (2.06, 0.225), (2.06, 0.25), (0.86, 0.25)], 0.012, Finish::Chrome),
        plate(Part::Shell, View::Side, &[(1.225, 0.965), (1.245, 0.965), (1.3, 1.228), (1.28, 1.228)], 0.004, Finish::Chrome),
        // The tail: louvres above the engine and on its lid, and small lamps.
        row(Part::Shell, 4, [0.0, 0.034, 0.0], &slat(View::Top, &[(-0.34, 2.54), (0.34, 2.54), (0.34, 2.554), (-0.34, 2.554)], 0.006, Finish::Black)),
        row(Part::Shell, 5, [0.0, 0.026, 0.0], &slat(View::Rear, &[(0.06, 0.55), (0.27, 0.55), (0.27, 0.562), (0.06, 0.562)], 0.008, Finish::Black)),
        plate(Part::Shell, View::Top, &[(0.385, 2.66), (0.397, 2.66), (0.36, 2.94), (0.348, 2.94)], 0.004, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.41, 0.48), (0.49, 0.48), (0.49, 0.61), (0.41, 0.61)], 0.016, Finish::Chrome),
        plate(Part::Shell, View::Rear, &[(0.42, 0.53), (0.48, 0.53), (0.48, 0.6), (0.42, 0.6)], 0.026, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.42, 0.49), (0.48, 0.49), (0.48, 0.525), (0.42, 0.525)], 0.026, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.2, 0.42), (0.2, 0.42), (0.2, 0.53), (-0.2, 0.53)], 0.014, NUMBER_PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.325, 0.02), (0.335, 0.05), (0.38, 0.055), (0.39, 0.02)], 0.2, Finish::Chrome),
        pipe([-0.3, 0.215, 2.75], [-0.3, 0.215, 3.0], 0.02),
    ],
    inside: TANSY_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Honda e: smooth and round, with a black oval face at both ends.
#[rustfmt::skip]
const JOLT: Blueprint = Blueprint {
    long: 3.895,
    wide: 1.752,
    high: 1.51,
    axles: [0.7, 3.235],
    wheel: [0.317, 0.21],
    tuck: 0.01,
    ride: 0.24,
    deck: &[(0.0, 0.8), (0.05, 0.86), (0.25, 0.92), (0.95, 1.0), (3.74, 1.03), (3.895, 0.98)],
    haunch: &[(0.0, -0.02), (0.4, -0.02), (0.95, 0.0)],
    crown: 0.04,
    plan: &[(0.0, 0.76), (0.4, 0.84), (1.0, 0.86), (3.0, 0.86), (3.5, 0.84), (3.895, 0.77)],
    section: &[(0.0, 0.05), (0.2, 0.01), (0.5, 0.0), (0.8, 0.02), (1.0, 0.07)],
    nose: &[(0.24, 0.1), (0.38, 0.01), (0.55, 0.0), (0.82, 0.06)],
    tail: &[(0.24, 0.1), (0.4, 0.01), (0.6, 0.0), (1.0, 0.09)],
    corners: [0.16, 0.14],
    arch: 0.36,
    flare: [0.012, 0.012],
    screens: [0.98, 3.74],
    roof: &[(1.68, 1.45), (2.0, 1.495), (2.4, 1.51), (2.9, 1.505), (3.5, 1.455)],
    roof_plan: &[(1.6, 0.62), (2.5, 0.62), (3.5, 0.59)],
    panes: &[
        [(1.3, 1.055), (2.17, 1.055), (2.17, 1.41), (1.76, 1.41)],
        [(2.23, 1.055), (3.14, 1.07), (3.08, 1.38), (2.23, 1.41)],
    ],
    frames: [0.045, 0.07],
    doors: &[1.08, 2.2, 3.02],
    mirrors: false,
    rims: Rims::Spokes(5),
    paint: [0.8, 0.72, 0.06],
    lamps: (0.54, 0.665),
    details: &[
        // The face: a black oval with a round lamp at each end.
        plate(Part::FrontBumper, View::Front, &[(-0.64, 0.55), (0.64, 0.55), (0.71, 0.59), (0.73, 0.665), (0.71, 0.74), (0.64, 0.78), (-0.64, 0.78), (-0.71, 0.74), (-0.73, 0.665), (-0.71, 0.59)], 0.012, Finish::Black),
        lamp(Part::FrontBumper, View::Front, (0.555, 0.665), 0.084, 0.05, Finish::HeadLamp, SILVERY),
        plate(Part::FrontBumper, View::Front, &[(-0.05, 0.645), (0.05, 0.645), (0.05, 0.685), (-0.05, 0.685)], 0.02, SILVERY),
        plate(Part::FrontBumper, View::Front, &[(-0.5, 0.3), (0.5, 0.3), (0.56, 0.4), (-0.56, 0.4)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.25, 0.42), (0.25, 0.42), (0.25, 0.52), (-0.25, 0.52)], 0.012, NUMBER_PLATE),
        bumper(Part::FrontBumper, View::Front, &[(0.215, 0.0), (0.225, 0.02), (0.28, 0.02), (0.285, 0.0)], 0.28, Finish::Black),
        // The lid over the sockets, in the middle of the bonnet.
        plate(Part::Bonnet, View::Top, &[(-0.27, 0.27), (0.27, 0.27), (0.32, 0.33), (0.32, 0.55), (0.27, 0.6), (-0.27, 0.6), (-0.32, 0.55), (-0.32, 0.33)], 0.008, Finish::Black),
        plate(Part::Shell, View::Top, &[(-0.7, 0.88), (0.7, 0.88), (0.72, 0.965), (-0.72, 0.965)], 0.006, Finish::Black),
        // The dark glass roof, black posts, and cameras instead of mirrors.
        plate(Part::Shell, View::Top, &[(-0.52, 1.72), (0.52, 1.72), (0.52, 3.1), (-0.52, 3.1)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(1.05, 1.03), (1.27, 1.055), (1.74, 1.41), (1.72, 1.44), (1.66, 1.44)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.175, 1.055), (2.225, 1.055), (2.225, 1.41), (2.175, 1.41)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(3.14, 1.07), (3.34, 1.1), (3.26, 1.35), (3.08, 1.38)], 0.006, Finish::Black),
        block(Part::Shell, [0.86, 1.08, 1.36], [0.16, 0.035, 0.07], Finish::Black),
        // Dark sills.
        slab(Part::Shell, &[(1.07, 0.2), (2.87, 0.2), (2.87, 0.3), (1.07, 0.3)], (0.72, 0.865), Finish::Black),
        plate(Part::Shell, View::Side, &band(0.7, 0.337, 0.355, 0.385), 0.018, Finish::Black),
        plate(Part::Shell, View::Side, &band(3.235, 0.337, 0.355, 0.385), 0.018, Finish::Black),
        // The tail has the same oval.
        plate(Part::Shell, View::Rear, &[(-0.64, 0.64), (0.64, 0.64), (0.71, 0.68), (0.73, 0.76), (0.71, 0.84), (0.64, 0.88), (-0.64, 0.88), (-0.71, 0.84), (-0.73, 0.76), (-0.71, 0.68)], 0.012, Finish::Black),
        lamp(Part::Shell, View::Rear, (0.56, 0.76), 0.086, 0.05, Finish::TailLamp, SILVERY),
        plate(Part::Shell, View::Rear, &[(-0.05, 0.74), (0.05, 0.74), (0.05, 0.78), (-0.05, 0.78)], 0.02, SILVERY),
        plate(Part::RearBumper, View::Rear, &[(-0.26, 0.44), (0.26, 0.44), (0.26, 0.55), (-0.26, 0.55)], 0.014, NUMBER_PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.225, 0.0), (0.235, 0.025), (0.38, 0.025), (0.39, 0.0)], 0.28, Finish::Black),
        slab(Part::Wing, &[(3.44, 1.462), (3.62, 1.44), (3.62, 1.42), (3.52, 1.42)], (-0.57, 0.57), Finish::Paint),
    ],
    inside: JOLT_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Renault 5 Turbo: the small hatchback with its engine where the
/// rear seat was, and hips as wide as a door to feed and hold it.
#[rustfmt::skip]
const THIMBLE: Blueprint = Blueprint {
    long: 3.66,
    wide: 1.752,
    high: 1.323,
    axles: [0.66, 3.09],
    wheel: [0.298, 0.235],
    tuck: 0.03,
    ride: 0.19,
    deck: &[(0.0, 0.67), (0.06, 0.72), (1.0, 0.86), (3.42, 0.87), (3.66, 0.85)],
    haunch: &[(0.0, -0.01), (1.0, 0.0), (2.2, 0.0), (2.5, -0.03), (3.2, -0.03), (3.4, 0.0), (3.66, -0.01)],
    crown: 0.025,
    plan: &[(0.0, 0.7), (0.45, 0.765), (1.1, 0.765), (2.34, 0.765), (2.45, 0.865), (2.6, 0.876), (3.4, 0.876), (3.66, 0.83)],
    section: &[(0.0, 0.03), (0.25, 0.005), (0.7, 0.0), (0.88, 0.02), (1.0, 0.055)],
    nose: &[(0.19, 0.03), (0.3, 0.0), (0.48, 0.0), (0.7, 0.07)],
    tail: &[(0.19, 0.06), (0.32, 0.0), (0.5, 0.0), (0.87, 0.17)],
    corners: [0.1, 0.06],
    arch: 0.35,
    flare: [0.075, 0.012],
    screens: [1.04, 3.44],
    roof: &[(1.52, 1.265), (1.9, 1.31), (2.4, 1.323), (3.06, 1.275)],
    roof_plan: &[(1.4, 0.57), (3.1, 0.55)],
    waist: &[(1.0, 0.715), (2.2, 0.71), (3.44, 0.68)],
    panes: &[
        [(1.28, 0.91), (2.12, 0.91), (2.12, 1.225), (1.61, 1.225)],
        [(2.18, 0.91), (2.98, 0.91), (2.77, 1.225), (2.18, 1.225)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.13, 2.15],
    rims: Rims::Spokes(6),
    paint: [0.03, 0.12, 0.42],
    lamps: (0.53, 0.59),
    details: &[
        // A deep front end with ducts and lamps.
        bumper(Part::FrontBumper, View::Front, &[(0.18, 0.06), (0.2, 0.08), (0.42, 0.075), (0.47, 0.01)], 0.24, Finish::Paint),
        plate(Part::FrontBumper, View::Front, &[(-0.38, 0.23), (0.38, 0.23), (0.38, 0.38), (-0.38, 0.38)], 0.085, Finish::Black),
        row(Part::FrontBumper, 2, [0.0, 0.05, 0.0], &slat(View::Front, &[(-0.38, 0.275), (0.38, 0.275), (0.38, 0.285), (-0.38, 0.285)], 0.093, SILVERY)),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.22), (0.66, 0.22), (0.66, 0.3), (0.42, 0.3)], 0.085, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.43, 0.34), (0.64, 0.34), (0.64, 0.4), (0.43, 0.4)], 0.085, AMBER),
        slab(Part::FrontBumper, &[(-0.11, 0.165), (0.1, 0.165), (0.1, 0.19), (-0.11, 0.19)], (-0.68, 0.68), Finish::Black),
        // The small car's own face above it.
        plate(Part::FrontBumper, View::Front, &[(-0.4, 0.53), (0.4, 0.53), (0.4, 0.635), (-0.4, 0.635)], 0.01, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.03, 0.0], &slat(View::Front, &[(-0.39, 0.547), (0.39, 0.547), (0.39, 0.557), (-0.39, 0.557)], 0.018, SILVERY)),
        plate(Part::FrontBumper, View::Front, &[(0.4, 0.505), (0.665, 0.505), (0.665, 0.67), (0.4, 0.67)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.415, 0.52), (0.62, 0.52), (0.65, 0.54), (0.65, 0.64), (0.62, 0.658), (0.415, 0.658)], 0.024, Finish::HeadLamp),
        // Vents in the bonnet.
        row(Part::Bonnet, 3, [0.0, 0.07, 0.0], &slat(View::Top, &[(0.12, 0.45), (0.4, 0.45), (0.4, 0.49), (0.12, 0.49)], 0.012, Finish::Black)),
        // The tall intakes at the front of the hips.
        slab(Part::Shell, &[(2.29, 0.33), (2.48, 0.33), (2.48, 0.72), (2.33, 0.72)], (0.74, 0.872), Finish::Black),
        row(Part::Shell, 4, [0.0, 0.08, 0.008], &Detail::Slab { outline: &[(2.285, 0.4), (2.47, 0.4), (2.47, 0.415), (2.285, 0.415)], across: (0.74, 0.88), finish: Finish::Paint }),
        // Slats over the rear side windows, as the engine sits behind them.
        row(Part::Shell, 5, [0.0, 0.056, 0.0], &slat(View::Side, &[(2.2, 0.94), (2.8, 0.94), (2.8, 0.962), (2.2, 0.962)], 0.012, Finish::Black)),
        slab(Part::Shell, &[(1.04, 0.16), (2.7, 0.16), (2.7, 0.24), (1.04, 0.24)], (0.68, 0.79), Finish::Black),
        // The tail: tall lamps, a dark mesh low down, and one wide exhaust.
        bumper(Part::RearBumper, View::Rear, &[(0.2, 0.01), (0.23, 0.05), (0.42, 0.06), (0.47, 0.01)], 0.2, Finish::Paint),
        plate(Part::RearBumper, View::Rear, &[(-0.6, 0.22), (0.6, 0.22), (0.6, 0.34), (-0.6, 0.34)], 0.065, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.56, 0.5), (0.7, 0.5), (0.68, 0.82), (0.56, 0.82)], 0.012, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.57, 0.62), (0.69, 0.62), (0.67, 0.81), (0.57, 0.81)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.57, 0.51), (0.69, 0.51), (0.69, 0.61), (0.57, 0.61)], 0.022, AMBER),
        plate(Part::Shell, View::Rear, &[(-0.5, 0.52), (0.5, 0.52), (0.5, 0.67), (-0.5, 0.67)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.54), (0.26, 0.54), (0.26, 0.65), (-0.26, 0.65)], 0.02, NUMBER_PLATE),
        slab(Part::Wing, &[(3.0, 1.286), (3.16, 1.28), (3.17, 1.255), (3.1, 1.25)], (-0.54, 0.54), Finish::Black),
        pipe([-0.36, 0.2, 3.4], [-0.36, 0.2, 3.74], 0.045),
    ],
    inside: THIMBLE_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Peugeot 205 GTI: slim posts, slanted lamps, black arches and a red
/// line around the black bumpers.
#[rustfmt::skip]
const MARTEN: Blueprint = Blueprint {
    long: 3.705,
    wide: 1.59,
    high: 1.355,
    axles: [0.7, 3.12],
    wheel: [0.29, 0.185],
    tuck: 0.015,
    ride: 0.215,
    deck: &[(0.0, 0.7), (0.05, 0.735), (0.4, 0.82), (1.04, 0.92), (3.46, 0.95), (3.705, 0.92)],
    haunch: &[(0.0, -0.01), (1.0, 0.0)],
    crown: 0.03,
    plan: &[(0.0, 0.7), (0.4, 0.765), (1.0, 0.775), (3.1, 0.775), (3.705, 0.715)],
    section: &[(0.0, 0.05), (0.25, 0.012), (0.55, 0.0), (0.8, 0.02), (1.0, 0.055)],
    nose: &[(0.21, 0.08), (0.34, 0.01), (0.52, 0.0), (0.72, 0.1)],
    tail: &[(0.21, 0.08), (0.36, 0.0), (0.55, 0.0), (0.94, 0.12)],
    corners: [0.1, 0.07],
    arch: 0.335,
    screens: [1.06, 3.5],
    roof: &[(1.68, 1.295), (2.0, 1.34), (2.5, 1.355), (3.18, 1.315)],
    roof_plan: &[(1.6, 0.57), (3.2, 0.55)],
    panes: &[
        [(1.33, 0.97), (2.22, 0.975), (2.22, 1.27), (1.76, 1.265)],
        [(2.28, 0.975), (2.96, 0.985), (2.8, 1.26), (2.28, 1.27)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.12, 2.25],
    paint: [0.17, 0.175, 0.19],
    lamps: (0.5, 0.63),
    details: &[
        // Slanted lamps, with the grille between them.
        plate(Part::FrontBumper, View::Front, &[(-0.68, 0.56), (0.68, 0.56), (0.66, 0.7), (0.3, 0.68), (-0.3, 0.68), (-0.66, 0.7)], 0.01, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.034, 0.0], &slat(View::Front, &[(-0.29, 0.578), (0.29, 0.578), (0.29, 0.592), (-0.29, 0.592)], 0.02, SILVERY)),
        plate(Part::FrontBumper, View::Front, &[(0.32, 0.572), (0.585, 0.572), (0.57, 0.69), (0.35, 0.672)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(0.595, 0.572), (0.675, 0.572), (0.655, 0.695), (0.58, 0.69)], 0.022, AMBER),
        // Black bumper with the red line, and long lamps below it.
        bumper(Part::FrontBumper, View::Front, &[(0.375, 0.01), (0.39, 0.065), (0.51, 0.065), (0.53, 0.01)], 0.24, Finish::Black),
        bumper(Part::FrontBumper, View::Front, &[(0.468, 0.066), (0.47, 0.072), (0.49, 0.072), (0.492, 0.066)], 0.236, Finish::Plain([0.7, 0.03, 0.03])),
        plate(Part::FrontBumper, View::Front, &[(-0.3, 0.24), (0.3, 0.24), (0.3, 0.35), (-0.3, 0.35)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.35, 0.26), (0.58, 0.26), (0.58, 0.345), (0.35, 0.345)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.36, 0.27), (0.57, 0.27), (0.57, 0.335), (0.36, 0.335)], 0.022, Finish::HeadLamp),
        plate(Part::FrontBumper, View::Front, &[(-0.23, 0.39), (0.23, 0.39), (0.23, 0.48), (-0.23, 0.48)], 0.08, NUMBER_PLATE),
        plate(Part::Bonnet, View::Top, &[(-0.5, 0.93), (0.5, 0.93), (0.52, 1.0), (-0.52, 1.0)], 0.006, Finish::Black),
        // Arches, mouldings with their red line, and sills.
        plate(Part::Shell, View::Side, &band(0.7, 0.31, 0.33, 0.38), 0.024, Finish::Black),
        plate(Part::Shell, View::Side, &band(3.12, 0.31, 0.33, 0.38), 0.024, Finish::Black),
        plate(Part::Shell, View::Side, &[(1.07, 0.42), (2.75, 0.42), (2.75, 0.52), (1.07, 0.52)], 0.018, Finish::Black),
        plate(Part::Shell, View::Side, &[(1.07, 0.478), (2.75, 0.478), (2.75, 0.496), (1.07, 0.496)], 0.024, Finish::Plain([0.7, 0.03, 0.03])),
        plate(Part::Shell, View::Side, &[(1.05, 0.22), (2.77, 0.22), (2.77, 0.28), (1.05, 0.28)], 0.014, Finish::Black),
        // The dark trim behind the side windows.
        plate(Part::Shell, View::Side, &[(3.0, 0.985), (3.14, 0.99), (2.98, 1.26), (2.84, 1.265)], 0.01, Finish::Black),
        // The tail: ribbed lamps joined by a dark panel.
        plate(Part::Shell, View::Rear, &[(-0.69, 0.58), (0.69, 0.58), (0.68, 0.79), (-0.68, 0.79)], 0.01, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.43, 0.6), (0.68, 0.6), (0.675, 0.7), (0.43, 0.7)], 0.02, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(0.43, 0.71), (0.675, 0.71), (0.67, 0.775), (0.43, 0.775)], 0.02, AMBER),
        row(Part::Shell, 3, [0.0, 0.045, 0.0], &slat(View::Rear, &[(0.43, 0.625), (0.68, 0.625), (0.68, 0.635), (0.43, 0.635)], 0.026, Finish::Black)),
        plate(Part::Shell, View::Rear, &[(-0.27, 0.62), (0.27, 0.62), (0.27, 0.74), (-0.27, 0.74)], 0.02, NUMBER_PLATE),
        bumper(Part::RearBumper, View::Rear, &[(0.375, 0.01), (0.39, 0.065), (0.52, 0.065), (0.54, 0.01)], 0.22, Finish::Black),
        bumper(Part::RearBumper, View::Rear, &[(0.468, 0.066), (0.47, 0.072), (0.49, 0.072), (0.492, 0.066)], 0.216, Finish::Plain([0.7, 0.03, 0.03])),
        slab(Part::Wing, &[(3.12, 1.325), (3.26, 1.322), (3.27, 1.3), (3.2, 1.29)], (-0.53, 0.53), Finish::Black),
        pipe([-0.42, 0.21, 3.4], [-0.42, 0.21, 3.76], 0.03),
        pipe([-0.35, 0.21, 3.4], [-0.35, 0.21, 3.76], 0.03),
    ],
    inside: MARTEN_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Toyota GR Yaris: three doors, a falling roof, wide hips and a
/// grille that takes the whole front.
#[rustfmt::skip]
const ZINNIA: Blueprint = Blueprint {
    long: 3.995,
    wide: 1.805,
    high: 1.455,
    axles: [0.82, 3.38],
    wheel: [0.325, 0.235],
    tuck: 0.02,
    ride: 0.2,
    deck: &[(0.0, 0.72), (0.06, 0.79), (0.3, 0.88), (1.08, 0.99), (2.4, 1.01), (3.74, 1.06), (3.995, 1.0)],
    haunch: &[(0.0, -0.03), (0.4, -0.01), (1.0, 0.0), (2.4, -0.02), (3.0, -0.09), (3.35, -0.08), (3.72, 0.0), (3.995, -0.02)],
    crown: 0.035,
    plan: &[(0.0, 0.74), (0.35, 0.83), (0.82, 0.875), (1.35, 0.845), (2.3, 0.84), (2.75, 0.87), (3.15, 0.9025), (3.6, 0.895), (3.995, 0.78)],
    section: &[(0.0, 0.04), (0.2, 0.02), (0.4, 0.025), (0.7, 0.0), (0.88, 0.01), (1.0, 0.06)],
    nose: &[(0.2, 0.05), (0.32, 0.0), (0.5, 0.0), (0.76, 0.09)],
    tail: &[(0.2, 0.12), (0.36, 0.02), (0.55, 0.0), (0.72, 0.02), (1.03, 0.12)],
    corners: [0.2, 0.16],
    arch: 0.375,
    flare: [0.018, 0.018],
    screens: [1.1, 3.78],
    roof: &[(1.86, 1.4), (2.15, 1.445), (2.5, 1.455), (2.95, 1.42), (3.44, 1.345)],
    roof_plan: &[(1.8, 0.6), (2.5, 0.59), (3.45, 0.53)],
    waist: &[(1.05, 0.79), (2.4, 0.785), (3.2, 0.74), (3.8, 0.68)],
    panes: &[
        [(1.42, 1.05), (2.48, 1.07), (2.46, 1.38), (1.95, 1.36)],
        [(2.54, 1.075), (3.12, 1.16), (3.03, 1.32), (2.52, 1.38)],
    ],
    frames: [0.05, 0.06],
    doors: &[1.24, 2.52],
    rims: Rims::Spokes(10),
    paint: [0.6, 0.02, 0.025],
    accent: [0.1, 0.1, 0.105],
    lamps: (0.62, 0.69),
    details: &[
        // One huge mouth, a duct at each corner, and a lip below.
        plate(Part::FrontBumper, View::Front, &[(-0.55, 0.25), (0.55, 0.25), (0.6, 0.3), (0.5, 0.56), (0.44, 0.6), (-0.44, 0.6), (-0.5, 0.56), (-0.6, 0.3)], 0.014, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.085, 0.0], &slat(View::Front, &[(-0.44, 0.33), (0.44, 0.33), (0.44, 0.34), (-0.44, 0.34)], 0.022, Finish::Plain([0.13, 0.13, 0.135]))),
        plate(Part::FrontBumper, View::Front, &[(-0.25, 0.38), (0.25, 0.38), (0.25, 0.48), (-0.25, 0.48)], 0.03, NUMBER_PLATE),
        plate(Part::FrontBumper, View::Front, &[(0.66, 0.29), (0.78, 0.31), (0.78, 0.54), (0.61, 0.52)], 0.014, Finish::Black),
        slab(Part::FrontBumper, &[(-0.03, 0.18), (0.25, 0.18), (0.25, 0.21), (-0.03, 0.21)], (-0.66, 0.66), Finish::Black),
        // Narrow lamps swept back into the wings, joined by a slot.
        plate(Part::FrontBumper, View::Front, &[(-0.42, 0.655), (0.42, 0.655), (0.42, 0.685), (-0.42, 0.685)], 0.01, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.42, 0.635), (0.68, 0.65), (0.79, 0.7), (0.79, 0.785), (0.62, 0.76), (0.42, 0.7)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.44, 0.65), (0.68, 0.665), (0.775, 0.71), (0.775, 0.768), (0.62, 0.745), (0.44, 0.69)], 0.022, Finish::HeadLamp),
        // The roof of black carbon.
        plate(Part::Shell, View::Top, &[(-0.55, 1.9), (0.55, 1.9), (0.52, 3.4), (-0.52, 3.4)], 0.006, Finish::Black),
        // Dark sills and arch edges.
        slab(Part::Shell, &[(1.2, 0.17), (3.0, 0.17), (3.0, 0.27), (1.2, 0.25)], (0.74, 0.86), Finish::Black),
        plate(Part::Shell, View::Side, &[(1.3, 1.02), (2.5, 1.04), (3.14, 1.135), (3.14, 1.15), (2.5, 1.058), (1.3, 1.038)], 0.008, Finish::Black),
        plate(Part::Shell, View::Side, &[(2.485, 1.07), (2.545, 1.075), (2.525, 1.38), (2.46, 1.38)], 0.006, Finish::Black),
        // The tail: lamps joined by a black bar, and two round exhausts.
        plate(Part::Shell, View::Rear, &[(-0.5, 0.8), (0.5, 0.8), (0.5, 0.85), (-0.5, 0.85)], 0.012, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.44, 0.76), (0.8, 0.72), (0.82, 0.83), (0.76, 0.93), (0.6, 0.9), (0.44, 0.86)], 0.014, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.46, 0.775), (0.79, 0.735), (0.8, 0.83), (0.75, 0.915), (0.68, 0.9), (0.7, 0.83), (0.46, 0.845)], 0.034, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(-0.26, 0.6), (0.26, 0.6), (0.26, 0.71), (-0.26, 0.71)], 0.012, NUMBER_PLATE),
        plate(Part::RearBumper, View::Rear, &[(-0.62, 0.21), (0.62, 0.21), (0.7, 0.3), (0.62, 0.4), (-0.62, 0.4), (-0.7, 0.3)], 0.014, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(0.68, 0.42), (0.78, 0.42), (0.78, 0.55), (0.72, 0.55)], 0.012, Finish::Black),
        bumper(Part::RearBumper, View::Rear, &[(0.41, 0.0), (0.44, 0.03), (0.56, 0.03), (0.59, 0.0)], 0.2, Finish::Paint),
        pipe([0.5, 0.29, 3.7], [0.5, 0.29, 4.03], 0.055),
        slab(Part::Wing, &[(3.34, 1.36), (3.44, 1.38), (3.64, 1.355), (3.65, 1.33), (3.5, 1.325)], (-0.56, 0.56), Finish::Black),
    ],
    inside: ZINNIA_INSIDE,
    ..Blueprint::PLAIN
};

/// After the Honda Civic Type R of 2017: long and low, five doors, vents all
/// over, a tall wing and three exhausts in the middle.
#[rustfmt::skip]
const HORNBILL: Blueprint = Blueprint {
    long: 4.557,
    wide: 1.877,
    high: 1.434,
    axles: [0.9, 3.6],
    wheel: [0.335, 0.245],
    tuck: 0.015,
    ride: 0.185,
    deck: &[(0.0, 0.68), (0.06, 0.74), (0.4, 0.85), (1.2, 0.98), (2.6, 1.01), (4.3, 1.08), (4.557, 1.03)],
    haunch: &[(0.0, -0.03), (0.5, 0.0), (0.9, 0.01), (1.4, 0.0), (3.0, -0.02), (3.6, -0.04), (4.15, 0.0), (4.557, -0.02)],
    crown: 0.03,
    plan: &[(0.0, 0.76), (0.4, 0.88), (0.9, 0.915), (1.45, 0.88), (3.0, 0.88), (3.6, 0.925), (4.0, 0.91), (4.557, 0.79)],
    section: &[(0.0, 0.05), (0.2, 0.02), (0.4, 0.025), (0.7, 0.0), (0.88, 0.01), (1.0, 0.07)],
    nose: &[(0.18, 0.04), (0.3, 0.0), (0.5, 0.0), (0.74, 0.09)],
    tail: &[(0.18, 0.14), (0.4, 0.02), (0.6, 0.0), (0.8, 0.05), (1.06, 0.08)],
    corners: [0.24, 0.18],
    arch: 0.385,
    flare: [0.02, 0.02],
    screens: [1.28, 4.3],
    roof: &[(2.12, 1.385), (2.45, 1.427), (2.8, 1.434), (3.2, 1.41), (3.85, 1.31)],
    roof_plan: &[(2.0, 0.61), (2.8, 0.6), (3.85, 0.55)],
    waist: &[(1.2, 0.81), (3.0, 0.8), (3.7, 0.75), (4.3, 0.68)],
    panes: &[
        [(1.66, 1.045), (2.5, 1.05), (2.5, 1.355), (2.2, 1.345)],
        [(2.56, 1.05), (3.3, 1.08), (3.24, 1.33), (2.56, 1.36)],
        [(3.36, 1.085), (3.86, 1.16), (3.66, 1.28), (3.3, 1.33)],
    ],
    frames: [0.05, 0.06],
    doors: &[1.42, 2.53, 3.33],
    rims: Rims::Spokes(10),
    paint: [0.04, 0.24, 0.62],
    accent: [0.7, 0.03, 0.03],
    lamps: (0.66, 0.68),
    details: &[
        // A black band with a lamp at each end.
        plate(Part::FrontBumper, View::Front, &[(-0.5, 0.6), (0.5, 0.6), (0.52, 0.69), (-0.52, 0.69)], 0.012, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(-0.06, 0.62), (0.06, 0.62), (0.06, 0.67), (-0.06, 0.67)], 0.022, Finish::Accent),
        plate(Part::FrontBumper, View::Front, &[(0.45, 0.61), (0.72, 0.625), (0.83, 0.67), (0.84, 0.755), (0.66, 0.735), (0.45, 0.69)], 0.014, Finish::Black),
        plate(Part::FrontBumper, View::Front, &[(0.47, 0.628), (0.72, 0.642), (0.815, 0.68), (0.825, 0.738), (0.66, 0.718), (0.47, 0.678)], 0.024, Finish::HeadLamp),
        // The wide intake, the angular ducts beside it, and the splitter with
        // its red edge.
        plate(Part::FrontBumper, View::Front, &[(-0.46, 0.27), (0.46, 0.27), (0.4, 0.5), (0.34, 0.54), (-0.34, 0.54), (-0.4, 0.5)], 0.012, Finish::Black),
        row(Part::FrontBumper, 3, [0.0, 0.055, 0.0], &slat(View::Front, &[(-0.36, 0.34), (0.36, 0.34), (0.36, 0.35), (-0.36, 0.35)], 0.02, Finish::Plain([0.13, 0.13, 0.135]))),
        plate(Part::FrontBumper, View::Front, &[(-0.25, 0.39), (0.25, 0.39), (0.25, 0.49), (-0.25, 0.49)], 0.028, NUMBER_PLATE),
        plate(Part::FrontBumper, View::Front, &[(0.52, 0.28), (0.8, 0.3), (0.84, 0.42), (0.82, 0.55), (0.64, 0.5), (0.48, 0.36)], 0.014, Finish::Black),
        lamp(Part::FrontBumper, View::Front, (0.66, 0.39), 0.035, 0.02, Finish::HeadLamp, Finish::Black),
        slab(Part::FrontBumper, &[(-0.05, 0.155), (0.28, 0.155), (0.28, 0.18), (-0.05, 0.18)], (-0.74, 0.74), Finish::Black),
        slab(Part::FrontBumper, &[(-0.058, 0.155), (-0.05, 0.155), (-0.05, 0.184), (-0.058, 0.184)], (-0.74, 0.74), Finish::Accent),
        // The scoop in the bonnet.
        slab(Part::Bonnet, &[(0.55, 0.88), (0.56, 0.945), (0.86, 0.955), (0.86, 0.93)], (-0.19, 0.19), Finish::Paint),
        plate(Part::Bonnet, View::Top, &[(-0.17, 0.46), (0.17, 0.46), (0.19, 0.56), (-0.19, 0.56)], 0.012, Finish::Black),
        slab(Part::Bonnet, &[(0.542, 0.9), (0.548, 0.938), (0.56, 0.938), (0.56, 0.9)], (-0.17, 0.17), Finish::Black),
        // Vents behind the front wheels, sills with a red line.
        plate(Part::Shell, View::Side, &[(1.32, 0.38), (1.42, 0.38), (1.42, 0.66), (1.36, 0.66)], 0.008, Finish::Black),
        slab(Part::Shell, &[(1.3, 0.15), (3.2, 0.15), (3.2, 0.24), (1.3, 0.24)], (0.76, 0.905), Finish::Black),
        slab(Part::Shell, &[(1.3, 0.14), (3.2, 0.14), (3.2, 0.152), (1.3, 0.152)], (0.76, 0.915), Finish::Accent),
        // Black posts between the windows.
        plate(Part::Shell, View::Side, &[(2.505, 1.05), (2.555, 1.05), (2.555, 1.358), (2.505, 1.355)], 0.006, Finish::Black),
        plate(Part::Shell, View::Side, &[(3.305, 1.08), (3.355, 1.085), (3.295, 1.325), (3.245, 1.33)], 0.006, Finish::Black),
        // Fins on the roof.
        row(Part::Shell, 5, [0.2, 0.0, 0.0], &Detail::Block { at: [-0.4, 1.34, 3.78], size: [0.012, 0.045, 0.12], tip: 0.0, finish: Finish::Black }),
        // The tail: hooked lamps, black vents, and three exhausts.
        plate(Part::Shell, View::Rear, &[(-0.5, 0.93), (0.5, 0.93), (0.5, 0.97), (-0.5, 0.97)], 0.012, Finish::Black),
        plate(Part::Shell, View::Rear, &[(0.48, 0.93), (0.72, 0.92), (0.72, 0.8), (0.5, 0.78), (0.5, 0.73), (0.82, 0.74), (0.84, 0.99), (0.48, 1.0)], 0.022, Finish::TailLamp),
        plate(Part::Shell, View::Rear, &[(-0.27, 0.68), (0.27, 0.68), (0.27, 0.8), (-0.27, 0.8)], 0.012, NUMBER_PLATE),
        plate(Part::RearBumper, View::Rear, &[(0.56, 0.44), (0.82, 0.46), (0.84, 0.62), (0.74, 0.62), (0.52, 0.5)], 0.014, Finish::Black),
        plate(Part::RearBumper, View::Rear, &[(-0.68, 0.2), (0.68, 0.2), (0.76, 0.36), (0.3, 0.38), (0.24, 0.44), (-0.24, 0.44), (-0.3, 0.38), (-0.76, 0.36)], 0.016, Finish::Black),
        row(Part::RearBumper, 4, [0.24, 0.0, 0.0], &Detail::Block { at: [-0.36, 0.23, 4.5], size: [0.012, 0.09, 0.2], tip: 0.0, finish: Finish::Black }),
        pipe([0.13, 0.33, 4.3], [0.13, 0.33, 4.6], 0.05),
        pipe([0.0, 0.33, 4.3], [0.0, 0.33, 4.61], 0.036),
        // The wing on its end plates.
        slab(Part::Wing, &[(4.34, 1.31), (4.4, 1.335), (4.62, 1.36), (4.62, 1.34), (4.44, 1.305)], (-0.72, 0.72), Finish::Paint),
        slab(Part::Wing, &[(4.2, 1.07), (4.32, 1.33), (4.63, 1.385), (4.64, 1.33), (4.5, 1.27), (4.44, 1.04)], (0.72, 0.745), Finish::Black),
    ],
    inside: HORNBILL_INSIDE,
    ..Blueprint::PLAIN
};

/// One shelf from door to door, the dials in the middle of it with a row of
/// switches below, and a big thin wheel.
#[rustfmt::skip]
const PIP_INSIDE: Inside = Inside {
    cowl: Cowl::Central,
    dials: (0.06, 0.13),
    helm: Helm { radius: 0.2, thick: 0.011, rim: [0.05, 0.05, 0.055], spokes: &[90.0, -90.0], spoke: 0.018, hub: 0.035, square: false },
    seats: Seats::Low,
    lever: Lever::Long,
    dash: [0.09, 0.09, 0.095],
    band: [0.3, 0.32, 0.3],
    lining: [0.68, 0.67, 0.62],
    seat: [0.4, 0.42, 0.39],
    leather: true,
    bright: [0.75, 0.75, 0.72],
    thin: true,
    tunnel: 0.08,
    inlays: &[
        Inlay::Knobs((0.0, 0.2), 5, 0.04),
        Inlay::RoundVent((0.6, 0.12), 0.032),
        Inlay::RoundVent((-0.6, 0.12), 0.032),
    ],
};

/// A square box of dials on a plain shelf, and seats in brown cloth.
#[rustfmt::skip]
const BRAMBLE_INSIDE: Inside = Inside {
    cowl: Cowl::Box,
    dials: (0.05, 0.125),
    helm: Helm { radius: 0.19, thick: 0.013, rim: [0.06, 0.06, 0.065], spokes: &[105.0, -105.0], spoke: 0.034, hub: 0.045, square: true },
    seats: Seats::Low,
    lever: Lever::Long,
    dash: [0.13, 0.12, 0.115],
    band: [0.17, 0.155, 0.14],
    lining: [0.66, 0.62, 0.53],
    seat: [0.4, 0.2, 0.085],
    leather: false,
    bright: [0.5, 0.48, 0.44],
    thin: true,
    tunnel: 0.05,
    inlays: &[
        Inlay::Vent((0.05, 0.12), (0.18, 0.035)),
        Inlay::Plate((0.05, 0.18), (0.18, 0.05), [0.05, 0.05, 0.055]),
        Inlay::Vent((0.59, 0.12), (0.1, 0.035)),
    ],
};

/// Black and square, with checked seats and a white ball on the gear lever.
#[rustfmt::skip]
const WICKET_INSIDE: Inside = Inside {
    cowl: Cowl::Box,
    dials: (0.054, 0.13),
    helm: Helm { radius: 0.18, thick: 0.015, rim: [0.045, 0.045, 0.05], spokes: &[180.0, 90.0, -90.0], spoke: 0.04, hub: 0.052, square: false },
    seats: Seats::High,
    lever: Lever::Long,
    dash: [0.1, 0.1, 0.105],
    band: [0.07, 0.07, 0.075],
    lining: [0.11, 0.11, 0.115],
    seat: [0.36, 0.09, 0.08],
    leather: false,
    bright: [0.85, 0.85, 0.82],
    thin: false,
    tunnel: 0.12,
    inlays: &[
        Inlay::Vent((-0.02, 0.115), (0.07, 0.045)),
        Inlay::Vent((0.07, 0.115), (0.07, 0.045)),
        Inlay::Vent((0.6, 0.115), (0.09, 0.045)),
        Inlay::Plate((0.03, 0.18), (0.18, 0.05), [0.03, 0.03, 0.035]),
        Inlay::Plate((0.36, 0.185), (0.36, 0.075), [0.14, 0.14, 0.145]),
        Inlay::Knobs((0.03, 0.225), 3, 0.05),
    ],
};

/// Bare painted metal, an ivory wheel and red seats.
#[rustfmt::skip]
const TANSY_INSIDE: Inside = Inside {
    cowl: Cowl::Arch,
    dials: (0.045, 0.1),
    helm: Helm { radius: 0.19, thick: 0.01, rim: [0.78, 0.74, 0.62], spokes: &[90.0, -90.0], spoke: 0.02, hub: 0.036, square: false },
    seats: Seats::Low,
    lever: Lever::Long,
    dash: [0.4, 0.62, 0.68],
    band: [0.4, 0.62, 0.68],
    lining: [0.78, 0.76, 0.68],
    seat: [0.45, 0.06, 0.045],
    leather: true,
    bright: [0.8, 0.78, 0.7],
    thin: true,
    tunnel: 0.1,
    inlays: &[
        Inlay::Knobs((0.0, 0.13), 4, 0.05),
        Inlay::Plate((0.0, 0.18), (0.1, 0.03), [0.75, 0.75, 0.73]),
    ],
};

/// Displays from door to door over a board of pale wood, and grey cloth as on
/// a sofa. It has buttons instead of a gear lever.
#[rustfmt::skip]
const JOLT_INSIDE: Inside = Inside {
    cowl: Cowl::Flush,
    dials: (0.045, 0.12),
    helm: Helm { radius: 0.178, thick: 0.017, rim: [0.1, 0.1, 0.11], spokes: &[100.0, -100.0], spoke: 0.05, hub: 0.058, square: true },
    seats: Seats::High,
    lever: Lever::None,
    dash: [0.13, 0.13, 0.14],
    band: [0.05, 0.05, 0.055],
    lining: [0.6, 0.6, 0.58],
    seat: [0.42, 0.42, 0.43],
    leather: false,
    bright: [0.5, 0.32, 0.18],
    thin: false,
    tunnel: 0.1,
    inlays: &[
        Inlay::Screen((0.02, 0.125), (0.27, 0.075), [0.1, 0.3, 0.45]),
        Inlay::Screen((0.33, 0.125), (0.27, 0.075), [0.12, 0.34, 0.3]),
        Inlay::Screen((0.58, 0.125), (0.11, 0.07), [0.25, 0.35, 0.4]),
        Inlay::Plate((0.24, 0.21), (0.78, 0.045), [0.42, 0.29, 0.17]),
    ],
};

/// Red and blue all over, and a long angular box of dials.
#[rustfmt::skip]
const THIMBLE_INSIDE: Inside = Inside {
    cowl: Cowl::Wide,
    dials: (0.05, 0.12),
    helm: Helm { radius: 0.178, thick: 0.016, rim: [0.05, 0.05, 0.055], spokes: &[115.0, -65.0], spoke: 0.045, hub: 0.05, square: true },
    seats: Seats::High,
    lever: Lever::Short,
    dash: [0.5, 0.05, 0.04],
    band: [0.05, 0.13, 0.4],
    lining: [0.45, 0.45, 0.46],
    seat: [0.05, 0.14, 0.44],
    leather: false,
    bright: [0.7, 0.08, 0.05],
    thin: false,
    tunnel: 0.16,
    inlays: &[
        Inlay::Dial((0.0, 0.13), 0.03),
        Inlay::Dial((0.075, 0.13), 0.03),
        Inlay::Knobs((0.04, 0.2), 4, 0.045),
        Inlay::Plate((0.4, 0.16), (0.32, 0.09), [0.4, 0.04, 0.035]),
    ],
};

/// Dark grey with a square box of dials, and red wherever there is a seam.
#[rustfmt::skip]
const MARTEN_INSIDE: Inside = Inside {
    cowl: Cowl::Box,
    dials: (0.052, 0.125),
    helm: Helm { radius: 0.178, thick: 0.018, rim: [0.05, 0.05, 0.055], spokes: &[180.0, 80.0, -80.0], spoke: 0.045, hub: 0.05, square: false },
    seats: Seats::High,
    lever: Lever::Long,
    dash: [0.14, 0.14, 0.15],
    band: [0.09, 0.09, 0.095],
    lining: [0.52, 0.52, 0.51],
    seat: [0.17, 0.17, 0.18],
    leather: true,
    bright: [0.68, 0.05, 0.04],
    thin: false,
    tunnel: 0.14,
    inlays: &[
        Inlay::Vent((0.03, 0.11), (0.17, 0.04)),
        Inlay::Vent((0.6, 0.11), (0.09, 0.04)),
        Inlay::Plate((0.03, 0.17), (0.18, 0.05), [0.03, 0.03, 0.035]),
        Inlay::Knobs((0.03, 0.22), 4, 0.04),
        Inlay::Plate((0.37, 0.19), (0.34, 0.07), [0.17, 0.17, 0.18]),
        Inlay::Plate((0.37, 0.145), (0.34, 0.008), [0.68, 0.05, 0.04]),
    ],
};

/// Black, two deep round dials, a display high in the middle and three knobs
/// for the air.
#[rustfmt::skip]
const ZINNIA_INSIDE: Inside = Inside {
    cowl: Cowl::Twin,
    dials: (0.056, 0.135),
    helm: Helm { radius: 0.178, thick: 0.019, rim: [0.045, 0.045, 0.05], spokes: &[180.0, 85.0, -85.0], spoke: 0.042, hub: 0.05, square: false },
    seats: Seats::High,
    lever: Lever::Short,
    dash: [0.085, 0.085, 0.09],
    band: [0.05, 0.05, 0.055],
    lining: [0.12, 0.12, 0.125],
    seat: [0.11, 0.11, 0.12],
    leather: true,
    bright: [0.65, 0.06, 0.05],
    thin: false,
    tunnel: 0.24,
    inlays: &[
        Inlay::Screen((0.03, 0.115), (0.2, 0.07), [0.12, 0.2, 0.34]),
        Inlay::RoundVent((0.59, 0.12), 0.034),
        Inlay::Vent((0.03, 0.175), (0.2, 0.025)),
        Inlay::Knobs((0.03, 0.22), 3, 0.06),
        Inlay::Plate((0.35, 0.165), (0.32, 0.01), [0.45, 0.45, 0.47]),
    ],
};

/// Black with a red band, red racing seats and a bare metal knob.
#[rustfmt::skip]
const HORNBILL_INSIDE: Inside = Inside {
    cowl: Cowl::Arch,
    dials: (0.055, 0.135),
    helm: Helm { radius: 0.178, thick: 0.019, rim: [0.32, 0.03, 0.03], spokes: &[180.0, 85.0, -85.0], spoke: 0.045, hub: 0.055, square: true },
    seats: Seats::Shell,
    lever: Lever::Short,
    dash: [0.09, 0.09, 0.095],
    band: [0.42, 0.03, 0.03],
    lining: [0.12, 0.12, 0.125],
    seat: [0.55, 0.035, 0.035],
    leather: false,
    bright: [0.72, 0.72, 0.74],
    thin: false,
    tunnel: 0.26,
    inlays: &[
        Inlay::Screen((0.03, 0.13), (0.2, 0.085), [0.1, 0.2, 0.36]),
        Inlay::Vent((0.59, 0.12), (0.1, 0.04)),
        Inlay::Knobs((0.03, 0.21), 3, 0.06),
        Inlay::Plate((0.36, 0.175), (0.32, 0.03), [0.12, 0.12, 0.125]),
    ],
};
