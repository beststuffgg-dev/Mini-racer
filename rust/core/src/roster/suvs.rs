//! SUVs: tall and heavy, and at home where the road ends.

use super::*;
use crate::blueprint::Line;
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
    car("packhorse", "Packhorse", Class::Suv,
        Look { long: 4.85, high: 1.96, wheelbase: 2.85, paint: SAND, accent: BROWN, wheel: 0.4, ride: 0.46, nose: 1.08, cowl: 1.22, tail: 1.22, roof: 0.84, screen: [0.25, 0.32, 0.93, 0.98],
            style: Style { head: HeadLamps::Twin, side_steps: true, mudflaps: true, rims: Rims::Steel, ..SUV.style }, ..SUV },
        Drive { mass: 2180.0, horsepower: 290.0, redline: 5000.0, grip: 1.34, travel: 0.37, stiff: 0.88, drag: 1.0, top: 185.0, ..SUV_DRIVE }),
    car("escarp", "Escarp Coupe", Class::Suv,
        Look { long: 4.75, wide: 1.96, high: 1.66, ride: 0.34, wheel: 0.38, tread: 0.14, nose: 0.94, cowl: 1.1, tail: 1.16, paint: RED, accent: BLACK, screen: [0.27, 0.41, 0.66, 0.94], flare: 0.05,
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, wing: Wing::Lip, roof_rack: false, rims: Rims::Spokes(5), ..SUV.style }, ..SUV },
        Drive { mass: 1980.0, horsepower: 450.0, redline: 6800.0, pull: Pull::Even, grip: 1.5, downforce: 0.6, brakes: 15.4, travel: 0.25, stiff: 1.2, drag: 0.74, top: 260.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("grizzle", "Grizzle", Class::Suv,
        Look { long: 4.5, wide: 2.02, high: 1.94, ride: 0.52, wheel: 0.44, tread: 0.155, flare: 0.07, wheelbase: 2.75, paint: GREY, accent: YELLOW, nose: 1.12, cowl: 1.24, tail: 1.24, screen: [0.3, 0.38, 0.88, 0.96], overhang: 0.76,
            style: Style { head: HeadLamps::Round, spare: true, side_steps: true, mudflaps: true, ..SUV.style }, ..SUV },
        Drive { mass: 2120.0, horsepower: 380.0, redline: 5600.0, grip: 1.42, travel: 0.4, stiff: 0.95, drag: 1.0, top: 200.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("outfell", "Outfell RS", Class::Suv,
        Look { long: 4.55, wide: 1.94, high: 1.6, ride: 0.3, wheel: 0.375, tread: 0.145, flare: 0.05, nose: 0.88, cowl: 1.04, tail: 1.1, paint: BLUE, accent: YELLOW, screen: [0.29, 0.42, 0.84, 0.97],
            style: Style { hood: Hood::Vents, wing: Wing::Rally, stripes: Stripes::Sills, roof_rack: false, head: HeadLamps::Slim, rims: Rims::Spokes(7), ..SUV.style }, ..SUV },
        Drive { mass: 1890.0, horsepower: 530.0, redline: 6800.0, pull: Pull::Even, grip: 1.56, downforce: 0.9, brakes: 16.4, travel: 0.22, stiff: 1.35, drag: 0.74, top: 275.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("burr", "Burr", Class::Suv,
        Look { long: 3.6, wide: 1.66, high: 1.66, ride: 0.4, wheel: 0.37, wheelbase: 2.35, overhang: 0.52, paint: YELLOW, accent: BLACK, nose: 0.98, cowl: 1.06, tail: 1.0, screen: [0.34, 0.41, 0.6, 0.62], doors: &[0.3],
            style: Style { cabin: Cabin::Open, head: HeadLamps::Round, spare: true, mudflaps: true, rims: Rims::Spokes(6), roof_rack: false, ..SUV.style }, ..SUV },
        Drive { mass: 1240.0, horsepower: 210.0, redline: 5800.0, grip: 1.4, travel: 0.38, drag: 0.95, top: 180.0, ..SUV_DRIVE }),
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
        (Shell, plate(Side, &rect(2.42, 1.03, 2.58, 1.07), 0.02, Black)),
        (Shell, plate(Side, &rect(3.3, 1.03, 3.46, 1.07), 0.02, Black)),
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
    screens: [1.22, 3.56],
    roof: &[(1.42, 1.9), (1.5, 1.96), (2.4, 1.99), (3.52, 1.97)],
    roof_plan: &[(1.4, 0.67), (3.5, 0.67)],
    waist: &[(0.0, 0.755)],
    panes: &[
        [(1.42, 1.25), (2.13, 1.25), (2.13, 1.78), (1.53, 1.78)],
        [(2.42, 1.33), (3.3, 1.33), (3.3, 1.74), (2.42, 1.74)],
    ],
    frames: [0.06, 0.16],
    doors: &[1.28, 2.24],
    rims: Rims::Steel,
    paint: [0.3, 0.4, 0.3],
    accent: [0.8, 0.79, 0.72],
    lamps: (0.62, 0.92),
    details: &[
        // A steel girder for a bumper.
        (FrontBumper, slab(&rect(-0.16, 0.6, -0.02, 0.74), (-0.86, 0.86), Black)),
        // The grille between the lamps stands back in the real one: here it is black.
        (FrontBumper, plate(Front, &rect(-0.42, 0.76, 0.42, 1.09), 0.012, Black)),
        (FrontBumper, row(6, [0.0, 0.044, 0.0], &plate(Front, &rect(-0.37, 0.8, 0.37, 0.815), 0.024, DARK))),
        (FrontBumper, plate(Front, &rect(0.47, 0.77, 0.78, 1.08), 0.012, Black)),
        (FrontBumper, lamp(Front, (0.61, 0.93), 0.1, 0.035, HeadLamp)),
        (FrontBumper, drum([0.735, 1.035, 0.02], [0.735, 1.035, -0.035], 0.036, AMBER)),
        (FrontBumper, drum([0.735, 0.82, 0.02], [0.735, 0.82, -0.035], 0.036, HeadLamp)),
        // The bonnet lies on top of the wings.
        (Part::Bonnet, slab(&[(0.03, 1.15), (0.06, 1.2), (1.16, 1.245), (1.16, 1.19)], (-0.6, 0.6), Paint)),
        (Part::Bonnet, slab(&[(0.12, 1.2), (0.16, 1.225), (1.1, 1.26), (1.12, 1.24)], (-0.38, 0.38), Paint)),
        (Shell, plate(Top, &rect(0.64, 0.55, 0.76, 1.05), 0.008, DARK)),
        // Flaps under the windscreen, hinges, handles and the vent in the wing.
        (Shell, block([0.36, 1.235, 1.2], [0.5, 0.05, 0.03], Black)),
        (Shell, plate(Side, &rect(0.72, 1.02, 1.0, 1.12), 0.008, Black)),
        (Shell, row(2, [0.0, 0.26, 0.0], &plate(Side, &rect(1.22, 0.84, 1.42, 0.875), 0.018, Black))),
        (Shell, plate(Side, &rect(2.06, 1.06, 2.2, 1.11), 0.02, Black)),
        (Shell, plate(Side, &rect(0.0, 1.17, 3.58, 1.185), 0.008, Plain([0.4, 0.42, 0.4]))),
        (Shell, plate(Side, &rect(1.08, 0.56, 2.42, 0.62), 0.01, Black)),
        (Shell, slab(&rect(1.2, 0.44, 2.2, 0.48), (0.7, 0.92), Black)),
        // Panes in the edges of the roof.
        (Shell, plate(Side, &[(1.44, 1.82), (3.53, 1.82), (3.51, 1.935), (2.4, 1.95), (1.5, 1.925)], 0.006, Accent)),
        (Shell, plate(Rear, &[(-0.66, 1.82), (0.66, 1.82), (0.65, 1.925), (0.3, 1.955), (-0.3, 1.955), (-0.65, 1.925)], 0.002, Accent)),
        (Shell, plate(Side, &rect(2.45, 1.83, 3.27, 1.9), 0.012, Glass)),
        // The gutter around the roof.
        (Shell, slab(&rect(1.44, 1.8, 3.54, 1.82), (0.68, 0.72), Accent)),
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
    paint: [0.07, 0.17, 0.3],
    accent: [0.4, 0.4, 0.41],
    lamps: (0.63, 0.88),
    details: &[
        (FrontBumper, bumper(Front, &[(0.52, 0.02), (0.54, 0.1), (0.68, 0.1), (0.7, 0.02)], 0.34, Black)),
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
        (Shell, plate(Top, &rect(-0.6, 1.13, 0.6, 1.19), 0.012, Black)),
        // The groove along the sides, a strip below it, and the handles.
        (Shell, plate(Side, &rect(1.28, 0.985, 4.34, 0.997), 0.005, Black)),
        (Shell, plate(Side, &rect(1.22, 0.7, 2.82, 0.735), 0.014, Black)),
        (Shell, plate(Side, &rect(3.76, 0.7, 4.3, 0.735), 0.014, Black)),
        (Shell, plate(Side, &rect(2.02, 1.01, 2.17, 1.045), 0.018, Black)),
        (Shell, plate(Side, &rect(2.82, 1.01, 2.97, 1.045), 0.018, Black)),
        (Shell, slab(&rect(1.22, 0.42, 2.83, 0.5), (0.72, 0.85), Black)),
        // Dark posts, so that the roof floats.
        (Shell, plate(Side, &[(2.205, 1.14), (2.265, 1.14), (2.265, 1.705), (2.205, 1.705)], 0.004, Black)),
        (Shell, plate(Side, &[(2.985, 1.14), (3.045, 1.14), (3.045, 1.705), (2.985, 1.705)], 0.004, Black)),
        (Shell, plate(Side, &[(4.03, 1.13), (4.27, 1.13), (4.08, 1.7), (3.89, 1.7)], 0.004, Black)),
        // The tail: upright lamps and the split gate.
        (RearBumper, bumper(Rear, &[(0.52, 0.02), (0.54, 0.1), (0.68, 0.1), (0.7, 0.02)], 0.4, Black)),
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
    paint: [0.42, 0.04, 0.04],
    accent: [0.3, 0.3, 0.3],
    lamps: (0.6, 0.73),
    details: &[
        (FrontBumper, bumper(Front, &[(0.3, 0.01), (0.34, 0.06), (0.54, 0.075), (0.59, 0.01)], 0.4, Accent)),
        (FrontBumper, plate(Front, &rect(-0.36, 0.36, 0.36, 0.5), 0.075, Black)),
        // Large fog lamps in the bumper.
        (FrontBumper, plate(Front, &rect(0.42, 0.35, 0.7, 0.52), 0.07, Black)),
        (FrontBumper, lamp(Front, (0.56, 0.435), 0.075, 0.09, HeadLamp)),
        // Lamps and grille.
        (FrontBumper, plate(Front, &[(-0.36, 0.64), (0.36, 0.64), (0.38, 0.795), (-0.38, 0.795)], 0.014, Black)),
        (FrontBumper, row(3, [0.0, 0.045, 0.0], &plate(Front, &rect(-0.35, 0.66, 0.35, 0.675), 0.026, Plain([0.35, 0.35, 0.36])))),
        (FrontBumper, plate(Front, &[(0.39, 0.635), (0.8, 0.645), (0.79, 0.8), (0.4, 0.8)], 0.012, Black)),
        (FrontBumper, plate(Front, &[(0.405, 0.65), (0.69, 0.655), (0.69, 0.788), (0.41, 0.788)], 0.024, HeadLamp)),
        (FrontBumper, plate(Front, &[(0.7, 0.655), (0.79, 0.66), (0.78, 0.788), (0.7, 0.788)], 0.024, AMBER)),
        (FrontBumper, plate(Side, &[(0.12, 0.655), (0.3, 0.67), (0.26, 0.785), (0.12, 0.785)], 0.01, AMBER)),
        // The scoop.
        (Part::Bonnet, slab(&[(0.62, 0.95), (0.6, 1.025), (0.72, 1.045), (1.12, 1.02), (1.14, 0.99)], (-0.27, 0.27), Paint)),
        (Part::Bonnet, plate(Front, &[(-0.24, 0.97), (0.24, 0.97), (0.24, 1.015), (-0.24, 1.015)], -0.59, Black)),
        (Shell, plate(Top, &rect(-0.62, 1.2, 0.62, 1.27), 0.008, Black)),
        // Grey plastic below, handles, rails on the roof.
        (Shell, plate(Side, &rect(1.31, 0.37, 3.03, 0.53), 0.014, Accent)),
        (Shell, plate(Side, &rect(2.24, 0.88, 2.4, 0.92), 0.018, Paint)),
        (Shell, plate(Side, &rect(3.1, 0.89, 3.26, 0.93), 0.018, Paint)),
        (Shell, plate(Side, &[(2.43, 1.06), (2.49, 1.06), (2.49, 1.5), (2.43, 1.5)], 0.004, Black)),
        (Shell, plate(Side, &[(3.29, 1.07), (3.36, 1.07), (3.36, 1.5), (3.29, 1.5)], 0.004, Black)),
        (Shell, slab(&rect(2.1, 1.605, 4.0, 1.63), (0.545, 0.575), DARK)),
        (Shell, row(3, [0.0, 0.0, 0.89], &block([0.56, 1.585, 2.16], [0.035, 0.06, 0.12], DARK))),
        // The tail.
        (RearBumper, bumper(Rear, &[(0.3, 0.01), (0.34, 0.07), (0.56, 0.085), (0.6, 0.01)], 0.42, Accent)),
        (RearBumper, plate(Rear, &rect(-0.27, 0.42, 0.27, 0.53), 0.088, PLATE)),
        (Shell, plate(Rear, &[(0.56, 0.66), (0.81, 0.66), (0.79, 1.0), (0.6, 1.0)], 0.01, Black)),
        (Shell, plate(Rear, &[(0.575, 0.67), (0.8, 0.67), (0.795, 0.81), (0.585, 0.81)], 0.022, TailLamp)),
        (Shell, plate(Rear, &[(0.585, 0.815), (0.795, 0.815), (0.79, 0.885), (0.595, 0.885)], 0.022, AMBER)),
        (Shell, plate(Rear, &[(0.595, 0.89), (0.79, 0.89), (0.782, 0.99), (0.607, 0.99)], 0.022, TailLamp)),
        (Shell, plate(Side, &[(4.26, 0.67), (4.42, 0.67), (4.4, 0.99), (4.31, 0.99)], 0.01, TailLamp)),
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
    paint: [0.68, 0.76, 0.1],
    accent: [0.03, 0.03, 0.035],
    lamps: (0.57, 0.87),
    details: &[
        // Black bumpers with cut corners.
        (FrontBumper, bumper(Front, &[(0.47, 0.0), (0.52, 0.08), (0.68, 0.11), (0.73, 0.01)], 0.26, DARK)),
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
        (Shell, plate(Side, &rect(1.98, 0.96, 2.13, 1.0), 0.018, Black)),
        (Shell, plate(Side, &rect(1.15, 0.43, 2.44, 0.51), 0.012, DARK)),
        (Shell, plate(Side, &[(2.15, 1.15), (2.25, 1.15), (2.25, 1.61), (2.15, 1.61)], 0.004, Black)),
        // The tail: the spare wheel, and lamps in the bumper.
        (RearBumper, bumper(Rear, &[(0.47, 0.0), (0.5, 0.07), (0.7, 0.09), (0.73, 0.01)], 0.2, DARK)),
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
