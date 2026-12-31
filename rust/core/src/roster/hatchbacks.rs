//! Hatchbacks: light, and pulled along by their front wheels.

use super::*;

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    // After the Lancia Delta HF Integrale.
    Car {
        id: "hatch", name: "Rally hatch", class: Class::Hatchback,
        make: Make::Tuned(&RALLY_HATCH, CarSpec::rally_hatch, EngineVoice::FOUR),
    },
    car("pip", "Pip", Class::Hatchback,
        Look { long: 3.2, wide: 1.52, high: 1.4, overhang: 0.55, wheelbase: 2.15, wheel: 0.27, tread: 0.08, nose: 0.76, screen: [0.24, 0.39, 0.86, 0.97], paint: MINT, accent: WHITE,
            style: Style { head: HeadLamps::Round, grille: Grille::Chrome, chrome: true, rims: Rims::Steel, stripes: Stripes::Top, ..Style::PLAIN }, ..HATCH },
        Drive { mass: 720.0, horsepower: 105.0, redline: 7000.0, pull: Pull::High, grip: 1.38, brakes: 13.6, drag: 0.56, top: 180.0, ..HATCH_DRIVE }),
    car("bramble", "Bramble", Class::Hatchback,
        Look { long: 3.7, high: 1.5, paint: PURPLE, accent: PINK, doors: &[-0.02, 0.78], screen: [0.23, 0.41, 0.88, 0.97], nose: 0.8, cowl: 1.0, tail: 1.03,
            style: Style { grille: Grille::Closed, rims: Rims::Spokes(10), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1020.0, horsepower: 138.0, top: 200.0, ..HATCH_DRIVE }),
    car("wicket", "Wicket GTi", Class::Hatchback,
        Look { long: 3.85, high: 1.38, paint: RED, accent: BLACK, screen: [0.3, 0.44, 0.83, 0.97], roof: 0.74,
            style: Style { head: HeadLamps::Twin, stripes: Stripes::Sills, wing: Wing::Lip, rims: Rims::Spokes(4), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 960.0, horsepower: 172.0, redline: 7200.0, pull: Pull::High, grip: 1.43, ..HATCH_DRIVE }),
    car("tansy", "Tansy", Class::Hatchback,
        Look { long: 4.15, wide: 1.74, paint: YELLOW, accent: GREY, doors: &[-0.04, 0.8], screen: [0.27, 0.42, 0.82, 0.97],
            style: Style { tail: TailLamps::Bar, head: HeadLamps::Slim, ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1210.0, horsepower: 190.0, pull: Pull::Low, grip: 1.41, top: 225.0, ..HATCH_DRIVE }),
    car("jolt", "Jolt", Class::Hatchback,
        Look { long: 3.55, wide: 1.72, high: 1.46, paint: LIME, accent: BLACK, overhang: 0.62, wheelbase: 2.45, wheel: 0.32, flare: 0.05, screen: [0.2, 0.42, 0.85, 0.97],
            style: Style { grille: Grille::Closed, head: HeadLamps::Slim, tail: TailLamps::Bar, stripes: Stripes::TwoTone, rims: Rims::Spokes(5), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1140.0, horsepower: 205.0, redline: 6400.0, pull: Pull::Low, front: 0.0, grip: 1.42, slip: 1.6, top: 205.0, ..HATCH_DRIVE }),
    car("thimble", "Thimble Turbo", Class::Hatchback,
        Look { long: 3.45, wide: 1.66, high: 1.36, paint: WHITE, accent: BLUE, overhang: 0.62, wheelbase: 2.35, flare: 0.06, tread: 0.11,
            style: Style { hood: Hood::Intake, stripes: Stripes::Sills, wing: Wing::Lip, rims: Rims::Spokes(6), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 870.0, horsepower: 188.0, redline: 6600.0, pull: Pull::Even, grip: 1.42, slip: 1.3, ..HATCH_DRIVE }),
    car("marten", "Marten S", Class::Hatchback,
        Look { long: 4.25, wide: 1.8, high: 1.4, paint: GREY, accent: ORANGE, wheel: 0.335, tread: 0.115, flare: 0.03, screen: [0.3, 0.45, 0.76, 0.95],
            style: Style { head: HeadLamps::Slim, hood: Hood::Vents, wing: Wing::Lip, rims: Rims::Spokes(5), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1280.0, horsepower: 280.0, grip: 1.49, downforce: 0.6, brakes: 15.2, stiff: 1.15, top: 245.0, ..HATCH_DRIVE }),
    car("zinnia", "Zinnia Quattuor", Class::Hatchback,
        Look { long: 4.2, wide: 1.79, paint: TEAL, accent: SILVER, wheel: 0.33, tread: 0.115, doors: &[-0.03, 0.8], screen: [0.28, 0.43, 0.86, 0.98],
            style: Style { head: HeadLamps::Twin, tail: TailLamps::Bar, wing: Wing::Rally, rims: Rims::Spokes(9), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1390.0, horsepower: 300.0, front: 0.5, grip: 1.47, downforce: 0.5, brakes: 15.0, top: 245.0, ..HATCH_DRIVE }),
    car("hornbill", "Hornbill R", Class::Hatchback,
        Look { long: 4.35, wide: 1.86, high: 1.4, paint: SKY, accent: RED, wheel: 0.34, tread: 0.12, flare: 0.05, screen: [0.29, 0.44, 0.78, 0.94],
            style: Style { hood: Hood::Intake, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(7), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1330.0, horsepower: 335.0, redline: 7400.0, pull: Pull::High, grip: 1.56, downforce: 1.1, brakes: 16.2, stiff: 1.3, travel: 0.2, top: 260.0, ..HATCH_DRIVE }),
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
