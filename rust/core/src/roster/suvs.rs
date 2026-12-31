//! SUVs: tall and heavy, and at home where the road ends.

use super::*;
use crate::blueprint::{Cowl, Helm, Inlay, Inside, Lever, Line, Seats};
use Finish::{Accent, Black, Chrome, Glass, HeadLamp, Paint, Plain, TailLamp};
use Part::{FrontBumper, RearBumper, Shell};
use View::{Front, Rear, Side, Top};

#[rustfmt::skip]
pub(super) const CARS: [Car; 10] = [
    built("boulder", "Boulder", Class::Suv, &BOULDER,
        Drive { mass: 2220.0, horsepower: 280.0, redline: 5200.0, front: 0.4, top: 190.0, travel: 0.34, voice: EngineVoice::SIX, ..SUV_DRIVE }),
    built("fellside", "Fellside", Class::Suv, &FELLSIDE,
        Drive { mass: 1700.0, horsepower: 200.0, redline: 5500.0, front: 0.4, grip: 1.3, travel: 0.36, stiff: 0.85, drag: 0.95, top: 175.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("moraine", "Moraine", Class::Suv, &MORAINE,
        Drive { mass: 1950.0, horsepower: 260.0, redline: 5500.0, front: 0.4, travel: 0.35, stiff: 0.85, top: 190.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("larch", "Larch", Class::Suv, &LARCH,
        Drive { mass: 1390.0, horsepower: 240.0, redline: 7000.0, front: 0.5, grip: 1.42, travel: 0.25, drag: 0.7, top: 215.0, voice: EngineVoice::FOUR, ..SUV_DRIVE }),
    built("cairn", "Cairn", Class::Suv, &CAIRN,
        Drive { mass: 1110.0, horsepower: 140.0, redline: 6500.0, pull: Pull::Even, front: 0.4, grip: 1.36, travel: 0.32, top: 165.0, voice: EngineVoice::FOUR, ..SUV_DRIVE }),
    built("packhorse", "Packhorse", Class::Suv, &PACKHORSE,
        Drive { mass: 2060.0, horsepower: 290.0, redline: 5000.0, front: 0.4, grip: 1.34, travel: 0.35, stiff: 0.85, drag: 1.0, top: 180.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("escarp", "Escarp Coupe", Class::Suv, &ESCARP,
        Drive { mass: 2280.0, horsepower: 555.0, redline: 6800.0, pull: Pull::Even, front: 0.4, grip: 1.5, downforce: 0.6, brakes: 15.4, travel: 0.25, stiff: 1.2, drag: 0.74, top: 260.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("grizzle", "Grizzle", Class::Suv, &GRIZZLE,
        Drive { mass: 3000.0, horsepower: 400.0, redline: 5000.0, front: 0.5, grip: 1.42, travel: 0.4, stiff: 0.95, drag: 1.0, top: 175.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("outfell", "Outfell RS", Class::Suv, &OUTFELL,
        Drive { mass: 2200.0, horsepower: 650.0, redline: 6800.0, pull: Pull::Even, front: 0.4, grip: 1.56, downforce: 0.9, brakes: 16.4, travel: 0.22, stiff: 1.35, drag: 0.74, top: 305.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    built("burr", "Burr", Class::Suv, &BURR,
        Drive { mass: 1480.0, horsepower: 210.0, redline: 5400.0, front: 0.4, grip: 1.4, travel: 0.38, drag: 0.95, top: 175.0, voice: EngineVoice::SIX, ..SUV_DRIVE }),
];

/// Orange indicators, and their plates.
const AMBER: Finish = Plain([0.8, 0.33, 0.03]);
const PLATE: Finish = Plain([0.8, 0.8, 0.76]);
/// Plastic that is lighter than black.
const DARK: Finish = Plain([0.09, 0.09, 0.095]);

// Short ways to write down the fittings.

/// A rectangle, from its lowest corner to its highest one.
const fn rect(a: f32, b: f32, c: f32, d: f32) -> [(f32, f32); 4] {
    [(a, b), (c, b), (c, d), (a, d)]
}

const fn plate(view: View, outline: Line, raise: f32, finish: Finish) -> Detail {
    Detail::Plate {
        view,
        outline,
        raise,
        finish,
    }
}

/// A round lamp that faces straight ahead or back.
const fn lamp(view: View, at: (f32, f32), radius: f32, raise: f32, finish: Finish) -> Detail {
    Detail::Round {
        view,
        at,
        radius,
        raise,
        turned: 0.0,
        finish,
        rim: Black,
    }
}

const fn slab(outline: Line, across: (f32, f32), finish: Finish) -> Detail {
    Detail::Slab {
        outline,
        across,
        finish,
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

const fn block(at: [f32; 3], size: [f32; 3], finish: Finish) -> Detail {
    Detail::Block {
        at,
        size,
        tip: 0.0,
        finish,
    }
}

const fn drum(from: [f32; 3], to: [f32; 3], radius: f32, finish: Finish) -> Detail {
    Detail::Drum {
        from,
        to,
        radius,
        finish,
    }
}

const fn tube(path: &'static [[f32; 3]], radius: f32, finish: Finish) -> Detail {
    Detail::Tube {
        path,
        radius,
        finish,
    }
}

const fn row(count: u8, step: [f32; 3], of: &'static Detail) -> Detail {
    Detail::Row { count, step, of }
}

/// A steering wheel, with a black rim.
const fn helm(radius: f32, thick: f32, spokes: &'static [f32], spoke: f32, hub: f32) -> Helm {
    Helm {
        radius,
        thick,
        rim: [0.07, 0.07, 0.075],
        spokes,
        spoke,
        hub,
        square: true,
    }
}

const fn paint(view: View, outline: Line, colour: [f32; 3]) -> Decal {
    Decal {
        view,
        outline,
        colour,
    }
}

/// After the Toyota Land Cruiser 80.
#[rustfmt::skip]
const BOULDER: Blueprint = Blueprint {
    long: 4.8,
    wide: 1.93,
    high: 1.87,
    axles: [0.84, 3.69],
    wheel: [0.395, 0.27],
    tuck: 0.02,
    ride: 0.5,
    deck: &[(0.0, 1.05), (0.08, 1.09), (0.6, 1.14), (1.45, 1.19), (4.72, 1.18), (4.8, 1.14)],
    crown: 0.02,
    plan: &[(0.0, 0.85), (0.45, 0.89), (1.4, 0.9), (4.2, 0.9), (4.8, 0.87)],
    section: &[(0.0, 0.05), (0.15, 0.01), (0.45, 0.0), (0.72, 0.005), (0.9, 0.03), (1.0, 0.075)],
    nose: &[(0.5, 0.05), (0.7, 0.0), (1.0, 0.02), (1.1, 0.06)],
    tail: &[(0.5, 0.06), (0.7, 0.0), (1.0, 0.0), (1.17, 0.03)],
    corners: [0.1, 0.06],
    arch: 0.475,
    flare: [0.05, 0.05],
    screens: [1.42, 4.74],
    roof: &[(1.98, 1.8), (2.3, 1.855), (3.2, 1.87), (4.2, 1.855), (4.56, 1.81)],
    roof_plan: &[(1.9, 0.68), (3.2, 0.7), (4.6, 0.68)],
    panes: &[
        [(1.74, 1.21), (2.6, 1.21), (2.6, 1.74), (2.1, 1.73)],
        [(2.7, 1.21), (3.5, 1.21), (3.5, 1.75), (2.7, 1.75)],
        [(3.6, 1.21), (4.52, 1.21), (4.43, 1.72), (3.6, 1.75)],
    ],
    frames: [0.05, 0.09],
    doors: &[1.5, 2.65, 3.55],
    rims: Rims::Spokes(6),
    // Grey-brown, with a band of wood, wide leather chairs and an automatic.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.05, 0.125),
        helm: helm(0.188, 0.017, &[75.0, 125.0, -125.0, -75.0], 0.045, 0.07),
        lever: Lever::Automatic,
        dash: [0.2, 0.18, 0.155],
        band: [0.22, 0.11, 0.05],
        lining: [0.55, 0.51, 0.44],
        seat: [0.42, 0.34, 0.25],
        leather: true,
        bright: [0.3, 0.16, 0.08],
        tunnel: 0.24,
        inlays: &[
            Inlay::Vent((-0.62, 0.105), (0.1, 0.05)),
            Inlay::Vent((0.03, 0.105), (0.22, 0.05)),
            Inlay::Vent((0.6, 0.105), (0.1, 0.05)),
            Inlay::Plate((0.03, 0.175), (0.2, 0.055), BLACK),
            Inlay::Screen((0.03, 0.175), (0.09, 0.018), [0.1, 0.4, 0.25]),
            Inlay::Knobs((0.03, 0.225), 4, 0.05),
            Inlay::Plate((0.4, 0.2), (0.36, 0.07), [0.17, 0.15, 0.13]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.025, 0.12, 0.075],
    accent: [0.33, 0.33, 0.31],
    lamps: (0.6, 0.9),
    details: &[
        // The heavy bumper with its fog lamps.
        (FrontBumper, bumper(Front, &[(0.5, 0.03), (0.53, 0.12), (0.72, 0.13), (0.755, 0.02)], 0.36, Accent)),
        (FrontBumper, plate(Front, &rect(-0.42, 0.56, 0.42, 0.65), 0.135, Black)),
        (FrontBumper, plate(Front, &rect(0.5, 0.58, 0.68, 0.67), 0.135, HeadLamp)),
        // One band of lamps and grille, from side to side.
        (FrontBumper, plate(Front, &rect(-0.83, 0.79, 0.83, 1.02), 0.012, Black)),
        (FrontBumper, row(4, [0.0, 0.045, 0.0], &plate(Front, &rect(-0.42, 0.825, 0.42, 0.845), 0.03, Accent))),
        (FrontBumper, plate(Front, &rect(-0.12, 0.87, 0.12, 0.955), 0.034, Black)),
        (FrontBumper, plate(Front, &rect(0.46, 0.815, 0.71, 1.0), 0.026, HeadLamp)),
        (FrontBumper, plate(Front, &rect(0.725, 0.815, 0.825, 1.0), 0.026, AMBER)),
        (Shell, plate(Side, &rect(0.1, 0.815, 0.27, 1.0), 0.016, AMBER)),
        // Strips along the sides, handles and steps.
        (Shell, plate(Side, &rect(1.36, 0.76, 3.18, 0.83), 0.018, Accent)),
        (Shell, plate(Side, &rect(4.2, 0.76, 4.72, 0.83), 0.018, Accent)),
        (Shell, plate(Side, &rect(2.44, 1.0, 2.6, 1.05), 0.02, Black)),
        (Shell, plate(Side, &rect(3.34, 1.0, 3.5, 1.05), 0.02, Black)),
        (Shell, slab(&rect(1.42, 0.4, 3.12, 0.45), (0.76, 0.96), DARK)),
        (Shell, plate(Side, &[(4.28, 1.0), (4.42, 1.0), (4.42, 1.12), (4.28, 1.12)], 0.005, Black)),
        // Rails on the roof.
        (Shell, slab(&rect(2.25, 1.885, 4.4, 1.91), (0.6, 0.63), DARK)),
        (Shell, row(4, [0.0, 0.0, 0.69], &block([0.615, 1.865, 2.29], [0.03, 0.06, 0.07], DARK))),
        (Shell, plate(Top, &rect(-0.68, 1.36, 0.68, 1.43), 0.008, Black)),
        // The tail.
        (RearBumper, bumper(Rear, &[(0.48, 0.03), (0.51, 0.11), (0.7, 0.12), (0.73, 0.02)], 0.4, Accent)),
        (RearBumper, plate(Rear, &rect(0.5, 0.58, 0.72, 0.66), 0.125, TailLamp)),
        (Shell, plate(Rear, &rect(0.62, 0.8, 0.85, 1.05), 0.012, Black)),
        (Shell, plate(Rear, &rect(0.63, 0.81, 0.84, 0.98), 0.024, TailLamp)),
        (Shell, plate(Rear, &rect(0.63, 0.985, 0.84, 1.04), 0.024, AMBER)),
        (Shell, plate(Rear, &rect(-0.6, 0.955, 0.6, 0.965), 0.004, Black)),
        (Shell, plate(Rear, &rect(-0.4, 0.8, 0.4, 0.94), 0.01, Accent)),
        (Shell, plate(Rear, &rect(-0.25, 0.81, 0.25, 0.93), 0.018, PLATE)),
        (Shell, drum([0.6, 0.42, 4.4], [0.6, 0.42, 4.84], 0.035, Chrome)),
        (Shell, block([0.84, 0.4, 1.33], [0.24, 0.24, 0.015], Black)),
        (Shell, block([0.84, 0.4, 4.2], [0.24, 0.24, 0.015], Black)),
    ],
    decals: &[paint(Side, &rect(0.0, 0.4, 4.8, 0.78), [0.33, 0.33, 0.31])],
    ..Blueprint::PLAIN
};

/// After the Land Rover Defender 90. With its bumper and the spare wheel it is
/// 3.88 m long.
#[rustfmt::skip]
const FELLSIDE: Blueprint = Blueprint {
    long: 3.58,
    wide: 1.79,
    high: 1.99,
    axles: [0.56, 2.92],
    wheel: [0.4, 0.24],
    tuck: 0.0,
    ride: 0.56,
    deck: &[(0.0, 1.13), (0.05, 1.16), (1.2, 1.2), (3.58, 1.2)],
    crown: 0.0,
    plan: &[(0.0, 0.8), (3.58, 0.8)],
    section: &[(0.0, 0.02), (0.1, 0.0), (0.8, 0.0), (0.92, 0.012), (1.0, 0.04)],
    nose: &[(0.56, 0.0), (1.1, 0.0), (1.16, 0.03)],
    tail: &[],
    corners: [0.02, 0.02],
    arch: 0.45,
    flare: [0.08, 0.08],
    boxy: true,
    square: true,
    screens: [1.22, 3.575],
    roof: &[(1.42, 1.9), (1.5, 1.96), (2.4, 1.99), (3.56, 1.97)],
    roof_plan: &[(1.4, 0.67), (3.5, 0.67)],
    waist: &[(0.0, 0.755)],
    panes: &[
        [(1.42, 1.25), (2.13, 1.25), (2.13, 1.78), (1.53, 1.78)],
        [(2.42, 1.33), (3.3, 1.33), (3.3, 1.74), (2.42, 1.74)],
    ],
    frames: [0.06, 0.16],
    doors: &[1.28, 2.24],
    rims: Rims::Steel,
    // A shelf with a square box for the dials, a handle, and nothing to spare.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.05, 0.12),
        helm: helm(0.2, 0.013, &[90.0, -90.0, 180.0], 0.035, 0.05),
        seats: Seats::High,
        lever: Lever::Long,
        dash: [0.1, 0.1, 0.105],
        band: [0.13, 0.13, 0.135],
        lining: [0.55, 0.55, 0.52],
        seat: [0.2, 0.21, 0.2],
        bright: [0.05, 0.05, 0.055],
        thin: true,
        tunnel: 0.26,
        inlays: &[
            Inlay::Grip((0.4, 0.11), 0.34),
            Inlay::Vent((-0.6, 0.11), (0.09, 0.04)),
            Inlay::Dial((0.0, 0.11), 0.032),
            Inlay::Dial((0.08, 0.11), 0.032),
            Inlay::Knobs((0.04, 0.168), 4, 0.04),
        ],
        ..Inside::PLAIN
    },
    paint: [0.3, 0.4, 0.3],
    accent: [0.8, 0.79, 0.72],
    lamps: (0.62, 0.92),
    details: &[
        // A steel girder for a bumper.
        (FrontBumper, slab(&rect(-0.16, 0.6, -0.02, 0.74), (-0.86, 0.86), Black)),
        // The grille between the lamps stands back in the real one: here it is black.
        (FrontBumper, slab(&rect(-0.012, 0.76, 0.05, 1.09), (-0.42, 0.42), Black)),
        (FrontBumper, row(6, [0.0, 0.044, 0.0], &slab(&rect(-0.024, 0.8, 0.0, 0.815), (-0.37, 0.37), DARK))),
        (FrontBumper, slab(&rect(-0.012, 0.77, 0.05, 1.08), (0.47, 0.78), Black)),
        (FrontBumper, lamp(Front, (0.61, 0.93), 0.1, 0.035, HeadLamp)),
        (FrontBumper, drum([0.735, 1.035, 0.02], [0.735, 1.035, -0.035], 0.036, AMBER)),
        (FrontBumper, drum([0.735, 0.82, 0.02], [0.735, 0.82, -0.035], 0.036, HeadLamp)),
        // The bonnet lies on top of the wings.
        (Part::Bonnet, slab(&[(0.03, 1.15), (0.06, 1.2), (1.16, 1.245), (1.16, 1.19)], (-0.6, 0.6), Paint)),
        (Part::Bonnet, slab(&[(0.12, 1.2), (0.16, 1.225), (1.1, 1.26), (1.12, 1.24)], (-0.38, 0.38), Paint)),
        (Shell, block([0.7, 1.178, 0.8], [0.12, 0.05, 0.45], DARK)),
        // Flaps under the windscreen, hinges, handles and the vent in the wing.
        (Shell, block([0.36, 1.235, 1.2], [0.5, 0.05, 0.03], Black)),
        (Shell, plate(Side, &rect(0.72, 1.02, 1.0, 1.12), 0.008, Black)),
        (Shell, row(2, [0.0, 0.26, 0.0], &plate(Side, &rect(1.22, 0.84, 1.42, 0.875), 0.018, Black))),
        (Shell, plate(Side, &rect(2.05, 1.03, 2.2, 1.08), 0.02, Black)),
        (Shell, plate(Side, &rect(0.0, 1.17, 3.58, 1.185), 0.008, Plain([0.4, 0.42, 0.4]))),
        (Shell, plate(Side, &rect(1.08, 0.56, 2.42, 0.62), 0.01, Black)),
        (Shell, slab(&rect(1.2, 0.44, 2.2, 0.48), (0.7, 0.92), Black)),
        // Panes in the edges of the roof.
        (Shell, plate(Side, &[(1.44, 1.82), (3.57, 1.82), (3.56, 1.935), (2.4, 1.95), (1.5, 1.925)], 0.006, Accent)),
        (Shell, plate(Rear, &[(-0.66, 1.82), (0.66, 1.82), (0.65, 1.925), (0.3, 1.955), (-0.3, 1.955), (-0.65, 1.925)], 0.002, Accent)),
        (Shell, plate(Side, &rect(2.45, 1.83, 3.27, 1.9), 0.012, Glass)),
        // The gutter around the roof.
        (Shell, slab(&rect(1.44, 1.8, 3.58, 1.82), (0.68, 0.72), Accent)),
        // The tail: spare wheel, small round lamps.
        (Shell, drum([0.0, 1.16, 3.58], [0.0, 1.16, 3.8], 0.38, Black)),
        (Shell, drum([0.0, 1.16, 3.79], [0.0, 1.16, 3.81], 0.23, Accent)),
        (Shell, drum([0.0, 1.16, 3.8], [0.0, 1.16, 3.82], 0.08, Black)),
        (RearBumper, slab(&rect(3.56, 0.54, 3.7, 0.66), (-0.8, 0.8), Black)),
        (Shell, drum([0.7, 0.86, 3.57], [0.7, 0.86, 3.61], 0.05, TailLamp)),
        (Shell, drum([0.7, 0.98, 3.57], [0.7, 0.98, 3.61], 0.05, AMBER)),
        (Shell, drum([0.7, 0.74, 3.57], [0.7, 0.74, 3.61], 0.05, Plain([0.6, 0.6, 0.6]))),
        (Shell, plate(Rear, &rect(-0.68, 0.7, -0.3, 0.8), 0.02, PLATE)),
        (Shell, drum([0.5, 0.45, 3.3], [0.5, 0.45, 3.66], 0.03, Black)),
        (Shell, block([0.8, 0.44, 3.42], [0.22, 0.3, 0.015], Black)),
    ],
    decals: &[
        // The light roof.
        paint(Top, &rect(-0.8, 1.42, 0.8, 3.7), [0.8, 0.79, 0.72]),
    ],
    ..Blueprint::PLAIN
};

/// After the first Range Rover, with four doors.
#[rustfmt::skip]
const MORAINE: Blueprint = Blueprint {
    long: 4.4,
    wide: 1.8,
    high: 1.79,
    axles: [0.75, 3.29],
    wheel: [0.375, 0.22],
    tuck: 0.03,
    ride: 0.47,
    deck: &[(0.0, 1.05), (0.04, 1.075), (1.2, 1.12), (4.34, 1.12), (4.4, 1.09)],
    crown: 0.0,
    plan: &[(0.0, 0.86), (0.4, 0.88), (4.0, 0.88), (4.4, 0.86)],
    section: &[(0.0, 0.05), (0.2, 0.015), (0.5, 0.0), (0.75, 0.005), (0.92, 0.015), (1.0, 0.04)],
    nose: &[(0.47, 0.04), (0.6, 0.0), (1.02, 0.0), (1.08, 0.03)],
    tail: &[(0.47, 0.08), (0.65, 0.0), (1.12, 0.02)],
    corners: [0.05, 0.05],
    arch: 0.44,
    flare: [0.015, 0.015],
    screens: [1.2, 4.36],
    roof: &[(1.64, 1.735), (1.9, 1.775), (2.8, 1.79), (3.9, 1.775), (4.12, 1.75)],
    roof_plan: &[(1.6, 0.655), (4.1, 0.655)],
    waist: &[(0.0, 0.82)],
    panes: &[
        [(1.4, 1.15), (2.2, 1.15), (2.2, 1.69), (1.72, 1.68)],
        [(2.27, 1.15), (2.98, 1.15), (2.98, 1.7), (2.27, 1.7)],
        [(3.05, 1.15), (4.0, 1.15), (3.86, 1.69), (3.05, 1.7)],
    ],
    frames: [0.035, 0.05],
    doors: &[1.28, 2.235, 3.02],
    rims: Rims::Spokes(3),
    // Brown, with wood and tan leather. The dials sit in a box on the shelf.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.052, 0.135),
        helm: helm(0.2, 0.014, &[70.0, 115.0, -115.0, -70.0], 0.03, 0.06),
        lever: Lever::Automatic,
        dash: [0.13, 0.09, 0.065],
        band: [0.3, 0.15, 0.06],
        lining: [0.6, 0.55, 0.46],
        seat: [0.5, 0.3, 0.14],
        leather: true,
        bright: [0.3, 0.15, 0.06],
        tunnel: 0.28,
        inlays: &[
            Inlay::Vent((-0.62, 0.11), (0.09, 0.05)),
            Inlay::Vent((0.03, 0.105), (0.2, 0.04)),
            Inlay::Vent((0.6, 0.11), (0.09, 0.05)),
            Inlay::Plate((0.03, 0.17), (0.2, 0.05), BLACK),
            Inlay::Dial((0.03, 0.225), 0.024),
            Inlay::Grip((0.4, 0.12), 0.24),
            Inlay::Plate((0.4, 0.2), (0.34, 0.06), [0.24, 0.11, 0.045]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.07, 0.17, 0.3],
    accent: [0.4, 0.4, 0.41],
    lamps: (0.63, 0.88),
    details: &[
        (FrontBumper, bumper(Front, &[(0.53, 0.02), (0.55, 0.085), (0.67, 0.085), (0.69, 0.02)], 0.34, Black)),
        (FrontBumper, plate(Front, &rect(-0.62, 0.42, 0.62, 0.52), 0.02, DARK)),
        (FrontBumper, plate(Front, &rect(0.38, 0.44, 0.52, 0.5), 0.035, HeadLamp)),
        // A black face: upright bars between round lamps, indicators outside.
        (FrontBumper, plate(Front, &rect(-0.83, 0.76, 0.83, 1.0), 0.01, Black)),
        (FrontBumper, row(11, [0.082, 0.0, 0.0], &plate(Front, &rect(-0.425, 0.775, -0.395, 0.985), 0.028, Plain([0.24, 0.24, 0.25])))),
        (FrontBumper, lamp(Front, (0.6, 0.88), 0.098, 0.03, HeadLamp)),
        (FrontBumper, plate(Front, &rect(0.735, 0.775, 0.825, 0.9), 0.022, AMBER)),
        (FrontBumper, plate(Front, &rect(0.735, 0.905, 0.825, 0.985), 0.022, HeadLamp)),
        // The bonnet wraps over the wings, and its corners stand up.
        (Part::Bonnet, slab(&[(0.03, 1.06), (0.05, 1.105), (0.95, 1.14), (1.05, 1.11)], (0.63, 0.83), Paint)),
        (Part::Bonnet, slab(&[(0.06, 1.07), (0.12, 1.092), (1.02, 1.128), (1.1, 1.11)], (-0.42, 0.42), Paint)),
        (Shell, plate(Side, &rect(0.03, 0.985, 1.22, 0.997), 0.005, Black)),
        (Shell, plate(Side, &rect(0.1, 0.79, 0.2, 0.88), 0.008, AMBER)),
        (Shell, block([0.0, 1.12, 1.16], [1.2, 0.03, 0.06], Black)),
        // The groove along the sides, a strip below it, and the handles.
        (Shell, plate(Side, &rect(1.28, 0.985, 4.34, 0.997), 0.005, Black)),
        (Shell, plate(Side, &rect(1.22, 0.7, 2.82, 0.735), 0.014, Black)),
        (Shell, plate(Side, &rect(3.76, 0.7, 4.3, 0.735), 0.014, Black)),
        (Shell, plate(Side, &rect(2.04, 0.925, 2.19, 0.97), 0.018, Black)),
        (Shell, plate(Side, &rect(2.82, 0.925, 2.97, 0.97), 0.018, Black)),
        (Shell, slab(&rect(1.22, 0.42, 2.83, 0.5), (0.72, 0.85), Black)),
        // Dark posts, so that the roof floats.
        (Shell, plate(Side, &[(2.205, 1.14), (2.265, 1.14), (2.265, 1.705), (2.205, 1.705)], 0.004, Black)),
        (Shell, plate(Side, &[(2.985, 1.14), (3.045, 1.14), (3.045, 1.705), (2.985, 1.705)], 0.004, Black)),
        (Shell, plate(Side, &[(4.005, 1.13), (4.27, 1.13), (4.08, 1.7), (3.862, 1.7)], 0.004, Black)),
        // The tail: upright lamps and the split gate.
        (RearBumper, bumper(Rear, &[(0.53, 0.02), (0.55, 0.085), (0.67, 0.085), (0.69, 0.02)], 0.4, Black)),
        (Shell, plate(Rear, &rect(0.68, 0.74, 0.84, 1.06), 0.01, Black)),
        (Shell, plate(Rear, &rect(0.69, 0.75, 0.83, 0.9), 0.022, TailLamp)),
        (Shell, plate(Rear, &rect(0.69, 0.905, 0.83, 0.985), 0.022, AMBER)),
        (Shell, plate(Rear, &rect(0.69, 0.99, 0.83, 1.05), 0.022, Plain([0.7, 0.7, 0.7]))),
        (Shell, plate(Rear, &rect(-0.64, 0.74, 0.64, 0.75), 0.004, Black)),
        (Shell, plate(Rear, &rect(-0.64, 1.04, 0.64, 1.06), 0.006, Black)),
        (Shell, plate(Rear, &rect(-0.27, 0.86, 0.27, 0.98), 0.014, PLATE)),
        (Shell, drum([0.5, 0.42, 4.1], [0.5, 0.42, 4.46], 0.03, Chrome)),
        (Shell, block([0.8, 0.36, 1.21], [0.21, 0.24, 0.015], Black)),
        (Shell, block([0.8, 0.36, 3.76], [0.21, 0.24, 0.015], Black)),
    ],
    ..Blueprint::PLAIN
};

/// After the first Subaru Forester, with the turbo's scoop.
#[rustfmt::skip]
const LARCH: Blueprint = Blueprint {
    long: 4.45,
    wide: 1.735,
    high: 1.6,
    axles: [0.91, 3.435],
    wheel: [0.33, 0.215],
    tuck: 0.02,
    ride: 0.31,
    deck: &[(0.0, 0.83), (0.08, 0.87), (0.6, 0.94), (1.3, 1.01), (4.36, 1.05), (4.45, 1.02)],
    crown: 0.025,
    plan: &[(0.0, 0.79), (0.4, 0.84), (4.0, 0.845), (4.45, 0.82)],
    section: &[(0.0, 0.05), (0.2, 0.01), (0.45, 0.0), (0.75, 0.01), (0.92, 0.035), (1.0, 0.07)],
    nose: &[(0.31, 0.1), (0.42, 0.02), (0.6, 0.0), (0.8, 0.05), (0.88, 0.1)],
    tail: &[(0.31, 0.08), (0.5, 0.0), (0.7, 0.02), (1.05, 0.05)],
    corners: [0.13, 0.08],
    arch: 0.385,
    flare: [0.02, 0.02],
    screens: [1.27, 4.39],
    roof: &[(1.92, 1.53), (2.2, 1.575), (3.0, 1.59), (3.9, 1.57), (4.17, 1.535)],
    roof_plan: &[(1.9, 0.6), (3.0, 0.62), (4.2, 0.6)],
    waist: &[(1.2, 0.76), (2.5, 0.77), (4.4, 0.755)],
    panes: &[
        [(1.6, 1.06), (2.42, 1.07), (2.42, 1.48), (2.02, 1.47)],
        [(2.5, 1.07), (3.28, 1.08), (3.28, 1.49), (2.5, 1.49)],
        [(3.37, 1.08), (4.18, 1.09), (4.06, 1.46), (3.37, 1.49)],
    ],
    frames: [0.045, 0.07],
    doors: &[1.36, 2.46, 3.3],
    rims: Rims::Spokes(5),
    // Plain dark plastic, a low arch, and chairs in blue-grey cloth.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.055, 0.14),
        helm: helm(0.183, 0.017, &[80.0, 130.0, -130.0, -80.0], 0.04, 0.066),
        lever: Lever::Short,
        dash: [0.12, 0.125, 0.14],
        band: [0.2, 0.205, 0.22],
        lining: [0.56, 0.56, 0.55],
        seat: [0.13, 0.17, 0.27],
        bright: [0.06, 0.06, 0.065],
        tunnel: 0.18,
        inlays: &[
            Inlay::Vent((-0.6, 0.105), (0.1, 0.05)),
            Inlay::Vent((0.03, 0.1), (0.2, 0.045)),
            Inlay::Vent((0.58, 0.105), (0.1, 0.05)),
            Inlay::Plate((0.03, 0.165), (0.2, 0.06), BLACK),
            Inlay::Screen((0.03, 0.155), (0.1, 0.016), [0.45, 0.2, 0.03]),
            Inlay::Knobs((0.03, 0.225), 3, 0.06),
            Inlay::Plate((0.38, 0.195), (0.34, 0.08), [0.15, 0.155, 0.17]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.42, 0.04, 0.04],
    accent: [0.3, 0.3, 0.3],
    lamps: (0.6, 0.73),
    details: &[
        (FrontBumper, bumper(Front, &[(0.3, 0.045), (0.34, 0.085), (0.54, 0.09), (0.59, 0.02)], 0.46, Accent)),
        (FrontBumper, plate(Front, &rect(-0.36, 0.36, 0.36, 0.5), 0.09, Black)),
        // Large fog lamps in the bumper.
        (FrontBumper, plate(Front, &rect(0.42, 0.35, 0.7, 0.52), 0.09, Black)),
        (FrontBumper, lamp(Front, (0.56, 0.435), 0.075, 0.11, HeadLamp)),
        // Lamps and grille.
        (FrontBumper, plate(Front, &[(-0.36, 0.64), (0.36, 0.64), (0.38, 0.795), (-0.38, 0.795)], 0.014, Black)),
        (FrontBumper, row(3, [0.0, 0.045, 0.0], &plate(Front, &rect(-0.35, 0.66, 0.35, 0.675), 0.026, Plain([0.35, 0.35, 0.36])))),
        (FrontBumper, plate(Front, &[(0.39, 0.635), (0.8, 0.645), (0.79, 0.8), (0.4, 0.8)], 0.012, Black)),
        (FrontBumper, plate(Front, &[(0.405, 0.65), (0.69, 0.655), (0.69, 0.788), (0.41, 0.788)], 0.024, HeadLamp)),
        (FrontBumper, plate(Front, &[(0.7, 0.655), (0.79, 0.66), (0.78, 0.788), (0.7, 0.788)], 0.024, AMBER)),
        (FrontBumper, plate(Side, &[(0.12, 0.655), (0.3, 0.67), (0.26, 0.785), (0.12, 0.785)], 0.01, AMBER)),
        // The scoop.
        (Part::Bonnet, slab(&[(0.62, 0.95), (0.6, 1.025), (0.72, 1.045), (1.12, 1.02), (1.14, 0.99)], (-0.27, 0.27), Paint)),
        (Part::Bonnet, slab(&[(0.602, 0.96), (0.59, 1.015), (0.6, 1.02), (0.62, 0.96)], (-0.245, 0.245), Black)),
        (Shell, plate(Top, &rect(-0.62, 1.2, 0.62, 1.27), 0.008, Black)),
        // Grey plastic below, handles, rails on the roof.
        (Shell, plate(Side, &rect(1.31, 0.37, 3.03, 0.53), 0.014, Accent)),
        (Shell, plate(Side, &rect(2.25, 0.865, 2.42, 0.915), 0.018, Paint)),
        (Shell, plate(Side, &rect(3.08, 0.865, 3.25, 0.915), 0.018, Paint)),
        (Shell, plate(Side, &[(2.43, 1.06), (2.49, 1.06), (2.49, 1.5), (2.43, 1.5)], 0.004, Black)),
        (Shell, plate(Side, &[(3.29, 1.07), (3.36, 1.07), (3.36, 1.5), (3.29, 1.5)], 0.004, Black)),
        (Shell, slab(&rect(2.1, 1.605, 4.0, 1.63), (0.545, 0.575), DARK)),
        (Shell, row(3, [0.0, 0.0, 0.89], &block([0.56, 1.585, 2.16], [0.035, 0.06, 0.12], DARK))),
        // The tail.
        (RearBumper, bumper(Rear, &[(0.3, 0.045), (0.34, 0.09), (0.56, 0.095), (0.6, 0.02)], 0.46, Accent)),
        (RearBumper, plate(Rear, &rect(-0.27, 0.42, 0.27, 0.53), 0.088, PLATE)),
        (Shell, plate(Rear, &[(0.56, 0.66), (0.81, 0.66), (0.79, 1.0), (0.6, 1.0)], 0.01, Black)),
        (Shell, plate(Rear, &[(0.575, 0.67), (0.8, 0.67), (0.795, 0.81), (0.585, 0.81)], 0.022, TailLamp)),
        (Shell, plate(Rear, &[(0.585, 0.815), (0.795, 0.815), (0.79, 0.885), (0.595, 0.885)], 0.022, AMBER)),
        (Shell, plate(Rear, &[(0.595, 0.89), (0.79, 0.89), (0.782, 0.99), (0.607, 0.99)], 0.022, TailLamp)),
        (Shell, plate(Side, &[(4.26, 0.67), (4.42, 0.67), (4.4, 0.99), (4.31, 0.99)], 0.022, TailLamp)),
        (Shell, plate(Rear, &rect(-0.5, 0.86, 0.5, 0.92), 0.02, Paint)),
        (Part::Wing, slab(&[(4.05, 1.54), (4.1, 1.575), (4.32, 1.55), (4.3, 1.525)], (-0.55, 0.55), Paint)),
        (Shell, drum([-0.5, 0.29, 4.1], [-0.5, 0.29, 4.5], 0.045, Chrome)),
        (Shell, block([0.77, 0.27, 1.33], [0.2, 0.2, 0.015], Black)),
        (Shell, block([0.77, 0.27, 3.85], [0.2, 0.2, 0.015], Black)),
    ],
    decals: &[paint(Side, &rect(0.0, 0.2, 4.45, 0.53), [0.3, 0.3, 0.3])],
    ..Blueprint::PLAIN
};

/// After the Suzuki Jimny of 2018.
#[rustfmt::skip]
const CAIRN: Blueprint = Blueprint {
    long: 3.42,
    wide: 1.645,
    high: 1.725,
    axles: [0.67, 2.92],
    wheel: [0.35, 0.2],
    tuck: 0.01,
    ride: 0.42,
    deck: &[(0.0, 1.02), (0.03, 1.045), (1.15, 1.085), (3.42, 1.085)],
    crown: 0.0,
    plan: &[(0.0, 0.72), (0.3, 0.75), (3.42, 0.75)],
    section: &[(0.0, 0.03), (0.15, 0.005), (0.5, 0.0), (0.7, 0.0), (0.76, 0.02), (1.0, 0.04)],
    nose: &[(0.42, 0.03), (0.55, 0.0), (1.0, 0.0), (1.05, 0.02)],
    tail: &[],
    corners: [0.06, 0.03],
    arch: 0.42,
    flare: [0.075, 0.075],
    boxy: true,
    square: true,
    screens: [1.15, 3.39],
    roof: &[(1.42, 1.67), (1.55, 1.71), (2.4, 1.725), (3.33, 1.7)],
    roof_plan: &[(1.4, 0.62), (3.3, 0.615)],
    waist: &[(0.0, 0.7)],
    panes: &[
        [(1.33, 1.12), (2.13, 1.16), (2.13, 1.6), (1.54, 1.6)],
        [(2.27, 1.16), (3.12, 1.16), (3.12, 1.6), (2.27, 1.6)],
    ],
    frames: [0.05, 0.1],
    doors: &[1.2, 2.2],
    rims: Rims::Spokes(8),
    // Black and upright: dials in a square box, round vents, a handle and a screen.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.052, 0.14),
        helm: helm(0.18, 0.018, &[180.0, 90.0, -90.0], 0.05, 0.058),
        lever: Lever::Long,
        dash: [0.085, 0.085, 0.09],
        band: [0.15, 0.15, 0.16],
        lining: [0.5, 0.5, 0.5],
        seat: [0.11, 0.11, 0.12],
        bright: [0.5, 0.5, 0.52],
        tunnel: 0.16,
        inlays: &[
            Inlay::RoundVent((-0.59, 0.115), 0.04),
            Inlay::Screen((0.03, 0.13), (0.17, 0.085), [0.06, 0.14, 0.26]),
            Inlay::RoundVent((0.57, 0.115), 0.04),
            Inlay::Grip((0.34, 0.115), 0.26),
            Inlay::Knobs((0.03, 0.215), 3, 0.065),
        ],
        ..Inside::PLAIN
    },
    paint: [0.68, 0.76, 0.1],
    accent: [0.03, 0.03, 0.035],
    lamps: (0.57, 0.87),
    details: &[
        // Black bumpers with cut corners.
        (FrontBumper, bumper(Front, &[(0.41, 0.0), (0.5, 0.08), (0.68, 0.11), (0.73, 0.01)], 0.26, DARK)),
        (FrontBumper, plate(Front, &rect(-0.4, 0.55, 0.4, 0.66), 0.115, Black)),
        (FrontBumper, plate(Front, &rect(0.5, 0.57, 0.62, 0.65), 0.115, HeadLamp)),
        // Five slots between round lamps.
        (FrontBumper, plate(Front, &[(-0.7, 0.76), (0.7, 0.76), (0.71, 0.985), (-0.71, 0.985)], 0.012, Black)),
        (FrontBumper, row(6, [0.104, 0.0, 0.0], &plate(Front, &rect(-0.29, 0.785, -0.23, 0.96), 0.028, DARK))),
        (FrontBumper, lamp(Front, (0.48, 0.872), 0.093, 0.035, HeadLamp)),
        (FrontBumper, drum([0.65, 0.915, 0.05], [0.65, 0.915, -0.03], 0.04, AMBER)),
        // The flat bonnet closes over the wings.
        (Part::Bonnet, slab(&[(0.05, 1.04), (0.09, 1.07), (1.05, 1.105), (1.08, 1.07)], (-0.5, 0.5), Paint)),
        (Shell, plate(Side, &rect(0.03, 0.985, 1.12, 0.995), 0.005, Black)),
        (Shell, plate(Side, &rect(0.13, 0.9, 0.23, 0.945), 0.008, AMBER)),
        (Shell, plate(Side, &rect(0.92, 0.93, 1.12, 0.97), 0.008, Black)),
        (Shell, plate(Top, &rect(-0.55, 1.08, 0.55, 1.14), 0.012, Black)),
        // Black sides of the roof, gutters, handles, sills.
        (Shell, plate(Side, &[(1.42, 1.635), (3.35, 1.635), (3.32, 1.665), (2.4, 1.688), (1.54, 1.672), (1.44, 1.645)], 0.008, Black)),
        (Shell, slab(&rect(1.44, 1.62, 3.38, 1.637), (0.62, 0.665), Black)),
        (Shell, plate(Side, &rect(2.0, 0.915, 2.16, 0.965), 0.018, Black)),
        (Shell, plate(Side, &rect(1.15, 0.43, 2.44, 0.51), 0.012, DARK)),
        (Shell, plate(Side, &[(2.15, 1.15), (2.25, 1.15), (2.25, 1.61), (2.15, 1.61)], 0.004, Black)),
        // The tail: the spare wheel, and lamps in the bumper.
        (RearBumper, bumper(Rear, &[(0.41, 0.0), (0.5, 0.07), (0.7, 0.09), (0.73, 0.01)], 0.2, DARK)),
        (RearBumper, plate(Rear, &rect(0.4, 0.57, 0.55, 0.68), 0.1, TailLamp)),
        (RearBumper, plate(Rear, &rect(0.555, 0.57, 0.62, 0.68), 0.1, AMBER)),
        (RearBumper, plate(Rear, &rect(0.625, 0.57, 0.7, 0.68), 0.1, TailLamp)),
        (RearBumper, plate(Rear, &rect(-0.38, 0.58, -0.02, 0.68), 0.1, PLATE)),
        (Shell, drum([0.0, 1.02, 3.42], [0.0, 1.02, 3.6], 0.335, Black)),
        (Shell, drum([0.0, 1.02, 3.59], [0.0, 1.02, 3.612], 0.21, Plain([0.3, 0.3, 0.31]))),
        (Shell, drum([0.0, 1.02, 3.6], [0.0, 1.02, 3.622], 0.06, Black)),
        (Shell, drum([-0.4, 0.36, 3.1], [-0.4, 0.36, 3.45], 0.028, Chrome)),
        (Shell, block([0.72, 0.34, 3.4], [0.2, 0.26, 0.015], Black)),
    ],
    decals: &[
        // Black arches and roof.
        paint(Side, &[(0.13, 0.3), (0.13, 0.7), (0.27, 0.9), (1.07, 0.9), (1.21, 0.7), (1.21, 0.3)], [0.05, 0.05, 0.055]),
        paint(Side, &[(2.38, 0.3), (2.38, 0.7), (2.52, 0.9), (3.32, 0.9), (3.46, 0.7), (3.46, 0.3)], [0.05, 0.05, 0.055]),
        paint(Top, &rect(-0.8, 1.42, 0.8, 3.42), [0.03, 0.03, 0.035]),
    ],
    ..Blueprint::PLAIN
};

/// After the Jeep Grand Wagoneer, with wood along its sides.
#[rustfmt::skip]
const PACKHORSE: Blueprint = Blueprint {
    long: 4.68,
    wide: 1.9,
    high: 1.69,
    axles: [0.82, 3.58],
    wheel: [0.37, 0.235],
    tuck: 0.05,
    ride: 0.44,
    deck: &[(0.0, 1.0), (0.05, 1.03), (1.4, 1.07), (4.55, 1.08), (4.68, 1.05)],
    crown: 0.02,
    plan: &[(0.0, 0.9), (0.4, 0.93), (4.2, 0.93), (4.68, 0.88)],
    section: &[(0.0, 0.06), (0.2, 0.02), (0.55, 0.0), (0.7, 0.0), (0.76, 0.02), (0.92, 0.05), (1.0, 0.09)],
    nose: &[(0.44, 0.04), (0.6, 0.0), (0.95, 0.0), (1.02, 0.04)],
    tail: &[(0.44, 0.08), (0.6, 0.0), (1.05, 0.05)],
    corners: [0.02, 0.05],
    arch: 0.43,
    flare: [0.015, 0.015],
    screens: [1.42, 4.58],
    roof: &[(1.9, 1.635), (2.15, 1.675), (3.0, 1.69), (4.0, 1.68), (4.28, 1.645)],
    roof_plan: &[(1.9, 0.68), (4.3, 0.67)],
    waist: &[(0.0, 0.81)],
    panes: &[
        [(1.68, 1.1), (2.56, 1.1), (2.56, 1.585), (2.0, 1.58)],
        [(2.63, 1.1), (3.4, 1.1), (3.36, 1.59), (2.63, 1.59)],
        [(3.47, 1.1), (4.38, 1.1), (4.17, 1.57), (3.43, 1.59)],
    ],
    frames: [0.04, 0.06],
    doors: &[1.48, 2.6, 3.42],
    rims: Rims::Spokes(8),
    classic: true,
    // Wood from door to door, broad tan leather and the lever at the wheel.
    inside: Inside {
        cowl: Cowl::Box,
        dials: (0.05, 0.13),
        helm: helm(0.195, 0.014, &[82.0, -82.0], 0.045, 0.06),
        seats: Seats::Bench,
        lever: Lever::Column,
        dash: [0.17, 0.07, 0.045],
        band: [0.36, 0.19, 0.08],
        lining: [0.56, 0.45, 0.32],
        seat: [0.52, 0.31, 0.15],
        leather: true,
        bright: [0.7, 0.7, 0.72],
        tunnel: 0.04,
        inlays: &[
            Inlay::Vent((-0.6, 0.105), (0.1, 0.035)),
            Inlay::Plate((0.02, 0.17), (0.22, 0.12), [0.05, 0.045, 0.04]),
            Inlay::Vent((0.02, 0.13), (0.18, 0.03)),
            Inlay::Screen((0.02, 0.18), (0.08, 0.016), [0.1, 0.35, 0.2]),
            Inlay::Knobs((0.02, 0.215), 4, 0.045),
            Inlay::Vent((0.6, 0.105), (0.1, 0.035)),
            Inlay::Plate((0.38, 0.2), (0.32, 0.065), [0.26, 0.12, 0.05]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.17, 0.025, 0.035],
    accent: [0.45, 0.43, 0.38],
    lamps: (0.7, 0.865),
    details: &[
        // Chrome bumpers with black guards.
        (FrontBumper, bumper(Front, &[(0.5, 0.04), (0.52, 0.1), (0.64, 0.11), (0.66, 0.03)], 0.34, Chrome)),
        (FrontBumper, block([0.4, 0.58, -0.13], [0.07, 0.2, 0.05], Black)),
        (FrontBumper, plate(Front, &rect(-0.34, 0.54, 0.34, 0.62), 0.118, Black)),
        (FrontBumper, slab(&rect(0.0, 0.43, 0.1, 0.51), (-0.8, 0.8), DARK)),
        // A chrome face from side to side: upright bars, square lamps.
        (FrontBumper, slab(&rect(-0.012, 0.74, 0.05, 0.975), (-0.87, 0.87), Chrome)),
        (FrontBumper, slab(&rect(-0.02, 0.76, 0.05, 0.955), (-0.5, 0.5), Black)),
        (FrontBumper, row(13, [0.075, 0.0, 0.0], &plate(Front, &rect(-0.462, 0.773, -0.438, 0.943), 0.03, Chrome))),
        (FrontBumper, slab(&rect(-0.036, 0.848, 0.0, 0.866), (-0.5, 0.5), Chrome)),
        (FrontBumper, plate(Front, &rect(0.515, 0.765, 0.575, 0.95), 0.022, AMBER)),
        (FrontBumper, slab(&rect(-0.018, 0.765, 0.05, 0.955), (0.59, 0.835), Black)),
        (FrontBumper, plate(Front, &rect(0.605, 0.78, 0.82, 0.94), 0.03, HeadLamp)),
        // The raised middle of the bonnet.
        (Part::Bonnet, slab(&[(0.06, 1.04), (0.12, 1.075), (1.3, 1.11), (1.34, 1.08)], (-0.36, 0.36), Paint)),
        (Shell, block([0.0, 1.085, 1.37], [1.3, 0.02, 0.07], Black)),
        // Bright strips around the windows, along the sills, and the handles.
        (Shell, plate(Side, &rect(1.6, 1.077, 4.5, 1.095), 0.008, Chrome)),
        (Shell, plate(Side, &[(1.99, 1.592), (4.18, 1.592), (4.2, 1.61), (1.96, 1.61)], 0.006, Chrome)),
        (Shell, plate(Side, &rect(2.575, 1.09, 2.615, 1.6), 0.006, Chrome)),
        (Shell, plate(Side, &[(3.415, 1.09), (3.455, 1.09), (3.415, 1.6), (3.375, 1.6)], 0.006, Chrome)),
        (Shell, plate(Side, &rect(1.28, 0.45, 3.13, 0.5), 0.012, Chrome)),
        (Shell, plate(Side, &rect(2.4, 0.92, 2.57, 0.965), 0.02, Chrome)),
        (Shell, plate(Side, &rect(3.22, 0.92, 3.39, 0.965), 0.02, Chrome)),
        (Shell, plate(Side, &rect(0.08, 0.8, 0.2, 0.9), 0.022, AMBER)),
        // The rack on the roof.
        (Shell, slab(&rect(2.3, 1.735, 4.1, 1.755), (0.56, 0.585), Chrome)),
        (Shell, row(4, [0.0, 0.0, 0.58], &block([0.572, 1.705, 2.33], [0.025, 0.07, 0.04], Chrome))),
        (Shell, row(2, [0.0, 0.0, 1.2], &block([0.0, 1.735, 2.6], [1.14, 0.02, 0.035], Chrome))),
        // The tail: wood on the gate, upright lamps.
        (RearBumper, bumper(Rear, &[(0.5, 0.04), (0.52, 0.1), (0.64, 0.11), (0.66, 0.03)], 0.4, Chrome)),
        (RearBumper, block([0.45, 0.58, 4.81], [0.07, 0.2, 0.05], Black)),
        (Shell, slab(&rect(4.6, 0.7, 4.682, 1.0), (-0.62, 0.62), Plain([0.5, 0.36, 0.2]))),
        (Shell, slab(&rect(4.6, 0.72, 4.69, 0.98), (-0.6, 0.6), Plain([0.2, 0.09, 0.035]))),
        (Shell, plate(Rear, &rect(-0.24, 0.8, 0.24, 0.91), 0.045, PLATE)),
        (Shell, plate(Rear, &rect(0.69, 0.7, 0.85, 1.0), 0.01, Chrome)),
        (Shell, plate(Rear, &rect(0.705, 0.785, 0.835, 0.985), 0.022, TailLamp)),
        (Shell, plate(Rear, &rect(0.705, 0.715, 0.835, 0.775), 0.022, Plain([0.75, 0.75, 0.75]))),
        (Shell, drum([-0.6, 0.4, 4.3], [-0.6, 0.4, 4.74], 0.035, Chrome)),
        (Shell, block([0.8, 0.35, 1.29], [0.22, 0.24, 0.015], Black)),
        (Shell, block([0.8, 0.35, 4.05], [0.22, 0.24, 0.015], Black)),
    ],
    decals: &[
        // Wood in a light frame.
        paint(Side, &rect(0.0, 0.6, 4.7, 0.915), [0.5, 0.36, 0.2]),
        paint(Side, &rect(0.0, 0.625, 4.7, 0.89), [0.2, 0.09, 0.035]),
        paint(Side, &rect(0.0, 0.665, 4.7, 0.675), [0.13, 0.055, 0.02]),
        paint(Side, &rect(0.0, 0.72, 4.7, 0.73), [0.27, 0.13, 0.055]),
        paint(Side, &rect(0.0, 0.78, 4.7, 0.79), [0.13, 0.055, 0.02]),
        paint(Side, &rect(0.0, 0.84, 4.7, 0.85), [0.27, 0.13, 0.055]),
    ],
    ..Blueprint::PLAIN
};

/// After the first BMW X6, with the strongest engine.
#[rustfmt::skip]
const ESCARP: Blueprint = Blueprint {
    long: 4.877,
    wide: 1.983,
    high: 1.69,
    axles: [0.9, 3.833],
    wheel: [0.395, 0.29],
    tuck: 0.02,
    ride: 0.35,
    deck: &[(0.0, 0.95), (0.12, 1.02), (0.5, 1.09), (1.5, 1.17), (2.6, 1.18), (3.8, 1.23), (4.62, 1.27), (4.877, 1.24)],
    crown: 0.03,
    plan: &[(0.0, 0.84), (0.5, 0.93), (1.0, 0.95), (2.4, 0.94), (3.7, 0.97), (4.877, 0.89)],
    section: &[(0.0, 0.06), (0.18, 0.02), (0.35, 0.03), (0.6, 0.0), (0.72, 0.005), (0.78, 0.035), (0.92, 0.075), (1.0, 0.13)],
    nose: &[(0.31, 0.1), (0.42, 0.02), (0.65, 0.0), (0.9, 0.04), (1.0, 0.1)],
    tail: &[(0.31, 0.12), (0.5, 0.0), (0.8, 0.02), (1.1, 0.07), (1.22, 0.05)],
    corners: [0.24, 0.2],
    arch: 0.43,
    flare: [0.03, 0.03],
    screens: [1.5, 4.68],
    roof: &[(2.2, 1.6), (2.5, 1.66), (2.9, 1.69), (3.3, 1.675), (3.75, 1.6)],
    roof_plan: &[(2.1, 0.63), (2.9, 0.64), (3.8, 0.56)],
    waist: &[(1.4, 0.79), (2.6, 0.8), (3.6, 0.77), (4.7, 0.62)],
    panes: &[
        [(1.92, 1.205), (2.76, 1.215), (2.76, 1.59), (2.33, 1.56)],
        [(2.84, 1.215), (3.6, 1.255), (3.6, 1.56), (2.84, 1.595)],
        [(3.66, 1.26), (4.08, 1.325), (3.84, 1.49), (3.66, 1.54)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.56, 2.8, 3.72],
    rims: Rims::Spokes(5),
    // Black above, brown leather below, and a broad screen in the middle.
    inside: Inside {
        cowl: Cowl::Arch,
        dials: (0.058, 0.145),
        helm: helm(0.185, 0.021, &[180.0, 85.0, -85.0], 0.045, 0.06),
        lever: Lever::Automatic,
        dash: [0.07, 0.07, 0.075],
        band: [0.38, 0.39, 0.41],
        lining: [0.3, 0.3, 0.31],
        seat: [0.33, 0.13, 0.06],
        leather: true,
        bright: [0.45, 0.45, 0.47],
        tunnel: 0.34,
        inlays: &[
            Inlay::Screen((0.05, 0.095), (0.24, 0.07), [0.05, 0.16, 0.34]),
            Inlay::Vent((-0.6, 0.11), (0.1, 0.05)),
            Inlay::Vent((0.05, 0.165), (0.22, 0.035)),
            Inlay::Vent((0.57, 0.11), (0.1, 0.05)),
            Inlay::Plate((0.05, 0.22), (0.2, 0.04), BLACK),
            Inlay::Plate((0.4, 0.205), (0.34, 0.07), [0.09, 0.09, 0.095]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.2, 0.22, 0.25],
    accent: [0.05, 0.05, 0.055],
    lamps: (0.62, 0.86),
    details: &[
        // The wide mouth, tall ducts beside it, and the lip.
        (FrontBumper, plate(Front, &[(-0.36, 0.37), (0.36, 0.37), (0.4, 0.57), (-0.4, 0.57)], 0.014, Black)),
        (FrontBumper, plate(Front, &[(0.46, 0.38), (0.76, 0.42), (0.78, 0.6), (0.5, 0.56)], 0.014, Black)),
        (FrontBumper, drum([0.66, 0.5, 0.2], [0.66, 0.5, 0.105], 0.045, HeadLamp)),
        (FrontBumper, plate(Front, &rect(-0.7, 0.35, 0.7, 0.36), 0.02, Black)),
        // The two kidneys.
        (FrontBumper, plate(Front, &[(0.03, 0.75), (0.07, 0.725), (0.27, 0.73), (0.33, 0.78), (0.33, 0.91), (0.28, 0.95), (0.06, 0.95), (0.03, 0.92)], 0.02, Chrome)),
        (FrontBumper, plate(Front, &[(0.05, 0.76), (0.08, 0.745), (0.26, 0.75), (0.31, 0.79), (0.31, 0.9), (0.27, 0.93), (0.07, 0.93), (0.05, 0.91)], 0.032, Black)),
        (FrontBumper, row(5, [0.05, 0.0, 0.0], &plate(Front, &rect(0.075, 0.760, 0.085, 0.920), 0.042, Plain([0.3, 0.3, 0.31])))),
        // Lamps cut off by a lid, each with two round ones in it.
        (FrontBumper, plate(Front, &[(0.4, 0.79), (0.5, 0.75), (0.72, 0.78), (0.82, 0.85), (0.84, 0.96), (0.62, 0.935), (0.4, 0.905)], 0.014, Black)),
        (FrontBumper, lamp(Front, (0.52, 0.835), 0.066, 0.035, HeadLamp)),
        (FrontBumper, lamp(Front, (0.69, 0.865), 0.066, 0.035, HeadLamp)),
        (FrontBumper, plate(Side, &[(0.26, 0.88), (0.42, 0.91), (0.46, 0.97), (0.3, 0.97)], 0.008, AMBER)),
        // Creases on the bonnet.
        (Part::Bonnet, slab(&[(0.2, 1.0), (0.35, 1.095), (0.7, 1.145), (1.42, 1.205), (1.44, 1.16)], (-0.36, 0.36), Paint)),
        (Shell, block([0.0, 1.195, 1.47], [1.2, 0.02, 0.07], Black)),
        // Dark sills and posts, a vent behind the front wheel, and handles.
        (Shell, slab(&[(1.34, 0.29), (3.38, 0.29), (3.38, 0.38), (1.34, 0.38)], (0.8, 0.95), Black)),
        (Shell, plate(Side, &[(1.4, 0.76), (1.56, 0.78), (1.54, 0.86), (1.45, 0.86)], 0.02, Black)),
        (Shell, plate(Side, &[(2.77, 1.205), (2.83, 1.205), (2.83, 1.6), (2.77, 1.6)], 0.004, Black)),
        (Shell, plate(Side, &[(3.61, 1.25), (3.65, 1.255), (3.65, 1.555), (3.61, 1.56)], 0.004, Black)),
        (Shell, plate(Side, &rect(2.58, 1.035, 2.76, 1.08), 0.02, Paint)),
        (Shell, plate(Side, &rect(3.5, 1.035, 3.68, 1.08), 0.02, Paint)),
        // The high tail with its lip, and lamps like an L lying down.
        (Part::Wing, slab(&[(4.62, 1.27), (4.7, 1.3), (4.88, 1.3), (4.84, 1.24)], (-0.64, 0.64), Paint)),
        (Shell, plate(Rear, &[(0.32, 1.02), (0.62, 1.), (0.64, 0.89), (0.85, 0.89), (0.84, 1.15), (0.72, 1.17), (0.34, 1.1)], 0.012, Black)),
        (Shell, plate(Rear, &[(0.34, 1.035), (0.63, 1.018), (0.655, 0.905), (0.84, 0.905), (0.83, 1.14), (0.72, 1.155), (0.35, 1.085)], 0.024, TailLamp)),
        (Shell, plate(Side, &[(4.6, 0.91), (4.76, 0.91), (4.76, 1.14), (4.55, 1.115)], 0.026, TailLamp)),
        (Shell, plate(Rear, &rect(-0.27, 0.890, 0.27, 1.000), 0.012, PLATE)),
        (RearBumper, plate(Rear, &[(-0.7, 0.33), (0.7, 0.33), (0.62, 0.5), (-0.62, 0.5)], 0.014, Black)),
        (RearBumper, plate(Rear, &rect(0.62, 0.55, 0.8, 0.59), 0.014, TailLamp)),
        (Shell, row(2, [0.11, 0.0, 0.0], &drum([0.44, 0.37, 4.6], [0.44, 0.37, 4.95], 0.045, Chrome))),
    ],
    decals: &[
        paint(Side, &rect(0.0, 0.2, 4.9, 0.47), [0.05, 0.05, 0.055]),
        paint(Side, &[(0.4, 0.3), (0.42, 0.6), (0.55, 0.78), (0.76, 0.88), (1.04, 0.88), (1.25, 0.78), (1.38, 0.6), (1.4, 0.3)], [0.05, 0.05, 0.055]),
        paint(Side, &[(3.33, 0.3), (3.35, 0.6), (3.48, 0.78), (3.69, 0.88), (3.97, 0.88), (4.18, 0.78), (4.31, 0.6), (4.33, 0.3)], [0.05, 0.05, 0.055]),
    ],
    ..Blueprint::PLAIN
};

/// After the Hummer H1 with four doors and a hard top.
#[rustfmt::skip]
const GRIZZLE: Blueprint = Blueprint {
    long: 4.55,
    wide: 2.197,
    high: 1.905,
    axles: [0.6, 3.9],
    wheel: [0.47, 0.32],
    tuck: 0.0,
    ride: 0.6,
    deck: &[(0.0, 1.08), (0.1, 1.13), (0.9, 1.21), (1.5, 1.27), (4.55, 1.27)],
    crown: 0.0,
    plan: &[(0.0, 1.0), (0.2, 1.05), (4.55, 1.05)],
    section: &[(0.0, 0.03), (0.1, 0.0), (0.75, 0.0), (0.85, 0.02), (1.0, 0.06)],
    nose: &[(0.6, 0.03), (0.75, 0.0), (1.1, 0.06)],
    tail: &[(0.6, 0.04), (0.8, 0.0)],
    corners: [0.03, 0.03],
    arch: 0.52,
    flare: [0.045, 0.045],
    boxy: true,
    square: true,
    screens: [1.5, 4.5],
    roof: &[(1.74, 1.86), (1.9, 1.895), (2.6, 1.905), (4.26, 1.895)],
    roof_plan: &[(1.7, 0.86), (4.3, 0.85)],
    waist: &[(0.0, 0.97)],
    panes: &[
        [(1.74, 1.33), (2.36, 1.33), (2.36, 1.76), (1.88, 1.76)],
        [(2.54, 1.33), (3.16, 1.33), (3.16, 1.76), (2.54, 1.76)],
        [(3.36, 1.37), (4.22, 1.37), (4.1, 1.74), (3.36, 1.74)],
    ],
    frames: [0.075, 0.13],
    doors: &[1.56, 2.45, 3.27],
    rims: Rims::Steel,
    // Flat plates in sand and black, and a huge block between the seats.
    inside: Inside {
        cowl: Cowl::Flush,
        dials: (0.05, 0.13),
        helm: helm(0.195, 0.016, &[90.0, -90.0, 150.0, -150.0], 0.035, 0.065),
        lever: Lever::Automatic,
        dash: [0.27, 0.22, 0.15],
        band: [0.1, 0.1, 0.1],
        lining: [0.45, 0.4, 0.31],
        seat: [0.33, 0.27, 0.18],
        bright: [0.12, 0.12, 0.12],
        tunnel: 0.42,
        inlays: &[
            Inlay::Dial((-0.13, 0.11), 0.03),
            Inlay::Dial((-0.05, 0.11), 0.03),
            Inlay::Dial((0.03, 0.11), 0.03),
            Inlay::Dial((0.11, 0.11), 0.03),
            Inlay::Knobs((-0.01, 0.16), 6, 0.045),
            Inlay::Plate((0.0, 0.21), (0.2, 0.045), [0.05, 0.05, 0.05]),
            Inlay::Vent((0.3, 0.12), (0.1, 0.06)),
            Inlay::Vent((-0.63, 0.12), (0.1, 0.06)),
            Inlay::Grip((0.52, 0.12), 0.24),
        ],
        ..Inside::PLAIN
    },
    paint: [0.5, 0.4, 0.24],
    accent: [0.07, 0.07, 0.07],
    lamps: (0.62, 0.94),
    details: &[
        // A steel girder with hooks, and the winch behind it.
        (FrontBumper, slab(&rect(-0.15, 0.62, 0.0, 0.76), (-0.88, 0.88), Black)),
        (FrontBumper, block([0.5, 0.8, -0.1], [0.06, 0.1, 0.12], Chrome)),
        (FrontBumper, drum([-0.24, 0.81, -0.05], [0.24, 0.81, -0.05], 0.06, DARK)),
        // The face: seven upright slots between round lamps.
        (FrontBumper, plate(Front, &rect(0.48, 0.82, 0.96, 1.06), 0.006, DARK)),
        (FrontBumper, row(7, [0.1, 0.0, 0.0], &plate(Front, &rect(-0.33, 0.86, -0.27, 1.06), 0.006, Black))),
        (FrontBumper, lamp(Front, (0.63, 0.94), 0.095, 0.04, HeadLamp)),
        (FrontBumper, drum([0.84, 0.94, 0.05], [0.84, 0.94, -0.03], 0.05, AMBER)),
        // The flat bonnet: raised middle, slats, handles, and the pipe for air.
        (Part::Bonnet, slab(&[(0.12, 1.12), (0.18, 1.17), (0.9, 1.25), (1.4, 1.3), (1.42, 1.25)], (-0.42, 0.42), Paint)),
        (Part::Bonnet, row(7, [0.0, 0.055, 0.0], &plate(Top, &rect(-0.3, 0.72, 0.3, 0.75), 0.05, Black))),
        (Part::Bonnet, plate(Top, &rect(0.52, 0.3, 0.9, 0.34), 0.012, Black)),
        (Part::Bonnet, plate(Top, &rect(0.52, 1.15, 0.9, 1.19), 0.012, Black)),
        // (The row's first one is hidden in the engine room: only the right side has a pipe.)
        (Shell, row(2, [0.8, 0.5, 0.0], &drum([0.0, 0.7, 1.34], [0.0, 0.92, 1.34], 0.06, Black))),
        (Shell, row(2, [0.8, 0.5, 0.0], &drum([0.0, 0.92, 1.34], [0.0, 0.98, 1.34], 0.1, Black))),
        (Shell, block([0.0, 1.27, 1.46], [1.8, 0.02, 0.06], Black)),
        // The windscreen has two panes.
        (Shell, Detail::Block { at: [0.0, 1.565, 1.61], size: [0.05, 0.6, 0.03], tip: -0.385, finish: Paint }),
        // Lamps along the edge of the roof.
        (Shell, row(3, [0.16, 0.0, 0.0], &block([-0.16, 1.915, 1.86], [0.08, 0.035, 0.06], AMBER))),
        (Shell, block([0.72, 1.89, 1.86], [0.08, 0.035, 0.06], AMBER)),
        // Hinges, handles and steps.
        (Shell, row(2, [0.0, 0.32, 0.0], &plate(Side, &rect(1.53, 0.8, 1.66, 0.85), 0.018, Black))),
        (Shell, row(2, [0.0, 0.32, 0.0], &plate(Side, &rect(2.44, 0.8, 2.57, 0.85), 0.018, Black))),
        (Shell, plate(Side, &rect(2.23, 1.1, 2.4, 1.16), 0.02, Black)),
        (Shell, plate(Side, &rect(3.05, 1.1, 3.22, 1.16), 0.02, Black)),
        (Shell, slab(&rect(1.24, 0.5, 3.26, 0.58), (0.9, 1.08), Black)),
        (Shell, plate(Side, &rect(1.2, 0.98, 1.44, 1.16), 0.01, Black)),
        (Shell, plate(Side, &rect(4.38, 0.9, 4.46, 0.98), 0.01, TailLamp)),
        // The tail.
        (RearBumper, slab(&rect(4.53, 0.62, 4.65, 0.74), (-0.95, 0.95), Black)),
        (RearBumper, block([0.5, 0.79, 4.62], [0.06, 0.1, 0.1], Chrome)),
        (Shell, plate(Rear, &rect(0.76, 0.86, 0.96, 1.14), 0.01, Black)),
        (Shell, plate(Rear, &rect(0.78, 0.99, 0.94, 1.12), 0.024, TailLamp)),
        (Shell, plate(Rear, &rect(0.78, 0.88, 0.94, 0.975), 0.024, AMBER)),
        (Shell, plate(Rear, &rect(-0.68, 0.79, 0.68, 0.8), 0.006, Black)),
        (Shell, plate(Rear, &rect(-0.62, 0.94, -0.12, 1.06), 0.014, PLATE)),
        (Shell, plate(Rear, &rect(-0.05, 1.0, 0.15, 1.05), 0.03, Black)),
        (Shell, drum([-0.7, 0.55, 4.1], [-0.7, 0.55, 4.6], 0.045, DARK)),
        (Shell, block([0.93, 0.5, 4.48], [0.3, 0.36, 0.015], Black)),
    ],
    ..Blueprint::PLAIN
};

/// After the Lamborghini Urus.
#[rustfmt::skip]
const OUTFELL: Blueprint = Blueprint {
    long: 5.11,
    wide: 2.016,
    high: 1.638,
    axles: [0.99, 3.993],
    wheel: [0.4, 0.3],
    tuck: 0.0,
    ride: 0.32,
    deck: &[(0.0, 0.8), (0.15, 0.88), (0.6, 0.98), (1.6, 1.1), (2.8, 1.12), (4.0, 1.18), (4.85, 1.2), (5.11, 1.14)],
    haunch: &[(0.0, 0.0), (0.6, 0.02), (1.1, 0.02), (1.7, 0.0), (3.4, 0.0), (4.0, 0.03), (4.6, 0.0)],
    crown: 0.02,
    plan: &[(0.0, 0.84), (0.5, 0.94), (1.0, 0.97), (1.8, 0.95), (2.9, 0.94), (3.9, 0.985), (5.11, 0.9)],
    section: &[(0.0, 0.05), (0.14, 0.01), (0.3, 0.05), (0.55, 0.02), (0.74, 0.0), (0.8, 0.03), (0.93, 0.08), (1.0, 0.13)],
    nose: &[(0.29, 0.06), (0.36, 0.0), (0.5, 0.02), (0.72, 0.08), (0.88, 0.22)],
    tail: &[(0.29, 0.1), (0.45, 0.0), (0.75, 0.06), (0.95, 0.02), (1.15, 0.08)],
    corners: [0.26, 0.2],
    arch: 0.445,
    flare: [0.025, 0.025],
    screens: [1.6, 4.95],
    roof: &[(2.4, 1.56), (2.8, 1.625), (3.2, 1.638), (3.7, 1.6), (4.3, 1.5)],
    roof_plan: &[(2.3, 0.62), (3.2, 0.62), (4.4, 0.54)],
    waist: &[(1.5, 0.8), (2.8, 0.8), (3.8, 0.78), (5.0, 0.66)],
    panes: &[
        [(2.12, 1.16), (2.98, 1.17), (2.98, 1.53), (2.56, 1.51)],
        [(3.06, 1.17), (3.84, 1.22), (3.84, 1.5), (3.06, 1.54)],
        [(3.9, 1.225), (4.34, 1.32), (4.24, 1.41), (3.9, 1.48)],
    ],
    frames: [0.045, 0.06],
    doors: &[1.72, 3.02, 3.94],
    rims: Rims::Spokes(5),
    // Black, with yellow seams, two screens above each other and a high tunnel.
    inside: Inside {
        cowl: Cowl::Twin,
        dials: (0.055, 0.145),
        helm: helm(0.18, 0.021, &[180.0, 95.0, -95.0], 0.05, 0.052),
        seats: Seats::Shell,
        lever: Lever::Automatic,
        dash: [0.06, 0.06, 0.065],
        band: [0.14, 0.14, 0.15],
        lining: [0.12, 0.12, 0.125],
        seat: [0.1, 0.1, 0.105],
        leather: true,
        bright: YELLOW,
        tunnel: 0.38,
        inlays: &[
            Inlay::Vent((-0.6, 0.11), (0.1, 0.045)),
            Inlay::Screen((0.05, 0.11), (0.2, 0.07), [0.28, 0.2, 0.03]),
            Inlay::Screen((0.05, 0.205), (0.18, 0.06), [0.06, 0.14, 0.22]),
            Inlay::Vent((0.25, 0.11), (0.1, 0.045)),
            Inlay::Vent((0.57, 0.11), (0.1, 0.045)),
            Inlay::Plate((0.42, 0.155), (0.36, 0.008), YELLOW),
        ],
        ..Inside::PLAIN
    },
    paint: [0.86, 0.6, 0.03],
    accent: [0.05, 0.05, 0.055],
    lamps: (0.66, 0.75),
    details: &[
        // Everything below the lamps is mouth: a wide one, with six corners, and
        // ducts beside it that blades cut into a Y.
        (FrontBumper, plate(Front, &[(-0.42, 0.36), (0.42, 0.36), (0.55, 0.5), (0.4, 0.68), (-0.4, 0.68), (-0.55, 0.5)], 0.014, Black)),
        (FrontBumper, row(3, [0.0, 0.08, 0.0], &plate(Front, &rect(-0.42, 0.43, 0.42, 0.44), 0.024, Plain([0.25, 0.25, 0.26])))),
        (FrontBumper, plate(Front, &[(0.5, 0.36), (0.88, 0.36), (0.9, 0.64), (0.8, 0.67), (0.5, 0.64), (0.62, 0.5)], 0.014, Black)),
        (FrontBumper, plate(Front, &[(0.5, 0.56), (0.52, 0.52), (0.74, 0.47), (0.9, 0.56), (0.9, 0.6), (0.74, 0.51)], 0.045, Paint)),
        (FrontBumper, plate(Front, &[(0.72, 0.36), (0.77, 0.36), (0.77, 0.49), (0.72, 0.49)], 0.045, Paint)),
        (FrontBumper, slab(&[(0.0, 0.29), (0.3, 0.29), (0.3, 0.34), (0.02, 0.34)], (-0.62, 0.62), Black)),
        // Slim lamps.
        (FrontBumper, plate(Front, &[(0.47, 0.71), (0.86, 0.72), (0.88, 0.83), (0.74, 0.82), (0.45, 0.76)], 0.012, Black)),
        (FrontBumper, plate(Front, &[(0.5, 0.722), (0.84, 0.735), (0.85, 0.8), (0.74, 0.795), (0.5, 0.75)], 0.026, HeadLamp)),
        (FrontBumper, plate(Side, &[(0.34, 0.7), (0.46, 0.72), (0.46, 0.75), (0.34, 0.74)], 0.008, AMBER)),
        // The bonnet: a raised middle with sharp edges and two slots.
        (Part::Bonnet, slab(&[(0.3, 0.88), (0.42, 0.965), (0.7, 1.03), (1.5, 1.14), (1.52, 1.08)], (-0.38, 0.38), Paint)),
        (Part::Bonnet, plate(Top, &[(0.56, 0.62), (0.7, 0.66), (0.72, 1.0), (0.66, 0.96)], 0.01, Black)),
        (Shell, block([0.0, 1.115, 1.56], [1.2, 0.02, 0.07], Black)),
        // The slanting vent behind the front wheel, posts, handles and sills.
        (Shell, plate(Side, &[(1.44, 0.62), (1.58, 0.62), (1.72, 0.93), (1.6, 0.93)], 0.03, Black)),
        (Shell, plate(Side, &[(1.53, 0.7), (1.57, 0.7), (1.67, 0.92), (1.63, 0.92)], 0.04, Paint)),
        (Shell, plate(Side, &[(2.99, 1.16), (3.05, 1.16), (3.05, 1.55), (2.99, 1.55)], 0.004, Black)),
        (Shell, plate(Side, &[(3.845, 1.215), (3.895, 1.22), (3.895, 1.49), (3.845, 1.51)], 0.004, Black)),
        (Shell, plate(Side, &rect(2.8, 0.98, 2.98, 1.015), 0.02, Paint)),
        (Shell, plate(Side, &rect(3.72, 0.98, 3.9, 1.015), 0.02, Paint)),
        (Shell, slab(&[(1.46, 0.24), (3.52, 0.24), (3.52, 0.34), (1.46, 0.31)], (0.82, 0.99), Black)),
        // The tail: a black band with lamps like a Y, the gate's lip, and four
        // pipes in a black tray.
        (Shell, plate(Rear, &rect(0.36, 0.86, 0.88, 1.03), 0.012, Black)),
        (Shell, slab(&rect(5.0, 0.86, 5.105, 1.03), (-0.37, 0.37), Black)),
        (Shell, plate(Rear, &[(0.4, 0.93), (0.66, 0.93), (0.86, 0.87), (0.86, 0.9), (0.72, 0.95), (0.86, 0.99), (0.86, 1.02), (0.66, 0.965), (0.4, 0.965)], 0.026, TailLamp)),
        (Part::Wing, slab(&[(4.2, 1.51), (4.3, 1.52), (4.56, 1.48), (4.54, 1.455), (4.34, 1.47)], (-0.52, 0.52), Paint)),
        (Part::Wing, slab(&[(4.86, 1.19), (4.92, 1.225), (5.12, 1.225), (5.06, 1.16)], (-0.72, 0.72), Paint)),
        (Shell, plate(Rear, &rect(-0.27, 0.68, 0.27, 0.79), 0.02, PLATE)),
        (RearBumper, plate(Rear, &[(-0.66, 0.3), (0.66, 0.3), (0.84, 0.44), (0.7, 0.58), (-0.7, 0.58), (-0.84, 0.44)], 0.03, Black)),
        (RearBumper, row(5, [0.13, 0.0, 0.0], &slab(&[(5.0, 0.32), (5.15, 0.34), (5.12, 0.44), (5.0, 0.44)], (-0.27, -0.25), DARK))),
        (Shell, row(2, [0.12, 0.0, 0.0], &drum([0.5, 0.41, 4.85], [0.5, 0.41, 5.18], 0.05, Chrome))),
    ],
    decals: &[
        paint(Side, &rect(0.0, 0.2, 5.2, 0.42), [0.05, 0.05, 0.055]),
        paint(Side, &[(0.48, 0.3), (0.5, 0.65), (0.75, 0.9), (1.23, 0.9), (1.48, 0.65), (1.5, 0.3)], [0.05, 0.05, 0.055]),
        paint(Side, &[(3.48, 0.3), (3.5, 0.65), (3.75, 0.9), (4.23, 0.9), (4.48, 0.65), (4.5, 0.3)], [0.05, 0.05, 0.055]),
    ],
    ..Blueprint::PLAIN
};

/// After the Jeep Wrangler of 1997, without its top. With its bumper and the
/// spare wheel it is 3.88 m long.
#[rustfmt::skip]
const BURR: Blueprint = Blueprint {
    long: 3.5,
    wide: 1.69,
    high: 1.72,
    axles: [0.5, 2.873],
    wheel: [0.385, 0.24],
    tuck: 0.0,
    ride: 0.5,
    deck: &[(0.0, 1.0), (0.04, 1.03), (1.22, 1.08), (1.5, 1.05), (1.7, 1.02), (3.5, 1.02)],
    crown: 0.015,
    plan: &[(0.0, 0.52), (1.14, 0.6), (1.3, 0.73), (3.5, 0.74)],
    section: &[(0.0, 0.01), (0.1, 0.0), (0.92, 0.0), (1.0, 0.025)],
    nose: &[(0.5, 0.0), (1.0, 0.03)],
    corners: [0.02, 0.02],
    arch: 0.41,
    flare: [0.0, 0.0],
    square: true,
    screens: [1.3, 2.5],
    roof: &[(1.5, 1.7)],
    roof_plan: &[(1.3, 0.62)],
    doors: &[1.42, 2.2],
    cabin: Cabin::Open,
    rims: Rims::Spokes(5),
    // Grey plastic that water may run over: round vents, small dials, a handle.
    inside: Inside {
        cowl: Cowl::Wide,
        dials: (0.05, 0.125),
        helm: helm(0.185, 0.016, &[180.0, 88.0, -88.0], 0.045, 0.062),
        lever: Lever::Long,
        dash: [0.17, 0.17, 0.18],
        band: [0.21, 0.21, 0.22],
        seat: [0.42, 0.28, 0.16],
        bright: [0.05, 0.05, 0.055],
        tunnel: 0.16,
        inlays: &[
            Inlay::RoundVent((0.0, 0.115), 0.035),
            Inlay::RoundVent((0.1, 0.115), 0.035),
            Inlay::RoundVent((0.55, 0.115), 0.035),
            Inlay::Grip((0.33, 0.11), 0.26),
            Inlay::Plate((0.05, 0.18), (0.2, 0.05), BLACK),
            Inlay::Knobs((0.05, 0.225), 3, 0.055),
            Inlay::Plate((0.36, 0.2), (0.3, 0.065), [0.15, 0.15, 0.16]),
        ],
        ..Inside::PLAIN
    },
    paint: [0.78, 0.2, 0.02],
    accent: [0.035, 0.035, 0.04],
    lamps: (0.4, 0.86),
    details: &[
        // A plain girder for a bumper.
        (FrontBumper, slab(&rect(-0.16, 0.56, -0.02, 0.69), (-0.66, 0.66), Black)),
        (FrontBumper, slab(&rect(-0.04, 0.58, 0.2, 0.66), (0.28, 0.36), Black)),
        (FrontBumper, lamp(Front, (0.44, 0.73), 0.05, 0.1, HeadLamp)),
        // Seven slots between round lamps.
        (Shell, row(7, [0.078, 0.0, 0.0], &plate(Front, &rect(-0.257, 0.73, -0.211, 0.97), 0.006, Black))),
        (Shell, lamp(Front, (0.4, 0.87), 0.092, 0.03, HeadLamp)),
        // Wings that stand free of the bonnet, with the indicators on their ends.
        (Shell, slab(&[(-0.02, 0.79), (0.04, 0.86), (0.92, 0.88), (1.02, 0.85), (1.27, 0.5), (1.2, 0.5), (0.97, 0.81), (0.9, 0.83), (0.06, 0.81), (0.0, 0.76)], (0.5, 0.845), Paint)),
        (Shell, block([0.68, 0.795, -0.01], [0.16, 0.06, 0.03], AMBER)),
        (Shell, slab(&[(0.0, 0.76), (0.06, 0.82), (0.92, 0.84), (1.0, 0.81), (1.23, 0.48), (1.2, 0.47), (0.97, 0.77), (0.9, 0.79), (0.07, 0.77), (0.02, 0.74)], (0.8, 0.875), Black)),
        // Black arches at the rear.
        (Shell, slab(&[(2.36, 0.5), (2.5, 0.83), (2.58, 0.88), (3.18, 0.88), (3.26, 0.83), (3.4, 0.56), (3.36, 0.55), (3.2, 0.79), (3.14, 0.83), (2.62, 0.83), (2.54, 0.79), (2.41, 0.49)], (0.72, 0.875), Black)),
        // Latches and hinges.
        (Part::Bonnet, block([0.585, 0.99, 0.95], [0.03, 0.1, 0.04], Black)),
        (Part::Bonnet, block([0.0, 1.075, 0.4], [0.3, 0.02, 0.05], Black)),
        (Shell, block([0.0, 1.095, 1.18], [1.0, 0.02, 0.06], Black)),
        (Shell, row(2, [0.0, 0.24, 0.0], &plate(Side, &rect(1.36, 0.68, 1.5, 0.72), 0.02, Paint))),
        (Shell, plate(Side, &rect(2.02, 0.87, 2.16, 0.92), 0.02, Black)),
        (Shell, slab(&rect(1.32, 0.44, 2.38, 0.5), (0.66, 0.82), Black)),
        // The frame of the windscreen, thick enough to be seen from the side.
        (Shell, slab(&[(1.27, 1.06), (1.35, 1.06), (1.54, 1.71), (1.48, 1.71)], (0.625, 0.65), Paint)),
        // The cage: a hoop behind the seats, bars to the windscreen and the tail.
        (Shell, tube(&[[-0.63, 0.95, 2.36], [-0.62, 1.58, 2.34], [-0.52, 1.68, 2.33], [0.52, 1.68, 2.33], [0.62, 1.58, 2.34], [0.63, 0.95, 2.36]], 0.035, Black)),
        (Shell, tube(&[[0.59, 1.64, 2.33], [0.59, 1.67, 1.55]], 0.028, Black)),
        (Shell, tube(&[[0.58, 1.65, 2.33], [0.6, 1.56, 2.8], [0.62, 1.0, 3.3]], 0.03, Black)),
        // The top folded away under a black cover.
        (Shell, slab(&[(2.62, 1.0), (2.66, 1.06), (3.42, 1.06), (3.48, 1.0)], (-0.68, 0.68), Black)),
        // The tail: the spare wheel, and square lamps.
        (RearBumper, slab(&rect(3.48, 0.52, 3.6, 0.63), (-0.72, 0.72), Black)),
        (Shell, drum([0.0, 0.98, 3.5], [0.0, 0.98, 3.72], 0.37, Black)),
        (Shell, drum([0.0, 0.98, 3.71], [0.0, 0.98, 3.735], 0.22, Plain([0.5, 0.5, 0.51]))),
        (Shell, drum([0.0, 0.98, 3.72], [0.0, 0.98, 3.745], 0.07, Black)),
        (Shell, plate(Rear, &rect(0.52, 0.72, 0.7, 0.94), 0.05, Black)),
        (Shell, plate(Rear, &rect(0.535, 0.79, 0.685, 0.925), 0.06, TailLamp)),
        (Shell, plate(Rear, &rect(0.535, 0.73, 0.685, 0.78), 0.06, Plain([0.75, 0.75, 0.75]))),
        (Shell, plate(Rear, &rect(-0.7, 0.55, -0.4, 0.68), 0.03, PLATE)),
        (Shell, drum([0.5, 0.42, 3.1], [0.5, 0.42, 3.55], 0.03, Chrome)),
        (Shell, block([0.75, 0.42, 3.42], [0.22, 0.28, 0.015], Black)),
    ],
    ..Blueprint::PLAIN
};
