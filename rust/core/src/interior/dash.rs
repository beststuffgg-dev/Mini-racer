//! The dashboard with its dials, and the console between the seats.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::{BLACK, CREAM, Cockpit, Fittings, Kind, Meshes, RED, STEEL, SWEEP, ball, fan, shaded};
use crate::blueprint::{Cowl, Inlay, Inside, Lever};
use crate::cabin::foot_at;
use crate::car_shape::BodyShape;
use crate::lerp;
use crate::mesh::{Colour, Mesh, UNIT_SQUARE};

pub(super) fn dashboard(
    shape: &BodyShape,
    cockpit: &Cockpit,
    fittings: &Fittings,
    half: f32,
    meshes: &mut Meshes,
) {
    let (top, end) = (shape.cowl_height, cockpit.dash());
    let front = shape.screen_base + 0.05;
    let floor = shape.sill + 0.08;
    let inside = fittings.inside;
    let thin = inside.is_some_and(|inside| inside.thin);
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
    let shelf_below = [
        (end - 0.02, top - 0.15),
        (end - 0.03, top - 0.19),
        (end - 0.24, top - 0.2),
        (shape.screen_base, top - 0.26),
        (shape.screen_base, floor),
    ];
    let wide = half.max(foot_at(shape, end).x - 0.004);
    meshes.strip(&face[..2], -wide, wide, dark);
    // The inlay: wood, bare metal or the car's second colour.
    let inlay = match fittings.kind {
        _ if inside.is_some() => fittings.band(),
        Kind::Race => [0.2, 0.2, 0.21, 1.0],
        Kind::Classic | Kind::Road => fittings.bright,
    };
    meshes.strip(&face[1..3], -wide, wide, inlay);
    if thin {
        meshes.strip(&shelf_below[..2], -wide, wide, inlay);
        meshes.strip(&shelf_below[1..], -wide, wide, shaded(dark, 0.6));
    } else {
        meshes.strip(&face[2..], -wide, wide, dark);
    }

    let at = |x: f32, down: f32| Vec3::new(x, top - down, end - 0.012 - 0.1 * (down - 0.075));
    let black = [0.035, 0.035, 0.04, 1.0];
    if let Some(inside) = &inside {
        for inlay in inside.inlays {
            let ((x, down), _) = place_of(inlay);
            let limit = half - 0.02;
            fit_inlay(meshes, inlay, at(x.clamp(-limit, limit), down));
        }
        hood(cockpit, fittings, meshes);
        console(shape, cockpit, fittings, meshes);
        return;
    }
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
    let Some(inside) = fittings.inside else {
        return housing(cockpit, fittings, meshes, middle, (0.155, 0.075), 0.6);
    };
    let (radius, apart) = inside.dials;
    let size = (apart / 2.0 + radius + 0.03, radius + 0.02);
    match inside.cowl {
        Cowl::Arch | Cowl::Central => housing(cockpit, fittings, meshes, middle, size, 0.6),
        Cowl::Box => housing(cockpit, fittings, meshes, middle, size, 0.2),
        Cowl::Twin => {
            for dial in cockpit.dials {
                let size = (radius + 0.017, radius + 0.017);
                housing(cockpit, fittings, meshes, dial, size, 0.95);
            }
        }
        Cowl::Wide => {
            let small = radius * 0.68;
            let reach = apart / 2.0 + radius + 0.012 + small;
            let size = (reach + small + 0.03, size.1);
            housing(cockpit, fittings, meshes, middle, size, 0.6);
            for side in [-1.0, 1.0] {
                small_dial(meshes, middle + Vec3::new(side * reach, -0.008, 0.0), small);
            }
        }
        Cowl::Flush => {
            let turn = Quat::from_rotation_x(-cockpit.dial_lean);
            let at = middle - turn * Vec3::Z * 0.014;
            let size = Vec3::new(2.0 * size.0, 2.0 * radius + 0.02, 0.02);
            meshes.trim.cuboid(at, size, turn, fittings.band());
        }
    }
}

/// A housing around dials: how wide and tall it is, and how round. At 1 it is a
/// half circle, and close to 0 a box.
fn housing(
    cockpit: &Cockpit,
    fittings: &Fittings,
    meshes: &mut Meshes,
    middle: Vec3,
    (wide, tall): (f32, f32),
    round: f32,
) {
    let turn = Quat::from_rotation_x(-cockpit.dial_lean);
    let steps = 8;
    let arch = |k: usize, z: f32| {
        // Straight sides under a flat curve.
        let angle = PI * k as f32 / steps as f32;
        let (up, along) = (angle.sin().max(0.0).powf(round), angle.cos());
        let across = along.signum() * along.abs().powf(round);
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
    let low = [-wide, wide].map(|x| middle + turn * Vec3::new(x, -0.08, -0.012));
    let plate: Vec<Vec3> = low
        .into_iter()
        .chain((0..=steps).map(|k| arch(k, -0.012)))
        .collect();
    let black = [0.03, 0.03, 0.034, 1.0];
    fan(&mut meshes.trim, &plate, black, turn * Vec3::Z);
}

/// The tunnel between the seats, with the gear lever and the handbrake.
fn console(shape: &BodyShape, cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
    let floor = shape.sill + 0.08;
    let (from, to) = (cockpit.dash() - 0.12, cockpit.head.z + 0.1);
    let race = fittings.kind == Kind::Race;
    let inside = fittings.inside.unwrap_or(Inside {
        tunnel: if race { 0.12 } else { 0.2 },
        lever: if race { Lever::Long } else { Lever::Short },
        ..Inside::PLAIN
    });
    let top = floor + inside.tunnel.max(0.02);
    let long = to - from;
    meshes.block(
        Vec3::new(0.0, (floor + top) / 2.0, (from + to) / 2.0),
        Vec3::new(0.2, top - floor, long),
        0.0,
        fittings.dark,
    );
    // A racing lever is long, to be near the wheel.
    let foot = Vec3::new(0.0, top, cockpit.dash() + 0.17);
    let reach = match inside.lever {
        // It ends near the wheel, however low the floor is.
        Lever::Long => (shape.cowl_height - 0.2 - top).clamp(0.2, 0.42),
        Lever::Automatic => 0.11,
        _ => 0.15,
    };
    let knob = foot + Vec3::new(-0.01, reach, 0.05);
    match inside.lever {
        Lever::None => {}
        Lever::Column => {
            let from = cockpit.wheel + Vec3::new(0.03, -0.02, -0.1);
            let to = cockpit.wheel + Vec3::new(cockpit.wheel_radius + 0.04, 0.03, -0.05);
            let path = [(from, 0.006), (to, 0.005)];
            meshes.metal.tube(&path, 6, Vec2::ONE, STEEL);
            ball(&mut meshes.trim, to, 0.014, fittings.bright);
        }
        Lever::Automatic => {
            let path = [(foot, 0.014), (knob, 0.012)];
            meshes.metal.tube(&path, 6, Vec2::ONE, STEEL);
            meshes.block(knob, Vec3::new(0.035, 0.05, 0.05), 0.2, BLACK);
            meshes.block(foot, Vec3::new(0.09, 0.015, 0.2), 0.0, BLACK);
        }
        Lever::Short | Lever::Long => {
            let path = [(foot, 0.009), (knob, 0.007)];
            meshes.metal.tube(&path, 6, Vec2::ONE, STEEL);
            meshes.block(foot, Vec3::new(0.09, 0.03, 0.11), 0.0, fittings.seat);
            ball(&mut meshes.trim, knob, 0.024, fittings.bright);
        }
    }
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
pub(super) fn dials(cockpit: &Cockpit, fittings: &Fittings, meshes: &mut Meshes) {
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

impl Fittings {
    /// The colour of the band across the dashboard.
    fn band(&self) -> Colour {
        let [r, g, b] = self.inside.unwrap_or(Inside::PLAIN).band;
        [r, g, b, 1.0]
    }
}

/// The place and size of an inlay.
fn place_of(inlay: &Inlay) -> ((f32, f32), (f32, f32)) {
    match *inlay {
        Inlay::Vent(at, size) | Inlay::Screen(at, size, _) | Inlay::Plate(at, size, _) => {
            (at, size)
        }
        Inlay::RoundVent(at, radius) | Inlay::Dial(at, radius) => (at, (radius, radius)),
        Inlay::Knobs(at, _, apart) => (at, (apart, apart)),
        Inlay::Grip(at, wide) => (at, (wide, 0.02)),
    }
}

fn fit_inlay(meshes: &mut Meshes, inlay: &Inlay, at: Vec3) {
    const LEAN: f32 = -0.2;
    let turn = Quat::from_rotation_x(LEAN);
    let (_, (wide, tall)) = place_of(inlay);
    let slat = [0.2, 0.2, 0.21, 1.0];
    match *inlay {
        Inlay::Vent(..) => {
            meshes.block(at, Vec3::new(wide, tall, 0.02), LEAN, BLACK);
            let slats = (tall / 0.016).floor().max(1.0);
            for k in 0..slats as usize {
                let up = ((k as f32 + 0.5) / slats - 0.5) * tall * 0.9;
                let place = at + turn * Vec3::new(0.0, up, 0.012);
                meshes.block(place, Vec3::new(wide * 0.93, 0.004, 0.006), 0.4, slat);
            }
        }
        Inlay::RoundVent(_, radius) => {
            let ring = |radius: f32, lift: f32| -> Vec<Vec3> {
                (0..14)
                    .map(|k| {
                        let (sin, cos) = (TAU * k as f32 / 14.0).sin_cos();
                        at + turn * Vec3::new(cos * radius, sin * radius, lift)
                    })
                    .collect()
            };
            fan(&mut meshes.trim, &ring(radius, 0.013), slat, Vec3::Z);
            fan(
                &mut meshes.trim,
                &ring(radius * 0.84, 0.015),
                BLACK,
                Vec3::Z,
            );
            for up in [-0.4, 0.0, 0.4] {
                let place = at + turn * Vec3::new(0.0, up * radius, 0.017);
                let wide = 1.6 * radius * (1.0 - up * up).sqrt();
                meshes.block(place, Vec3::new(wide, 0.004, 0.004), 0.4, slat);
            }
        }
        Inlay::Dial(_, radius) => small_dial(meshes, at + turn * Vec3::Z * 0.014, radius),
        Inlay::Screen(_, _, [r, g, b]) => {
            let size = Vec3::new(wide + 0.02, tall + 0.02, 0.02);
            meshes.block(at, size, LEAN, BLACK);
            let (place, size) = (at + turn * Vec3::Z * 0.0105, Vec3::new(wide, tall, 0.004));
            meshes.lit.cuboid(place, size, turn, [r, g, b, 1.0]);
        }
        Inlay::Plate(_, _, [r, g, b]) => {
            meshes.block(at, Vec3::new(wide, tall, 0.018), LEAN, [r, g, b, 1.0]);
        }
        Inlay::Knobs(_, count, apart) => {
            for k in 0..count {
                let x = (k as f32 - (count as f32 - 1.0) / 2.0) * apart;
                let place = at + turn * Vec3::new(x, 0.0, 0.016);
                meshes.block(place, Vec3::new(0.02, 0.02, 0.022), LEAN, slat);
            }
        }
        Inlay::Grip(_, wide) => {
            let ends = [-0.5, -0.42, 0.42, 0.5];
            let path: Vec<(Vec3, f32)> = ends
                .into_iter()
                .zip([0.0, 0.035, 0.035, 0.0])
                .map(|(x, out)| (at + Vec3::new(x * wide, 0.0, out), 0.009))
                .collect();
            meshes.trim.tube(&path, 6, Vec2::ONE, BLACK);
        }
    }
}
