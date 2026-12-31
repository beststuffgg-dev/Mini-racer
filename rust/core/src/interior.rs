//! The inside of a car, built from the same measurements as its body.
//!
//! Every car gets a dashboard, dials, seats and doors to fit. What they are
//! made of follows from what kind of car it is.

mod doors;

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use crate::cabin::{foot_at, roof_at, windows};
use crate::car_model::{CarPart, Material, Part, mirrored};
use crate::car_shape::{BodyShape, Cabin};
use crate::lerp;
use crate::mesh::{Colour, Mesh, UNIT_SQUARE};

/// How far a needle turns to either side of upright.
pub const SWEEP: f32 = 2.2;

/// Where the driver sits, and what they hold and read.
#[derive(Clone, Copy, Debug)]
pub struct Cockpit {
    pub head: Vec3,
    /// Where the camera is while the driver looks out.
    pub eye: Vec3,
    /// Middle of the steering wheel, and how far its top leans away.
    pub wheel: Vec3,
    pub wheel_lean: f32,
    pub wheel_radius: f32,
    /// Middle of the rev counter and the speedometer.
    pub dials: [Vec3; 2],
    pub dial_lean: f32,
    pub dial_radius: f32,
}

impl Cockpit {
    pub fn of(shape: &BodyShape) -> Cockpit {
        if shape.style.cabin == Cabin::Single {
            return Cockpit {
                head: Vec3::new(0.0, 0.86, 0.02),
                eye: Vec3::new(0.0, 0.86, 0.02),
                wheel: Vec3::new(0.0, 0.69, -0.36),
                wheel_lean: 0.3,
                wheel_radius: 0.12,
                dials: [-0.045, 0.045].map(|x| Vec3::new(x, 0.725, -0.45)),
                dial_lean: 0.5,
                dial_radius: 0.036,
            };
        }
        let cowl = shape.cowl_height;
        let headroom = shape.roof_height - cowl;
        let back = (shape.roof_front + 0.24).max(shape.screen_base + 0.72);
        let x = -0.36_f32.min(shape.half_width * 0.42);
        let head = Vec3::new(
            x,
            cowl + (headroom * 0.6).min(headroom - 0.155).min(0.31),
            back,
        );
        let dash = back - 0.55;
        Cockpit {
            head,
            // Close to the windscreen, or a low roof would hide the road.
            eye: head - Vec3::new(0.0, 0.03, 0.2),
            wheel: Vec3::new(x, cowl - 0.1, dash + 0.12),
            wheel_lean: 0.4,
            wheel_radius: 0.18,
            dials: [-0.07, 0.07].map(|side| Vec3::new(x + side, cowl - 0.005, dash - 0.015)),
            dial_lean: 0.45,
            dial_radius: 0.056,
        }
    }

    /// The rear edge of the dashboard.
    fn dash(&self) -> f32 {
        self.wheel.z - 0.12
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Bare metal, a cage and thin seats.
    Race,
    /// Wood and leather.
    Classic,
    Road,
}

// What something inside is covered in, as the shader knows it. It takes the
// place of a colour's alpha until the meshes are done.
const HARD: f32 = 1.0;
const CLOTH: f32 = 2.0;
const LEATHER: f32 = 3.0;
const CARPET: f32 = 4.0;

/// The same colour and cover, `by` as bright.
fn shaded([r, g, b, cover]: Colour, by: f32) -> Colour {
    [r * by, g * by, b * by, cover]
}

/// Tells the shader what everything is covered in.
fn cover(mesh: &mut Mesh) {
    for (uv, colour) in mesh.uvs.iter_mut().zip(&mesh.colours) {
        *uv = Vec2::new(colour[3], 0.0);
    }
}

/// The colours inside, and what the car is fitted out for.
#[derive(Clone, Copy)]
struct Fittings {
    kind: Kind,
    /// Dashboard, pillars and roof.
    dark: Colour,
    lining: Colour,
    seat: Colour,
    /// Stitching, inlays and the cage.
    bright: Colour,
    /// Which of a few layouts, so that no class has one dashboard for all.
    layout: usize,
}

impl Fittings {
    fn of(shape: &BodyShape) -> Fittings {
        let style = &shape.style;
        let kind = if style.number.is_some() {
            Kind::Race
        } else if style.chrome {
            Kind::Classic
        } else {
            Kind::Road
        };
        let layout = (shape.half_width * 1000.0 + shape.roof_height * 700.0 - shape.front * 300.0)
            .round() as usize;
        let [r, g, b] = shape.accent;
        // Neither black on black nor glaring in the sun.
        let most = r.max(g).max(b).max(0.05);
        let bright = [r, g, b].map(|c| (c / most * 0.62 + 0.12).min(0.72));
        let bright = [bright[0], bright[1], bright[2], 1.0];
        let leathers = [
            [0.45, 0.26, 0.14, LEATHER],
            [0.48, 0.13, 0.1, LEATHER],
            [0.6, 0.51, 0.38, LEATHER],
            [0.2, 0.26, 0.33, LEATHER],
        ];
        let cloths = [
            [0.28, 0.28, 0.31, CLOTH],
            [0.38, 0.35, 0.31, CLOTH],
            [0.22, 0.28, 0.36, CLOTH],
        ];
        match kind {
            Kind::Race => Fittings {
                kind,
                dark: [0.2, 0.2, 0.215, 1.0],
                lining: [0.42, 0.43, 0.45, CLOTH],
                seat: [0.17, 0.17, 0.18, CLOTH],
                bright,
                layout,
            },
            Kind::Classic => Fittings {
                kind,
                dark: [0.25, 0.2, 0.165, 1.0],
                lining: [0.62, 0.57, 0.48, CLOTH],
                seat: leathers[layout % leathers.len()],
                bright: [0.5, 0.27, 0.13, 1.0],
                layout,
            },
            Kind::Road => Fittings {
                kind,
                dark: [0.22, 0.22, 0.235, 1.0],
                lining: [0.5, 0.49, 0.47, CLOTH],
                seat: cloths[layout % cloths.len()],
                bright,
                layout,
            },
        }
    }
}

#[derive(Default)]
struct Meshes {
    trim: Mesh,
    metal: Mesh,
    lit: Mesh,
}

impl Meshes {
    fn block(&mut self, at: Vec3, size: Vec3, lean: f32, colour: Colour) {
        self.trim
            .cuboid(at, size, Quat::from_rotation_x(lean), colour);
    }

    /// A strip from side to side along a line of heights, given as (z, y) from
    /// front to back over the top.
    fn strip(&mut self, line: &[(f32, f32)], from: f32, to: f32, colour: Colour) {
        for pair in line.windows(2) {
            let [(z, y), (next_z, next_y)] = [pair[0], pair[1]];
            let face = [
                Vec3::new(from, y, z),
                Vec3::new(to, y, z),
                Vec3::new(to, next_y, next_z),
                Vec3::new(from, next_y, next_z),
            ];
            let out = Vec3::new(0.0, next_z - z, y - next_y);
            self.trim.quad(face, UNIT_SQUARE, colour, out);
        }
    }
}

/// Everything inside that does not move, or nothing where it is all part of
/// the body.
pub fn interior(shape: &BodyShape) -> CarPart {
    let mut meshes = Meshes::default();
    let (cockpit, fittings) = (Cockpit::of(shape), Fittings::of(shape));
    match shape.style.cabin {
        Cabin::Single => tub(&cockpit, &fittings, &mut meshes),
        Cabin::Open => {
            let half = shape.half_width - 0.17;
            dashboard(shape, &cockpit, &fittings, half, &mut meshes);
        }
        Cabin::Closed | Cabin::Pickup => {
            let half = foot_at(shape, shape.screen_base)
                .x
                .min(foot_at(shape, cockpit.dash()).x)
                - 0.03;
            dashboard(shape, &cockpit, &fittings, half, &mut meshes);
            lining(shape, &fittings, &mut meshes);
            doors::doors(shape, &cockpit, &fittings, &mut meshes);
            seats(shape, &cockpit, &fittings, &mut meshes);
            overhead(shape, &cockpit, &fittings, &mut meshes);
            if fittings.kind == Kind::Race {
                cage(shape, &cockpit, &fittings, &mut meshes);
            }
        }
    }
    dials(&cockpit, &fittings, &mut meshes);
    cover(&mut meshes.trim);
    CarPart {
        part: Part::Interior,
        surfaces: vec![
            (Material::Plastic, meshes.trim),
            (Material::Metal, meshes.metal),
            (Material::Dial, meshes.lit),
        ],
    }
}

/// The wheel's screen and the sides of a single-seater's tub.
fn tub(cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let hood = cockpit.dials[0].with_x(0.0);
    meshes.block(
        hood + Vec3::new(0.0, 0.0, -0.03),
        Vec3::new(0.24, 0.1, 0.03),
        -cockpit.dial_lean,
        fittings.dark,
    );
    for side in [-1.0, 1.0] {
        // Padding on either side of the driver's head.
        meshes.block(
            Vec3::new(side * 0.21, 0.72, 0.12),
            Vec3::new(0.05, 0.08, 0.46),
            0.0,
            fittings.bright,
        );
    }
}

fn dashboard(
    shape: &BodyShape,
    cockpit: &Cockpit,
    fittings: &Fittings,
    half: f32,
    meshes: &mut Meshes,
) {
    let (top, end) = (shape.cowl_height, cockpit.dash());
    let front = shape.screen_base + 0.05;
    let floor = shape.sill + 0.08;
    let shelf = [
        // A lip up to the glass, or the road would show below it.
        (front - 0.03, top + 0.004),
        (front, top - 0.03),
        (end - 0.09, top - 0.012),
        (end - 0.02, top - 0.03),
        (end, top - 0.075),
    ];
    let dark = fittings.dark;
    meshes.strip(&shelf, -half, half, dark);
    let face = [
        (end, top - 0.075),
        (end - 0.02, top - 0.15),
        (end - 0.04, top - 0.24),
        (end - 0.16, top - 0.34),
        // No further than the doors and the floor go.
        ((end - 0.3).max(shape.screen_base), floor),
    ];
    let wide = half.max(foot_at(shape, end).x - 0.004);
    meshes.strip(&face[..2], -wide, wide, dark);
    // The inlay: wood, bare metal or the car's second colour.
    let inlay = match fittings.kind {
        Kind::Race => [0.2, 0.2, 0.21, 1.0],
        Kind::Classic | Kind::Road => fittings.bright,
    };
    meshes.strip(&face[1..3], -wide, wide, inlay);
    meshes.strip(&face[2..], -wide, wide, dark);

    let at = |x: f32, down: f32| Vec3::new(x, top - down, end - 0.012 - 0.1 * (down - 0.075));
    let black = [0.035, 0.035, 0.04, 1.0];
    // Air vents at both ends and in the middle.
    let middle = [-0.075, 0.075];
    for x in [-half + 0.1, half - 0.1].into_iter().chain(middle) {
        if fittings.kind == Kind::Race && x.abs() < 0.2 {
            continue;
        }
        let vent = at(x, 0.112);
        meshes.block(vent, Vec3::new(0.12, 0.05, 0.02), -0.2, black);
        for k in [-1.0, 0.0, 1.0] {
            meshes.block(
                vent + Vec3::new(0.0, k * 0.014, 0.012),
                Vec3::new(0.11, 0.004, 0.006),
                0.4,
                [0.2, 0.2, 0.21, 1.0],
            );
        }
    }
    match (fittings.kind, fittings.layout % 3) {
        (Kind::Race, _) => {
            // A plate of switches and a master switch.
            meshes.block(at(0.0, 0.16), Vec3::new(0.26, 0.14, 0.02), -0.2, black);
            for k in 0..8 {
                let (x, row) = ((k % 4) as f32 * 0.055 - 0.083, (k / 4) as f32);
                let switch = at(x, 0.13 + 0.055 * row) + Vec3::Z * 0.016;
                meshes.metal.cuboid(
                    switch,
                    Vec3::new(0.008, 0.022, 0.012),
                    Quat::from_rotation_x(0.5),
                    [0.7, 0.7, 0.72, 1.0],
                );
                let lamp = if k % 3 == 0 {
                    [0.9, 0.12, 0.05, 1.0]
                } else {
                    [0.2, 0.75, 0.25, 1.0]
                };
                meshes.lit.cuboid(
                    switch + Vec3::Y * 0.019,
                    Vec3::splat(0.007),
                    Quat::IDENTITY,
                    lamp,
                );
            }
        }
        (Kind::Classic, _) => {
            // Three small dials in the wood and a glovebox.
            for k in 0..3 {
                let place = at((k as f32 - 1.0) * 0.095, 0.195) + Vec3::Z * 0.012;
                small_dial(meshes, place, 0.034);
            }
            meshes.block(
                at(half * 0.6, 0.195),
                Vec3::new(0.3, 0.07, 0.012),
                -0.2,
                shaded(fittings.bright, 0.8),
            );
        }
        (Kind::Road, layout) => {
            // A radio or a screen, and knobs below.
            let (wide, tall) = [(0.17, 0.045), (0.2, 0.08), (0.16, 0.06)][layout];
            let place = at(0.0, 0.19);
            meshes.block(
                place,
                Vec3::new(wide + 0.03, tall + 0.03, 0.02),
                -0.2,
                black,
            );
            meshes.lit.cuboid(
                place + Vec3::Z * 0.01,
                Vec3::new(wide, tall, 0.004),
                Quat::from_rotation_x(-0.2),
                [
                    [0.05, 0.16, 0.14, 1.0],
                    [0.05, 0.1, 0.2, 1.0],
                    [0.2, 0.09, 0.02, 1.0],
                ][layout],
            );
            for x in [-0.06, 0.0, 0.06] {
                let knob = Vec3::new(x, top - 0.285, end - 0.07);
                meshes.block(
                    knob,
                    Vec3::new(0.03, 0.03, 0.03),
                    -0.6,
                    [0.2, 0.2, 0.21, 1.0],
                );
            }
        }
    }
    hood(cockpit, fittings, meshes);
    console(shape, cockpit, fittings, meshes);
}

/// The cowl over the main dials.
fn hood(cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let middle = (cockpit.dials[0] + cockpit.dials[1]) / 2.0;
    let (wide, tall) = (0.155, 0.075);
    let turn = Quat::from_rotation_x(-cockpit.dial_lean);
    let steps = 8;
    let arch = |k: usize, z: f32| {
        // Straight sides under a flat curve.
        let angle = PI * k as f32 / steps as f32;
        let (up, along) = (angle.sin().max(0.0).powf(0.6), angle.cos());
        let across = along.signum() * along.abs().powf(0.6);
        middle + turn * Vec3::new(across * wide, up * tall - 0.01, z)
    };
    let (front, back) = (0.045, -0.06);
    for k in 0..steps {
        let [a, b] = [arch(k, front), arch(k + 1, front)];
        let [c, d] = [arch(k, back), arch(k + 1, back)];
        let out = (a + b) / 2.0 - middle;
        meshes.trim.quad(
            [a, b, d, c],
            UNIT_SQUARE,
            fittings.dark,
            out + Vec3::Y * 0.02,
        );
        // Its lip and the inside.
        let inner = |p: Vec3| middle + (p - middle) * 0.94;
        let lip = [a, b, inner(b), inner(a)];
        meshes
            .trim
            .quad(lip, UNIT_SQUARE, shaded(fittings.dark, 1.3), Vec3::Z);
        meshes.trim.quad(
            [inner(a), inner(b), inner(d), inner(c)],
            UNIT_SQUARE,
            fittings.dark,
            -out,
        );
    }
    let plate = [(-1.0, -0.07), (1.0, -0.07), (1.0, tall), (-1.0, tall)]
        .map(|(x, y)| middle + turn * Vec3::new(x * wide, y - 0.01, -0.012));
    let black = [0.03, 0.03, 0.034, 1.0];
    meshes.trim.quad(plate, UNIT_SQUARE, black, turn * Vec3::Z);
}

/// The tunnel between the seats, with the gear lever and the handbrake.
fn console(shape: &BodyShape, cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let floor = shape.sill + 0.08;
    let (from, to) = (cockpit.dash() - 0.12, cockpit.head.z + 0.1);
    let race = fittings.kind == Kind::Race;
    let top = floor + if race { 0.12 } else { 0.2 };
    let long = to - from;
    meshes.block(
        Vec3::new(0.0, (floor + top) / 2.0, (from + to) / 2.0),
        Vec3::new(0.2, top - floor, long),
        0.0,
        fittings.dark,
    );
    // A racing lever is long, to be near the wheel.
    let foot = Vec3::new(0.0, top, cockpit.dash() + 0.17);
    let reach = if race { 0.3 } else { 0.15 };
    let knob = foot + Vec3::new(-0.01, reach, 0.05);
    meshes
        .metal
        .tube(&[(foot, 0.009), (knob, 0.007)], 6, Vec2::ONE, STEEL);
    meshes.block(foot, Vec3::new(0.09, 0.03, 0.11), 0.0, fittings.seat);
    ball(&mut meshes.trim, knob, 0.024, fittings.bright);
    let brake = Vec3::new(0.055, top + 0.01, foot.z + if race { 0.02 } else { 0.24 });
    let grip = brake
        + if race {
            Vec3::new(0.03, 0.3, 0.04)
        } else {
            Vec3::new(0.0, 0.07, -0.17)
        };
    meshes
        .metal
        .tube(&[(brake, 0.01), (grip, 0.01)], 6, Vec2::ONE, STEEL);
    let from = brake.lerp(grip, 0.55);
    meshes
        .trim
        .tube(&[(from, 0.015), (grip, 0.016)], 6, Vec2::ONE, BLACK);
}

/// What is seen of the shell from inside: the window frames, the roof and a
/// floor.
fn lining(shape: &BodyShape, fittings: &Fittings, meshes: &mut Meshes) {
    for window in windows(shape) {
        let inward = -window.normal() * 0.022;
        let (p, inset) = (window.corners, window.opening());
        for i in 0..4 {
            let j = (i + 1) % 4;
            let frame = [p[i], p[j], inset[j], inset[i]].map(|p| p + inward);
            meshes
                .trim
                .quad(frame, UNIT_SQUARE, fittings.dark, -window.outward);
            // The depth of the frame.
            let edge = [inset[i], inset[j], inset[j] + inward, inset[i] + inward];
            let middle = inset.iter().sum::<Vec3>() / 4.0;
            let out = middle - (inset[i] + inset[j]) / 2.0;
            meshes.trim.quad(edge, UNIT_SQUARE, fittings.dark, out);
        }
        // The roof is domed and the frames are straight.
        let steps = 6;
        let top: Vec<[Vec3; 2]> = (0..=steps)
            .map(|k| {
                let low = p[3].lerp(p[2], k as f32 / steps as f32) + inward;
                let roof = roof_at(shape, low.z, low.x / shape.roof_half_width);
                [low - Vec3::Y * 0.004, low.with_y(roof.y - 0.008)]
            })
            .collect();
        for pair in top.windows(2) {
            let face = [pair[0][0], pair[1][0], pair[1][1], pair[0][1]];
            meshes
                .trim
                .quad(face, UNIT_SQUARE, fittings.dark, -window.outward);
        }
    }
    let rows: Vec<Vec<Vec3>> = (0..=3)
        .map(|i| {
            // As far as the frames, which stand a little further in.
            let z = lerp(
                shape.roof_front - 0.025,
                shape.roof_rear + 0.025,
                i as f32 / 3.0,
            );
            (-2..=2)
                .map(|k| roof_at(shape, z, k as f32 / 2.0) - Vec3::Y * 0.025)
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for k in 0..4 {
            let face = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            meshes
                .trim
                .quad(face, UNIT_SQUARE, fittings.lining, Vec3::NEG_Y);
        }
    }
    let floor = shape.sill + 0.08;
    let carpet = if fittings.kind == Kind::Race {
        [0.25, 0.25, 0.26, HARD]
    } else {
        let [r, g, b, _] = fittings.dark;
        [r, g, b, CARPET]
    };
    // In as many steps as the doors, so that they meet.
    let edge = |k: i32| {
        let z = lerp(shape.screen_base, shape.window_rear, k as f32 / 6.0);
        foot_at(shape, z).with_y(floor)
    };
    for k in 0..6 {
        let (front, back) = (edge(k), edge(k + 1));
        let strip = [mirrored(front), front, back, mirrored(back)];
        meshes.trim.quad(strip, UNIT_SQUARE, carpet, Vec3::Y);
    }
}

fn seats(shape: &BodyShape, cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let floor = shape.sill + 0.08;
    let race = fittings.kind == Kind::Race;
    let z = cockpit.head.z;
    let bench = (cockpit.head.y - 0.68).max(floor + 0.1);
    for side in [-1.0, 1.0] {
        let x = side * cockpit.head.x.abs();
        meshes.block(
            Vec3::new(x, (floor + bench) / 2.0, z - 0.1),
            Vec3::new(0.46, bench - floor, 0.48),
            0.0,
            fittings.seat,
        );
        let lean = -0.18;
        let turn = Quat::from_rotation_x(lean);
        let foot = Vec3::new(x, bench - 0.02, z + 0.16);
        let tall = (cockpit.head.y - bench - 0.06).min(0.6);
        let upright = |along: Vec3| foot + turn * along;
        meshes.block(
            upright(Vec3::new(0.0, tall / 2.0, 0.06)),
            Vec3::new(0.42, tall, 0.1),
            lean,
            fittings.seat,
        );
        for edge in [-1.0, 1.0] {
            // Wings that hold the driver in place, in both parts.
            let deep = if race { 0.2 } else { 0.13 };
            meshes.block(
                upright(Vec3::new(edge * 0.21, tall * 0.5, 0.06 - deep / 3.0)),
                Vec3::new(0.05, tall * 0.8, deep),
                lean,
                if race { fittings.seat } else { fittings.dark },
            );
            meshes.block(
                Vec3::new(x + edge * 0.21, bench + 0.02, z - 0.1),
                Vec3::new(0.05, 0.05, 0.44),
                0.0,
                if race { fittings.seat } else { fittings.dark },
            );
        }
        let rest = upright(Vec3::new(0.0, tall + 0.1, 0.05));
        meshes.block(
            rest.with_y(rest.y.min(shape.roof_height - 0.13)),
            Vec3::new(if race { 0.3 } else { 0.24 }, 0.14, 0.07),
            lean,
            fittings.seat,
        );
        if race {
            // Belts over the shoulders.
            for edge in [-0.08, 0.08] {
                meshes.block(
                    upright(Vec3::new(edge, tall * 0.55, 0.004)),
                    Vec3::new(0.045, tall * 0.85, 0.008),
                    lean,
                    fittings.bright,
                );
            }
        }
    }

    // What closes off the back: a bench if there is room, or else a wall.
    let back = shape.window_rear - 0.06;
    let half = foot_at(shape, back).x - 0.05;
    let shelf = shape.deck(back) - 0.02;
    let room = back - z;
    if !race && shape.style.cabin == Cabin::Closed && room > 0.85 {
        let sofa = (z + 0.95).min(back - 0.05);
        meshes.block(
            Vec3::new(0.0, floor + 0.12, sofa - 0.22),
            Vec3::new(2.0 * half, 0.24, 0.46),
            0.0,
            fittings.seat,
        );
        meshes.block(
            Vec3::new(0.0, (floor + shelf) / 2.0 + 0.02, sofa + 0.04),
            Vec3::new(2.0 * half, shelf - floor, 0.1),
            -0.12,
            fittings.seat,
        );
        meshes.strip(&[(sofa, shelf), (back, shelf)], -half, half, fittings.dark);
    } else {
        let wall = (z + 0.42).min(back);
        meshes.strip(
            &[(wall, floor), (wall, shelf - 0.04), (back, shelf - 0.02)],
            -half,
            half,
            fittings.dark,
        );
        let face = [
            (-half, floor),
            (half, floor),
            (half, shelf - 0.04),
            (-half, shelf - 0.04),
        ]
        .map(|(x, y)| Vec3::new(x, y, wall));
        meshes
            .trim
            .quad(face, UNIT_SQUARE, fittings.dark, Vec3::NEG_Z);
    }
}

/// The mirror and the sun visors.
fn overhead(shape: &BodyShape, cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let brow = roof_at(shape, shape.roof_front, 0.0);
    let mirror = brow + Vec3::new(0.0, -0.095, -0.03);
    meshes.block(mirror, Vec3::new(0.21, 0.058, 0.025), 0.0, fittings.dark);
    // Turned to the driver.
    let turn = Quat::from_rotation_y(-0.12);
    let glass = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| mirror + turn * Vec3::new(x * 0.096, y * 0.023, 0.016));
    meshes
        .metal
        .quad(glass, UNIT_SQUARE, [0.75, 0.78, 0.8, 1.0], Vec3::Z);
    let stem = mirror + Vec3::new(0.0, 0.05, -0.01);
    meshes.block(stem, Vec3::new(0.02, 0.06, 0.02), 0.0, fittings.dark);
    if fittings.kind != Kind::Race {
        for side in [-1.0, 1.0] {
            let at = Vec3::new(side * cockpit.head.x.abs(), brow.y - 0.05, brow.z + 0.09);
            meshes.block(at, Vec3::new(0.34, 0.014, 0.13), 0.12, fittings.lining);
        }
    }
}

/// Tubes that keep the roof up when a racing car rolls over.
fn cage(shape: &BodyShape, cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    const THICK: f32 = 0.019;
    let floor = shape.sill + 0.08;
    let back = (cockpit.head.z + 0.33).min(shape.roof_rear - 0.04);
    let roof = |z: f32, across: f32| roof_at(shape, z, across * 0.93) - Vec3::Y * 0.05;
    let foot = |z: f32| foot_at(shape, z) - Vec3::X * 0.075;
    let mut bar = |path: &[Vec3]| {
        let path: Vec<(Vec3, f32)> = path.iter().map(|p| (*p, THICK)).collect();
        meshes.trim.tube(&path, 6, Vec2::ONE, fittings.bright);
    };
    let rear = [roof(back, 1.0), foot(back), foot(back).with_y(floor)];
    let dash = foot(shape.screen_base + 0.1) + Vec3::Y * 0.02;
    // Close to the roof there, to leave a view.
    let brow = roof(shape.roof_front + 0.02, 1.0) + Vec3::Y * 0.022;
    bar(&[mirrored(rear[0]), rear[0]]);
    bar(&[mirrored(brow), brow]);
    // Crossed behind the seats.
    bar(&[mirrored(rear[0]), rear[1].with_y(floor + 0.2)]);
    bar(&[rear[0], mirrored(rear[1].with_y(floor + 0.2))]);
    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        bar(&rear.map(place));
        bar(&[rear[0], brow, dash].map(place));
        let low = foot(cockpit.dash()).with_y(floor + 0.12);
        bar(&[rear[1] - Vec3::Y * 0.16, low].map(place));
    }
}

const BLACK: Colour = [0.09, 0.09, 0.1, 1.0];
const STEEL: Colour = [0.72, 0.72, 0.74, 1.0];
const CREAM: Colour = [0.95, 0.88, 0.68, 1.0];
const PAPER: Colour = [0.72, 0.69, 0.58, 1.0];
const RED: Colour = [0.95, 0.16, 0.05, 1.0];

/// A flat many-sided face. Its corners go round the edge.
fn fan(mesh: &mut Mesh, ring: &[Vec3], colour: Colour, out: Vec3) {
    for k in 1..ring.len() - 1 {
        let face = [ring[0], ring[k], ring[k + 1]];
        mesh.triangle(face, [Vec2::ZERO; 3], colour, out);
    }
}

fn ball(mesh: &mut Mesh, at: Vec3, radius: f32, colour: Colour) {
    let path: Vec<(Vec3, f32)> = (0..=5)
        .map(|k| {
            let angle = PI * k as f32 / 5.0;
            let up = Vec3::Y * -angle.cos() * radius;
            (at + up, (angle.sin() * radius).max(0.001))
        })
        .collect();
    mesh.tube(&path, 8, Vec2::ONE, colour);
}

/// Oil, water or fuel: nobody reads them.
fn small_dial(meshes: &mut Meshes, at: Vec3, radius: f32) {
    let turn = Quat::from_rotation_x(-0.2);
    let ring = |radius: f32, lift: f32| -> Vec<Vec3> {
        (0..14)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / 14.0).sin_cos();
                at + turn * Vec3::new(cos * radius, sin * radius, lift)
            })
            .collect()
    };
    fan(&mut meshes.metal, &ring(radius * 1.12, 0.0), STEEL, Vec3::Z);
    fan(&mut meshes.trim, &ring(radius, 0.002), BLACK, Vec3::Z);
    for k in 0..5 {
        let angle = lerp(1.0, -1.0, k as f32 / 4.0);
        tick(&mut meshes.lit, at, turn, angle, radius, CREAM);
    }
    let needle = turn * Quat::from_rotation_z(at.x * 9.0);
    meshes.lit.quad(
        [(-0.002, 0.0), (0.002, 0.0), (0.001, 0.8), (-0.001, 0.8)]
            .map(|(x, y)| at + needle * Vec3::new(x, y * radius, 0.005)),
        UNIT_SQUARE,
        RED,
        Vec3::Z,
    );
}

/// A mark at the edge of a dial, `angle` to the left of upright.
fn tick(lit: &mut Mesh, at: Vec3, turn: Quat, angle: f32, radius: f32, colour: Colour) {
    let turn = turn * Quat::from_rotation_z(angle);
    let half = radius * 0.028;
    let mark = [(-half, 0.76), (half, 0.76), (half, 0.93), (-half, 0.93)]
        .map(|(x, y)| at + turn * Vec3::new(x, y * radius, 0.003));
    lit.quad(mark, UNIT_SQUARE, colour, turn * Vec3::Z);
}

/// The faces of the rev counter and the speedometer. Their needles move.
fn dials(cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let turn = Quat::from_rotation_x(-cockpit.dial_lean);
    let out = turn * Vec3::Z;
    for (dial, at) in cockpit.dials.into_iter().enumerate() {
        let ring = |radius: f32, lift: f32| -> Vec<Vec3> {
            (0..24)
                .map(|k| {
                    let (sin, cos) = (TAU * k as f32 / 24.0).sin_cos();
                    at + turn * Vec3::new(cos * radius, sin * radius, lift)
                })
                .collect()
        };
        if fittings.kind == Kind::Classic {
            fan(
                &mut meshes.metal,
                &ring(cockpit.dial_radius * 1.09, 0.0),
                STEEL,
                out,
            );
        }
        fan(
            &mut meshes.trim,
            &ring(cockpit.dial_radius, 0.001),
            BLACK,
            out,
        );
        let marks = 12;
        for k in 0..=marks {
            let share = k as f32 / marks as f32;
            // The last of the revs are red.
            let colour = if dial == 0 && share > 0.88 {
                RED
            } else {
                CREAM
            };
            let angle = lerp(SWEEP, -SWEEP, share);
            tick(
                &mut meshes.lit,
                at,
                turn,
                angle,
                cockpit.dial_radius,
                colour,
            );
        }
    }
}

/// The needle of a dial of the given size, pointing up from its pivot.
pub fn needle(radius: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let wide = radius * 0.05;
    let blade = [
        (-wide, -0.15),
        (wide, -0.15),
        (wide * 0.4, 0.82),
        (-wide * 0.4, 0.82),
    ]
    .map(|(x, y)| Vec3::new(x, y * radius, 0.006));
    mesh.quad(blade, UNIT_SQUARE, RED, Vec3::Z);
    mesh
}

/// The steering wheel around its axle, facing the driver.
pub fn steering_wheel(shape: &BodyShape) -> Vec<(Material, Mesh)> {
    let (cockpit, fittings) = (Cockpit::of(shape), Fittings::of(shape));
    let radius = cockpit.wheel_radius;
    let (mut trim, mut metal) = (Mesh::default(), Mesh::default());
    if shape.style.cabin == Cabin::Single {
        // Two grips and a plate between them.
        trim.cuboid(
            Vec3::ZERO,
            Vec3::new(radius * 1.5, radius * 0.9, 0.02),
            Quat::IDENTITY,
            BLACK,
        );
        for side in [-1.0, 1.0] {
            let grip = [(-0.75, 0.9), (0.0, 1.05), (0.75, 0.85)]
                .map(|(y, x)| (Vec3::new(side * x * radius, y * radius, 0.0), 0.016));
            trim.tube(&grip, 8, Vec2::ONE, fittings.dark);
            for (k, colour) in [fittings.bright, RED].into_iter().enumerate() {
                let at = Vec3::new(side * 0.5 * radius, (0.25 - 0.5 * k as f32) * radius, 0.012);
                ball(&mut trim, at, 0.008, colour);
            }
        }
        cover(&mut trim);
        return vec![(Material::Plastic, trim)];
    }
    let classic = fittings.kind == Kind::Classic;
    let (thick, rim) = if classic {
        (0.0115, fittings.bright)
    } else {
        (0.0165, BLACK)
    };
    let steps = 24;
    let round: Vec<(Vec3, f32)> = (0..=steps)
        .map(|k| {
            let (sin, cos) = (TAU * k as f32 / steps as f32).sin_cos();
            (Vec3::new(sin, cos, 0.0) * radius, thick)
        })
        .collect();
    trim.tube(&round, 7, Vec2::ONE, rim);
    // Three spokes, of which one points down.
    for angle in [PI, 0.44 * PI, -0.44 * PI] {
        let turn = Quat::from_rotation_z(angle);
        let spoke = turn * Vec3::Y * radius * 0.5 - Vec3::Z * 0.012;
        let wide = if fittings.kind == Kind::Road {
            0.042
        } else {
            0.026
        };
        let size = Vec3::new(wide, radius, 0.008);
        if fittings.kind == Kind::Road {
            trim.cuboid(spoke, size, turn, fittings.dark);
        } else {
            metal.cuboid(spoke, size, turn, STEEL);
        }
    }
    let hub = if fittings.kind == Kind::Road {
        0.055
    } else {
        0.036
    };
    let boss = [(-0.1, 0.03), (-0.03, hub), (0.0, hub), (0.006, hub * 0.7)];
    let boss: Vec<(Vec3, f32)> = boss.map(|(z, r)| (Vec3::Z * z, r)).to_vec();
    trim.tube(&boss, 10, Vec2::ONE, fittings.dark);
    let cap: Vec<Vec3> = (0..10)
        .map(|k| {
            let (sin, cos) = (TAU * k as f32 / 10.0).sin_cos();
            Vec3::new(cos * hub * 0.7, sin * hub * 0.7, 0.006)
        })
        .collect();
    fan(&mut trim, &cap, fittings.bright, Vec3::Z);
    if fittings.kind == Kind::Race {
        // Tells which way is up in the middle of a slide.
        let top: Vec<(Vec3, f32)> = (-1..=1)
            .map(|k| {
                let (sin, cos) = (0.09 * k as f32).sin_cos();
                (Vec3::new(sin, cos, 0.0) * radius, thick + 0.0015)
            })
            .collect();
        trim.tube(&top, 7, Vec2::ONE, [0.95, 0.7, 0.1, 1.0]);
    }
    cover(&mut trim);
    vec![(Material::Plastic, trim), (Material::Metal, metal)]
}
