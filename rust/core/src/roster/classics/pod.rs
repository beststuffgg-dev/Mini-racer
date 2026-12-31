//! A driverless pod as they carry people from an airport's car park to the
//! terminal. The same at both ends: four seats, a door on each side, large dark
//! windows on the corners and a purple that fades to white.

use super::*;

const PURPLE: [f32; 3] = [0.13, 0.02, 0.36];
const DARK: Finish = Finish::Plain([0.02, 0.018, 0.028]);

/// The whole body between two heights.
macro_rules! band {
    ($low:expr, $high:expr, $colour:expr) => {
        Decal {
            view: View::Side,
            outline: &[(-0.1, $low), (3.8, $low), (3.8, $high), (-0.1, $high)],
            colour: $colour,
        }
    };
}

#[rustfmt::skip]
const FADE: &[Decal] = &[
    band!(0.0, 0.42, PURPLE),
    band!(0.420, 0.459, [0.132, 0.022, 0.361]),
    band!(0.459, 0.498, [0.144, 0.036, 0.37]),
    band!(0.498, 0.537, [0.168, 0.064, 0.387]),
    band!(0.537, 0.576, [0.202, 0.102, 0.411]),
    band!(0.576, 0.614, [0.244, 0.15, 0.441]),
    band!(0.614, 0.653, [0.293, 0.205, 0.476]),
    band!(0.653, 0.692, [0.347, 0.267, 0.514]),
    band!(0.692, 0.731, [0.405, 0.332, 0.556]),
    band!(0.731, 0.770, [0.465, 0.4, 0.598]),
    band!(0.770, 0.809, [0.525, 0.47, 0.642]),
    band!(0.809, 0.848, [0.585, 0.538, 0.684]),
    band!(0.848, 0.887, [0.643, 0.603, 0.726]),
    band!(0.887, 0.926, [0.697, 0.665, 0.764]),
    band!(0.926, 0.964, [0.746, 0.72, 0.799]),
    band!(0.964, 1.003, [0.788, 0.768, 0.829]),
    band!(1.003, 1.042, [0.822, 0.806, 0.853]),
    band!(1.042, 1.081, [0.846, 0.834, 0.87]),
    band!(1.081, 1.120, [0.858, 0.848, 0.879]),
];

#[rustfmt::skip]
pub(super) const POD: Blueprint = Blueprint {
    long: 3.7, wide: 1.5, high: 1.82,
    axles: [0.72, 2.98],
    wheel: [0.25, 0.17],
    tuck: 0.14, ride: 0.17,
    deck: &[(0.0, 0.76), (0.4, 0.8), (3.3, 0.8), (3.7, 0.76)],
    crown: 0.0,
    plan: &[(0.0, 0.5), (0.12, 0.6), (0.35, 0.69), (0.8, 0.74), (2.9, 0.74), (3.35, 0.69), (3.58, 0.6), (3.7, 0.5)],
    section: &[(0.0, 0.03), (0.3, 0.0), (0.7, 0.01), (1.0, 0.03)],
    nose: &[(0.17, 0.08), (0.3, 0.0), (0.42, 0.02), (0.8, 0.1)],
    tail: &[(0.17, 0.08), (0.3, 0.0), (0.42, 0.02), (0.8, 0.1)],
    corners: [0.14, 0.14],
    arch: 0.28, flare: [0.0, 0.0],
    screens: [0.12, 3.58],
    roof: &[(0.56, 1.54), (0.74, 1.66), (1.0, 1.76), (1.4, 1.81), (1.85, 1.82), (2.3, 1.81), (2.7, 1.76), (2.96, 1.66), (3.14, 1.54)],
    roof_plan: &[(0.56, 0.52), (1.0, 0.56), (1.4, 0.59), (2.3, 0.59), (2.7, 0.56), (3.14, 0.52)],
    waist: &[(0.12, 0.56), (0.5, 0.67), (1.0, 0.715), (2.7, 0.715), (3.2, 0.67), (3.58, 0.56)],
    panes: &[
        [(0.24, 0.82), (0.98, 0.82), (1.0, 1.52), (0.62, 1.5)],
        [(1.3, 0.82), (2.4, 0.82), (2.36, 1.72), (1.34, 1.72)],
        [(2.72, 0.82), (3.46, 0.82), (3.08, 1.5), (2.7, 1.52)],
    ],
    frames: [0.035, 0.035],
    doors: &[1.28, 2.42],
    mirrors: false,
    rims: Rims::Steel,
    paint: [0.86, 0.85, 0.88], accent: PURPLE,
    lamps: (0.42, 0.62),
    details: &[
        (Part::FrontBumper, Detail::Bumper { view: View::Front, profile: &[(0.18, 0.0), (0.22, 0.04), (0.42, 0.05), (0.46, 0.005)], wrap: 0.5, finish: Finish::Plain(PURPLE) }),
        (Part::FrontBumper, Detail::Bumper { view: View::Front, profile: &[(0.27, 0.052), (0.285, 0.058), (0.3, 0.052)], wrap: 0.45, finish: Finish::Chrome }),
        (Part::RearBumper, Detail::Bumper { view: View::Rear, profile: &[(0.18, 0.0), (0.22, 0.04), (0.42, 0.05), (0.46, 0.005)], wrap: 0.5, finish: Finish::Plain(PURPLE) }),
        (Part::RearBumper, Detail::Bumper { view: View::Rear, profile: &[(0.27, 0.052), (0.285, 0.058), (0.3, 0.052)], wrap: 0.45, finish: Finish::Chrome }),
        // The fade goes on round the ends.
        (Part::Shell, Detail::Plate { view: View::Front, outline: &[(-0.5, 0.44), (0.5, 0.44), (0.5, 0.52), (-0.5, 0.52)], raise: 0.006, finish: Finish::Plain([0.145, 0.037, 0.371]) }),
        (Part::Shell, Detail::Plate { view: View::Front, outline: &[(-0.5, 0.52), (0.5, 0.52), (0.5, 0.6), (-0.5, 0.6)], raise: 0.006, finish: Finish::Plain([0.206, 0.106, 0.414]) }),
        (Part::Shell, Detail::Plate { view: View::Front, outline: &[(-0.5, 0.6), (0.5, 0.6), (0.5, 0.68), (-0.5, 0.68)], raise: 0.006, finish: Finish::Plain([0.301, 0.214, 0.482]) }),
        (Part::Shell, Detail::Plate { view: View::Front, outline: &[(-0.5, 0.68), (0.5, 0.68), (0.5, 0.765), (-0.5, 0.765)], raise: 0.006, finish: Finish::Plain([0.421, 0.351, 0.567]) }),
        (Part::Shell, Detail::Plate { view: View::Rear, outline: &[(-0.5, 0.44), (0.5, 0.44), (0.5, 0.52), (-0.5, 0.52)], raise: 0.006, finish: Finish::Plain([0.145, 0.037, 0.371]) }),
        (Part::Shell, Detail::Plate { view: View::Rear, outline: &[(-0.5, 0.52), (0.5, 0.52), (0.5, 0.6), (-0.5, 0.6)], raise: 0.006, finish: Finish::Plain([0.206, 0.106, 0.414]) }),
        (Part::Shell, Detail::Plate { view: View::Rear, outline: &[(-0.5, 0.6), (0.5, 0.6), (0.5, 0.68), (-0.5, 0.68)], raise: 0.006, finish: Finish::Plain([0.301, 0.214, 0.482]) }),
        (Part::Shell, Detail::Plate { view: View::Rear, outline: &[(-0.5, 0.68), (0.5, 0.68), (0.5, 0.765), (-0.5, 0.765)], raise: 0.006, finish: Finish::Plain([0.421, 0.351, 0.567]) }),
        // The windows on the corners reach down past the lamps.
        (Part::Shell, Detail::Plate { view: View::Front, outline: &[(0.3, 0.52), (0.44, 0.5), (0.58, 0.58), (0.6, 0.76), (0.24, 0.76)], raise: 0.012, finish: DARK }),
        (Part::Shell, Detail::Round { view: View::Front, at: (0.43, 0.585), radius: 0.052, raise: 0.03, turned: 0.4, finish: Finish::HeadLamp, rim: Finish::Black }),
        (Part::Shell, Detail::Round { view: View::Front, at: (0.43, 0.695), radius: 0.04, raise: 0.03, turned: 0.4, finish: Finish::Plain([0.85, 0.36, 0.04]), rim: Finish::Black }),
        (Part::Shell, Detail::Plate { view: View::Rear, outline: &[(0.3, 0.52), (0.44, 0.5), (0.58, 0.58), (0.6, 0.76), (0.24, 0.76)], raise: 0.012, finish: DARK }),
        (Part::Shell, Detail::Round { view: View::Rear, at: (0.43, 0.585), radius: 0.052, raise: 0.03, turned: 0.4, finish: Finish::TailLamp, rim: Finish::Black }),
        (Part::Shell, Detail::Round { view: View::Rear, at: (0.43, 0.695), radius: 0.04, raise: 0.03, turned: 0.4, finish: Finish::Plain([0.85, 0.36, 0.04]), rim: Finish::Black }),
        // The painted middle between them, over the glass.
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.76, 0.088], [0.19, 0.76, 0.088], [0.19, 0.84, 0.135], [-0.19, 0.84, 0.135]], finish: Finish::Plain([0.542, 0.488, 0.653]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.84, 0.135], [0.19, 0.84, 0.135], [0.19, 0.92, 0.181], [-0.19, 0.92, 0.181]], finish: Finish::Plain([0.661, 0.624, 0.739]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.92, 0.181], [0.19, 0.92, 0.181], [0.19, 1.0, 0.227], [-0.19, 1.0, 0.227]], finish: Finish::Plain([0.763, 0.74, 0.811]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 1.0, 0.227], [0.19, 1.0, 0.227], [0.19, 1.08, 0.274], [-0.19, 1.08, 0.274]], finish: Finish::Plain([0.834, 0.82, 0.861]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 1.08, 0.274], [0.19, 1.08, 0.274], [0.19, 1.56, 0.552], [-0.19, 1.56, 0.552]], finish: Finish::Paint }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.76, 3.612], [0.19, 0.76, 3.612], [0.19, 0.84, 3.565], [-0.19, 0.84, 3.565]], finish: Finish::Plain([0.542, 0.488, 0.653]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.84, 3.565], [0.19, 0.84, 3.565], [0.19, 0.92, 3.519], [-0.19, 0.92, 3.519]], finish: Finish::Plain([0.661, 0.624, 0.739]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 0.92, 3.519], [0.19, 0.92, 3.519], [0.19, 1.0, 3.473], [-0.19, 1.0, 3.473]], finish: Finish::Plain([0.763, 0.74, 0.811]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 1.0, 3.473], [0.19, 1.0, 3.473], [0.19, 1.08, 3.426], [-0.19, 1.08, 3.426]], finish: Finish::Plain([0.834, 0.82, 0.861]) }),
        (Part::Shell, Detail::Film { corners: [[-0.19, 1.08, 3.426], [0.19, 1.08, 3.426], [0.19, 1.56, 3.148], [-0.19, 1.56, 3.148]], finish: Finish::Paint }),
        // The lower half of the glass doors, and the gap between their halves.
        (Part::Shell, Detail::Plate { view: View::Side, outline: &[(1.32, 0.4), (2.38, 0.4), (2.39, 0.8), (1.31, 0.8)], raise: 0.008, finish: DARK }),
        (Part::Shell, Detail::Plate { view: View::Side, outline: &[(0.98, 0.33), (2.72, 0.33), (2.72, 0.345), (0.98, 0.345)], raise: 0.01, finish: Finish::Chrome }),
        // Skirts hide the wheels.
        (Part::Shell, Detail::Slab { outline: &[(0.38, 0.15), (0.38, 0.44), (1.06, 0.44), (1.06, 0.15)], across: (0.715, 0.748), finish: Finish::Plain([0.13, 0.02, 0.36]) }),
        (Part::Shell, Detail::Slab { outline: &[(0.38, 0.44), (0.38, 0.5), (1.06, 0.5), (1.06, 0.44)], across: (0.715, 0.748), finish: Finish::Plain([0.141, 0.032, 0.368]) }),
        (Part::Shell, Detail::Slab { outline: &[(0.38, 0.5), (0.38, 0.57), (1.06, 0.57), (1.06, 0.5)], across: (0.715, 0.748), finish: Finish::Plain([0.183, 0.08, 0.397]) }),
        (Part::Shell, Detail::Slab { outline: &[(2.64, 0.15), (2.64, 0.44), (3.32, 0.44), (3.32, 0.15)], across: (0.715, 0.748), finish: Finish::Plain([0.13, 0.02, 0.36]) }),
        (Part::Shell, Detail::Slab { outline: &[(2.64, 0.44), (2.64, 0.5), (3.32, 0.5), (3.32, 0.44)], across: (0.715, 0.748), finish: Finish::Plain([0.141, 0.032, 0.368]) }),
        (Part::Shell, Detail::Slab { outline: &[(2.64, 0.5), (2.64, 0.57), (3.32, 0.57), (3.32, 0.5)], across: (0.715, 0.748), finish: Finish::Plain([0.183, 0.08, 0.397]) }),
        // Aerials.
        (Part::Shell, Detail::Drum { from: [0.0, 1.8, 1.5], to: [0.0, 1.87, 1.5], radius: 0.045, finish: Finish::Plain([0.8, 0.8, 0.82]) }),
        (Part::Shell, Detail::Drum { from: [0.0, 1.8, 2.2], to: [0.0, 1.87, 2.2], radius: 0.045, finish: Finish::Plain([0.8, 0.8, 0.82]) }),
    ],
    decals: FADE,
    // A bright lounge. The game's driver gets a small wheel and a screen.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.045, 0.11),
        helm: Helm { radius: 0.16, thick: 0.014, rim: [0.16, 0.15, 0.2], spokes: &[90.0, -90.0], spoke: 0.045, hub: 0.045, square: true },
        seats: Seats::High,
        lever: Lever::None,
        dash: [0.52, 0.52, 0.55], band: [0.2, 0.05, 0.42], lining: [0.72, 0.72, 0.74],
        seat: [0.2, 0.1, 0.38],
        bright: [0.7, 0.7, 0.74],
        tunnel: 0.0,
        inlays: &[Inlay::Screen((0.05, 0.165), (0.26, 0.12), [0.1, 0.2, 0.42])],
        ..Inside::PLAIN
    },
    ..Blueprint::PLAIN
};
