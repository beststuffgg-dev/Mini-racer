//! Car bodies built from numbers, and the way they crumple.
//!
//! The model's origin is the centre of the car at ground level. Panels that
//! can fall off are separate parts.

use glam::{Quat, Vec2, Vec3};

use crate::blueprint::{Blueprint, follow};
use crate::cabin::{cabin, close_edge, cockpit, foot_at};
use crate::car_shape::{BodyShape, Cabin, Grille, HeadLamps, Hood, TailLamps, Wing};
use crate::details;
use crate::livery::{LIVERY, NUMBER_AT, NUMBER_SIZE, PLAIN_UV, livery_uv};
use crate::mesh::{Colour, Mesh, UNIT_SQUARE, WHITE};
use crate::noise::Noise;
use crate::single_seater;
use crate::{lerp, smoothstep};

/// Which material a mesh uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    /// Textured with [`livery`].
    Paint,
    Glass,
    /// Bumpers, trim and tyres.
    Plastic,
    Metal,
    HeadLamp,
    TailLamp,
    /// Dials and switches, which shine by themselves.
    Dial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Shell,
    Bonnet,
    FrontBumper,
    RearBumper,
    Wing,
    LampPod,
    LeftMirror,
    RightMirror,
    /// Everything inside. Only the player's car has it.
    Interior,
}

impl Part {
    /// Total hit severity it takes before falling off. The shell never does.
    pub fn strength(self) -> f32 {
        match self {
            Part::Shell | Part::Interior => f32::INFINITY,
            Part::Bonnet => 0.75,
            Part::FrontBumper => 0.35,
            Part::RearBumper => 0.35,
            Part::Wing => 0.7,
            Part::LampPod => 0.5,
            Part::LeftMirror | Part::RightMirror => 0.12,
        }
    }
}

pub struct CarPart {
    pub part: Part,
    pub surfaces: Vec<(Material, Mesh)>,
}

impl CarPart {
    pub fn centre(&self) -> Vec3 {
        let (sum, count) = self
            .surfaces
            .iter()
            .flat_map(|(_, mesh)| &mesh.positions)
            .fold((Vec3::ZERO, 0.0), |(sum, n), p| (sum + *p, n + 1.0));
        sum / f32::max(count, 1.0)
    }
}

const CREASE: f32 = 0.62;

/// Adds a grid of points as a painted surface facing `outward`.
pub(crate) fn sheet(
    mesh: &mut Mesh,
    shape: &BodyShape,
    rows: &[Vec<Vec3>],
    from_above: bool,
    colour: Colour,
    outward: Vec3,
) {
    for pair in rows.windows(2) {
        for k in 0..pair[0].len() - 1 {
            let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            let uv = p.map(|p| livery_uv(shape, p, from_above));
            let middle = (p[0] + p[2]) / 2.0;
            // Sides that turn into an end face it.
            let lean = Vec3::new(middle.x * 0.02, 0.0, 0.0);
            mesh.quad(p, uv, colour, outward + lean);
        }
    }
}

pub(crate) fn mirrored(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Builds every part of the car's body. Wheels come from [`crate::wheel`].
pub fn body(shape: &BodyShape) -> Vec<CarPart> {
    let mut parts = if shape.style.cabin == Cabin::Single {
        single_seater::parts(shape)
    } else {
        panels(shape)
    };
    for part in &mut parts {
        part.surfaces.retain(|(_, mesh)| !mesh.is_empty());
        for (_, mesh) in &mut part.surfaces {
            mesh.smooth(CREASE);
        }
    }
    parts
}

fn panels(shape: &BodyShape) -> Vec<CarPart> {
    if let Some(plan) = shape.drawing {
        let mut parts = vec![shell(shape), bonnet(shape)];
        if plan.mirrors {
            parts.push(mirror(shape, Part::LeftMirror, -1.0));
            parts.push(mirror(shape, Part::RightMirror, 1.0));
        }
        details::fit(shape, plan, &mut parts);
        return parts;
    }
    let mut parts = vec![
        shell(shape),
        bonnet(shape),
        front_bumper(shape),
        rear_bumper(shape),
        mirror(shape, Part::LeftMirror, -1.0),
        mirror(shape, Part::RightMirror, 1.0),
    ];
    if shape.style.wing != Wing::None {
        parts.push(wing(shape));
    }
    if shape.style.lamp_pod {
        parts.push(lamp_pod(shape));
    }
    parts
}

/// Heights of the points on the sides, from the bottom edge to the top.
const SIDE_ROWS: [f32; 6] = [0.0, 0.14, 0.32, 0.55, 0.8, 1.0];

fn shell(shape: &BodyShape) -> CarPart {
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    let mut glass = Mesh::default();
    let mut tail = Mesh::default();
    let mut metal = Mesh::default();

    // Sides, with extra slices around the arches so they come out round.
    let mut slices: Vec<f32> = (0..=20)
        .map(|i| lerp(shape.front, shape.rear, i as f32 / 20.0))
        .collect();
    let mut rows_up = SIDE_ROWS.to_vec();
    if let Some(plan) = shape.drawing {
        shape.add_knots(
            &mut slices,
            &[plan.deck, plan.haunch, plan.plan, plan.under],
        );
        rows_up = plan.section.iter().map(|p| p.0).collect();
    }
    for axle in [shape.front_axle, shape.rear_axle] {
        slices.retain(|z| (z - axle).abs() > shape.arch_radius + 0.19);
        for k in 0..=12 {
            let angle = std::f32::consts::PI * k as f32 / 12.0;
            slices.push(axle + shape.arch_at(angle).x * 0.9999);
        }
        slices.push(axle - shape.arch_radius - 0.08);
        slices.push(axle - shape.arch_radius - 0.17);
        slices.push(axle + shape.arch_radius + 0.08);
        slices.push(axle + shape.arch_radius + 0.17);
    }
    slices.retain(|z| (shape.front..=shape.rear).contains(z));
    slices.sort_by(f32::total_cmp);

    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        let out = place(Vec3::X);
        let rows: Vec<Vec<Vec3>> = slices
            .iter()
            .map(|&z| {
                let (low, high) = (shape.skirt(z), shape.shoulder(z));
                rows_up
                    .iter()
                    .map(|v| {
                        let y = lerp(low, high, *v);
                        place(shape.round_off(Vec3::new(shape.side(z, y), y, z)))
                    })
                    .collect()
            })
            .collect();
        sheet(&mut paint, shape, &rows, false, WHITE, out);

        if let Some(plan) = shape.drawing {
            for (axle, flare) in [shape.front_axle, shape.rear_axle]
                .into_iter()
                .zip(plan.flare)
            {
                flares(shape, plan, axle, flare, &mut paint, place);
            }
        }
        // Dark lining inside each wheel arch.
        let flare = shape.drawing.map_or([0.0; 2], |plan| plan.flare);
        for (axle, flare) in [shape.front_axle, shape.rear_axle].into_iter().zip(flare) {
            // It must not come up through a low bonnet.
            let low = shape.deck(axle) < shape.wheel_radius + 0.04 + shape.arch_radius;
            let inner = if low { 0.74 * shape.half_width } else { 0.42 };
            let ring: Vec<Vec<Vec3>> = (0..=10)
                .map(|k| {
                    let angle = std::f32::consts::PI * k as f32 / 10.0;
                    let edge = shape.arch_at(angle);
                    let z = axle + edge.x * 0.999;
                    let y = shape.wheel_radius + 0.02 + edge.y;
                    vec![
                        place(Vec3::new(shape.side(z, y) + flare, y, z)),
                        place(Vec3::new(inner, y, z)),
                    ]
                })
                .collect();
            for pair in ring.windows(2) {
                let p = [pair[0][0], pair[0][1], pair[1][1], pair[1][0]];
                let middle = (p[0] + p[2]) * 0.5;
                let inward = Vec3::new(0.0, shape.wheel_radius - middle.y, axle - middle.z);
                dark.quad(p, UNIT_SQUARE, [0.05, 0.05, 0.05, 1.0], inward);
                let hub = place(Vec3::new(inner, shape.wheel_radius, axle));
                dark.triangle(
                    [pair[0][1], pair[1][1], hub],
                    [Vec2::ZERO; 3],
                    [0.03, 0.03, 0.03, 1.0],
                    out,
                );
            }
            let corner =
                |dz: f32, y: f32| place(Vec3::new(inner, y, axle + dz * shape.arch_radius));
            let top = shape.wheel_radius + 0.02;
            dark.quad(
                [
                    corner(-1.0, shape.sill - 0.02),
                    corner(1.0, shape.sill - 0.02),
                    corner(1.0, top),
                    corner(-1.0, top),
                ],
                UNIT_SQUARE,
                [0.03, 0.03, 0.03, 1.0],
                out,
            );
        }

        // Ledge between the body's top edge and the windows.
        let ledge: Vec<Vec<Vec3>> = ledge_places(shape)
            .into_iter()
            .map(|z| {
                let y = shape.shoulder(z);
                let x = shape.side(z, y);
                let inner = match shape.drawing {
                    Some(_) => foot_at(shape, z).x.min(x),
                    None => x - 0.16,
                };
                vec![
                    place(Vec3::new(x, y, z)),
                    place(Vec3::new(inner, shape.deck(z) + 0.004, z)),
                ]
            })
            .collect();
        for pair in ledge.windows(2) {
            let p = [pair[0][0], pair[0][1], pair[1][1], pair[1][0]];
            paint.quad(p, [PLAIN_UV; 4], WHITE, Vec3::Y);
        }

        // Number plate on the door, just proud of the paint. The left side
        // runs front to back and the right side back to front, so that both
        // read correctly.
        const STEPS: usize = 4;
        let steps = if shape.style.number.is_some() {
            STEPS
        } else {
            0
        };
        let plate = |i: usize, k: usize| {
            let (u, v) = (i as f32 / STEPS as f32, k as f32 / STEPS as f32);
            let (middle, low) = match shape.drawing.and_then(|plan| plan.number) {
                Some((_, along, y)) => (shape.front + along, y - 0.22),
                None => (-0.12, shape.on_nose(0.44)),
            };
            let (z, y) = (middle + lerp(-0.28, 0.28, u), lerp(low, low + 0.44, v));
            let point = place(Vec3::new(shape.side(z, y) + 0.006, y, z));
            let across = if flip { u } else { 1.0 - u };
            (
                point,
                (NUMBER_AT + Vec2::new(across, 1.0 - v) * NUMBER_SIZE) / LIVERY as f32,
            )
        };
        for i in 0..steps {
            for k in 0..STEPS {
                let q = [
                    plate(i, k),
                    plate(i + 1, k),
                    plate(i + 1, k + 1),
                    plate(i, k + 1),
                ];
                paint.quad(q.map(|q| q.0), q.map(|q| q.1), WHITE, out);
            }
        }

        // Mudflaps.
        for axle in [shape.front_axle, shape.rear_axle] {
            if !shape.style.mudflaps {
                continue;
            }
            dark.cuboid(
                place(Vec3::new(
                    shape.half_track,
                    0.27,
                    axle + shape.arch_radius + 0.03,
                )),
                Vec3::new(0.24, 0.3, 0.015),
                Quat::from_rotation_x(-0.12),
                [
                    shape.accent[0] * 0.8,
                    shape.accent[1] * 0.8,
                    shape.accent[2] * 0.8,
                    1.0,
                ],
            );
        }

        if shape.drawing.is_none() {
            tail_lamps(shape, &mut tail, &mut dark, flip);
        }
        if shape.style.side_steps {
            let (from, to) = (shape.front_axle, shape.rear_axle);
            let edge = shape.arch_radius + 0.12;
            let at = |z: f32| place(Vec3::new(shape.half_width + 0.03, shape.sill - 0.04, z));
            metal.tube(
                &[(at(from + edge), 0.035), (at(to - edge), 0.035)],
                8,
                Vec2::ONE,
                [0.5, 0.5, 0.52, 1.0],
            );
        }
    }

    // Floor.
    let (w, y) = (shape.half_width - 0.1, shape.sill);
    if let Some(plan) = shape.drawing {
        let mut places = vec![shape.front, shape.rear];
        shape.add_knots(&mut places, &[plan.under, plan.plan]);
        let edge = |z: f32| {
            let y = match plan.under {
                [] => shape.sill,
                line => follow(line, z - shape.front),
            };
            shape.round_off(Vec3::new(shape.side(z, y), y, z))
        };
        for pair in places.windows(2) {
            let (a, b) = (edge(pair[0]), edge(pair[1]));
            let strip = [mirrored(a), a, b, mirrored(b)];
            dark.quad(strip, UNIT_SQUARE, [0.06, 0.06, 0.06, 1.0], Vec3::NEG_Y);
        }
    } else {
        dark.quad(
            [
                Vec3::new(-w, y, shape.front + 0.05),
                Vec3::new(w, y, shape.front + 0.05),
                Vec3::new(w, y, shape.rear - 0.05),
                Vec3::new(-w, y, shape.rear - 0.05),
            ],
            UNIT_SQUARE,
            [0.06, 0.06, 0.06, 1.0],
            Vec3::NEG_Y,
        );
    }

    if shape.drawing.is_some() {
        close_ends(shape, &rows_up, &mut paint);
    } else {
        plain_ends(shape, &mut paint, &mut dark, &mut metal);
    }

    match shape.style.cabin {
        Cabin::Open => cockpit(shape, &mut paint, &mut glass, &mut dark),
        _ => cabin(shape, &mut paint, &mut glass, &mut dark),
    }
    if shape.style.spare {
        spare_wheel(shape, &mut dark, &mut metal);
    }

    CarPart {
        part: Part::Shell,
        surfaces: vec![
            (Material::Paint, paint),
            (Material::Glass, glass),
            (Material::Plastic, dark),
            (Material::TailLamp, tail),
            (Material::Metal, metal),
        ],
    }
}

/// The rim of a wheel arch on a drawn car, standing out from the side.
fn flares(
    shape: &BodyShape,
    plan: &Blueprint,
    axle: f32,
    flare: f32,
    paint: &mut Mesh,
    place: impl Fn(Vec3) -> Vec3,
) {
    // How far from the arch's edge, and how far out.
    let profile = if plan.boxy {
        [(0.0, 1.0), (0.06, 1.0), (0.075, 0.0)]
    } else {
        [(0.0, 1.0), (0.045, 0.75), (0.11, 0.0)]
    };
    let rings: Vec<Vec<Vec3>> = (0..=12)
        .map(|k| {
            let edge = shape.arch_at(std::f32::consts::PI * k as f32 / 12.0);
            profile
                .iter()
                .map(|(away, out)| {
                    let grown = edge * (1.0 + away / shape.arch_radius);
                    let z = axle + grown.x;
                    let y = (shape.wheel_radius + 0.02 + grown.y).min(shape.shoulder(z));
                    let x = shape.side(z, y) + flare * out + 0.002;
                    place(Vec3::new(x, y, z))
                })
                .collect()
        })
        .collect();
    for pair in rings.windows(2) {
        for k in 0..profile.len() - 1 {
            let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            let middle = (p[0] + p[2]) / 2.0;
            let up = Vec3::new(0.0, middle.y - shape.wheel_radius, middle.z - axle);
            let out = Vec3::X * middle.x.signum() + up.normalize_or_zero() * 0.3;
            let uv = p.map(|p| livery_uv(shape, p, false));
            paint.quad(p, uv, WHITE, out);
        }
    }
}

/// Where the ledge beside the windows bends.
fn ledge_places(shape: &BodyShape) -> Vec<f32> {
    let end = match shape.drawing {
        // The lid of the boot goes all the way across.
        Some(_) if shape.style.cabin != Cabin::Pickup => shape.window_rear + 0.02,
        _ => shape.rear,
    };
    let mut places: Vec<f32> = (0..=8)
        .map(|i| lerp(shape.screen_base - 0.05, end, i as f32 / 8.0))
        .collect();
    if let Some(plan) = shape.drawing {
        shape.add_knots(
            &mut places,
            &[plan.deck, plan.haunch, plan.waist, plan.plan],
        );
    }
    places
}

/// The nose and the tail of a drawn car, from the lower edge up to the bonnet
/// and the lid of the boot.
fn close_ends(shape: &BodyShape, rows_up: &[f32], paint: &mut Mesh) {
    for (z, out) in [(shape.front, Vec3::NEG_Z), (shape.rear, Vec3::Z)] {
        let low = shape.skirt(z);
        let rows: Vec<Vec<Vec3>> = rows_up
            .iter()
            .map(|up| {
                (-6..=6)
                    .map(|k| {
                        let across = k as f32 / 6.0;
                        let top = if out == Vec3::Z && shape.style.cabin == Cabin::Pickup {
                            shape.shoulder(z)
                        } else {
                            shape.lid_at(z, across).y
                        };
                        let y = lerp(low, top, *up);
                        let edge = lerp(low, shape.shoulder(z), *up);
                        shape.round_off(Vec3::new(across * shape.side(z, edge), y, z))
                    })
                    .collect()
            })
            .collect();
        for pair in rows.windows(2) {
            for k in 0..12 {
                let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
                paint.quad(p, [PLAIN_UV; 4], WHITE, out);
            }
        }
    }
}

/// The nose and the tail, with a number plate and an exhaust.
fn plain_ends(shape: &BodyShape, paint: &mut Mesh, dark: &mut Mesh, metal: &mut Mesh) {
    // Nose and tail panels between the bumper and the top edge.
    for (z, out) in [(shape.front, Vec3::NEG_Z), (shape.rear, Vec3::Z)] {
        let top = shape.shoulder(z);
        // At the heights of the sides' rows, so that they meet.
        let rows: Vec<Vec<Vec3>> = SIDE_ROWS
            .into_iter()
            .map(|up| {
                let y = lerp(shape.sill, top, up);
                (-4..=4)
                    .map(|k| {
                        let across = k as f32 / 4.0;
                        let x = across * shape.side(z, y);
                        let bulge = 0.02 * (1.0 - across * across);
                        Vec3::new(x, y, z + out.z * bulge)
                    })
                    .collect()
            })
            .collect();
        // Plain paint: sample a spot the livery leaves alone.
        for pair in rows.windows(2) {
            for k in 0..8 {
                let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
                paint.quad(p, [PLAIN_UV; 4], WHITE, out);
            }
        }
    }
    // Tail panel plate and exhaust.
    dark.cuboid(
        Vec3::new(
            0.0,
            shape.on_tail(if shape.style.tail == TailLamps::Bar {
                0.66
            } else {
                0.76
            }),
            shape.rear + 0.025,
        ),
        Vec3::new(0.52, 0.13, 0.01),
        Quat::IDENTITY,
        [0.75, 0.75, 0.7, 1.0],
    );
    metal.tube(
        &[
            (Vec3::new(0.42, shape.sill - 0.01, shape.rear - 0.3), 0.05),
            (Vec3::new(0.42, shape.sill - 0.01, shape.rear + 0.07), 0.055),
        ],
        8,
        Vec2::ONE,
        [0.6, 0.6, 0.6, 1.0],
    );
}

fn spare_wheel(shape: &BodyShape, dark: &mut Mesh, metal: &mut Mesh) {
    let centre = Vec3::new(0.0, shape.on_tail(0.98), shape.rear + 0.04);
    let radius = shape.wheel_radius * 0.92;
    let black = [0.045, 0.045, 0.045, 1.0];
    let at = |z: f32| centre + Vec3::Z * z;
    dark.tube(
        &[
            (at(0.0), radius),
            (at(0.18), radius),
            (at(0.2), radius * 0.6),
        ],
        18,
        Vec2::ONE,
        black,
    );
    metal.tube(
        &[(at(0.19), radius * 0.6), (at(0.215), 0.02)],
        12,
        Vec2::ONE,
        [0.6, 0.6, 0.6, 1.0],
    );
}

/// The lamps on one side of the tail, set back in frames that stand out.
fn tail_lamps(shape: &BodyShape, tail: &mut Mesh, dark: &mut Mesh, flip: bool) {
    let place = |p: Vec3| if flip { mirrored(p) } else { p };
    let black = [0.035, 0.035, 0.04, 1.0];
    let end = shape.rear;
    let outer = shape.side(end, shape.on_tail(0.8)) - 0.055;
    if shape.style.tail == TailLamps::Round {
        for x in [outer - 0.09, outer - 0.31] {
            let centre = Vec3::new(x, shape.on_tail(0.79), end + 0.014);
            // Only the first of the two boxes behind the glass.
            let on_glass = |p: Vec2| Vec2::new(0.3 + 0.29 * p.x, 0.5 - 0.48 * p.y);
            disc(tail, centre, 0.082, 1.0, on_glass, place);
            let rim: Vec<(Vec3, f32)> = [(0.0, 0.1), (0.03, 0.094), (0.032, 0.084)]
                .map(|(z, r)| (place(centre + Vec3::Z * z), r))
                .to_vec();
            dark.tube(&rim, 14, Vec2::ONE, black);
        }
        return;
    }
    let (inner, low, high) = match shape.style.tail {
        TailLamps::Bar => (0.03, 0.76, 0.86),
        _ => (shape.across(0.45), 0.685, 0.875),
    };
    let (low, high) = (shape.on_tail(low), shape.on_tail(high));
    let lamp = |x: f32, y: f32| place(Vec3::new(x, y, end + 0.014));
    tail.quad(
        [
            lamp(inner, low),
            lamp(outer, low),
            lamp(outer, high),
            lamp(inner, high),
        ],
        UNIT_SQUARE,
        WHITE,
        Vec3::Z,
    );
    let (across, up) = ((inner + outer) / 2.0, (low + high) / 2.0);
    let (wide, tall) = (outer - inner, high - low);
    const RIM: f32 = 0.022;
    for (x, y, w, h) in [
        (across, high + RIM / 2.0, wide + 2.0 * RIM, RIM),
        (across, low - RIM / 2.0, wide + 2.0 * RIM, RIM),
        (inner - RIM / 2.0, up, RIM, tall),
        (outer + RIM / 2.0, up, RIM, tall),
    ] {
        dark.cuboid(
            place(Vec3::new(x, y, end + 0.022)),
            Vec3::new(w, h, 0.05),
            Quat::IDENTITY,
            black,
        );
    }
}

/// A round pane. It faces forwards when `facing` is -1.
pub(crate) fn disc(
    mesh: &mut Mesh,
    centre: Vec3,
    radius: f32,
    facing: f32,
    on_glass: impl Fn(Vec2) -> Vec2,
    place: impl Fn(Vec3) -> Vec3,
) {
    const SIDES: usize = 16;
    let round = |i: usize| Vec2::from_angle(i as f32 / SIDES as f32 * std::f32::consts::TAU);
    let rim = |i: usize| centre + (round(i) * radius).extend(0.0);
    let bulge = Vec3::Z * facing * radius * 0.2;
    for i in 0..SIDES {
        mesh.triangle(
            [centre + bulge, rim(i), rim(i + 1)].map(&place),
            [Vec2::ZERO, round(i), round(i + 1)].map(&on_glass),
            WHITE,
            Vec3::Z * facing,
        );
    }
}

/// A round headlamp in its housing.
pub(crate) fn round_lamp(dark: &mut Mesh, lamps: &mut Mesh, centre: Vec3, radius: f32) {
    dark.tube(
        &[
            (centre + Vec3::Z * radius * 1.27, radius * 0.3),
            (centre + Vec3::Z * radius * 0.98, radius * 0.83),
            (centre - Vec3::Z * radius * 0.25, radius * 1.1),
        ],
        10,
        Vec2::ONE,
        [0.07, 0.07, 0.07, 1.0],
    );
    let on_glass = |p: Vec2| Vec2::splat(0.5) + p * Vec2::new(0.5, -0.5);
    let front = centre - Vec3::Z * radius * 0.22;
    disc(lamps, front, radius, -1.0, on_glass, |p| p);
}

fn bonnet(shape: &BodyShape) -> CarPart {
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    const ROWS: usize = 9;
    let mut places: Vec<f32> = (0..=ROWS)
        .map(|i| {
            lerp(
                shape.front,
                shape.screen_base + 0.02,
                i as f32 / ROWS as f32,
            )
        })
        .collect();
    if let Some(plan) = shape.drawing {
        shape.add_knots(&mut places, &[plan.deck, plan.haunch, plan.plan]);
    }
    let rows: Vec<Vec<Vec3>> = places
        .into_iter()
        .map(|z| {
            (-6..=6)
                .map(|k| shape.round_off(shape.lid_at(z, k as f32 / 6.0)))
                .collect()
        })
        .collect();
    sheet(&mut paint, shape, &rows, true, WHITE, Vec3::Y);
    // Turned down along the sides, so that no gap opens to the wings.
    for (k, out) in [(0, Vec3::NEG_X), (12, Vec3::X)] {
        let lip = |row: &Vec<Vec3>| vec![row[k], row[k] - Vec3::Y * 0.03];
        let lips: Vec<Vec<Vec3>> = rows.iter().map(lip).collect();
        sheet(&mut paint, shape, &lips, true, WHITE, out);
    }
    if shape.drawing.is_none() {
        let top = shape.shoulder(shape.front);
        close_edge(&mut paint, &rows[0], |_| top, Vec3::NEG_Z);
    }
    if shape.style.hood == Hood::Intake {
        // Air intake standing up through the bonnet.
        let z = shape.screen_base - 0.62;
        let y = shape.deck(z) + 0.05;
        dark.cuboid(
            Vec3::new(0.0, y + 0.035, z - 0.3),
            Vec3::new(0.44, 0.075, 0.03),
            Quat::IDENTITY,
            [0.03, 0.03, 0.03, 1.0],
        );
        let first = paint.positions.len();
        paint.cuboid(
            Vec3::new(0.0, y + 0.03, z),
            Vec3::new(0.52, 0.1, 0.6),
            Quat::from_rotation_x(0.03),
            WHITE,
        );
        for i in first..paint.positions.len() {
            paint.uvs[i] = livery_uv(shape, paint.positions[i], true);
        }
    }
    let vents = if shape.style.hood == Hood::Vents {
        3
    } else {
        0
    };
    for x in [-0.27, 0.27] {
        for k in 0..vents {
            let z = shape.front + 0.66 + 0.085 * k as f32;
            dark.cuboid(
                Vec3::new(x, shape.deck(z) + 0.047, z),
                Vec3::new(0.24, 0.018, 0.045),
                Quat::from_rotation_x(0.35),
                [0.05, 0.05, 0.05, 1.0],
            );
        }
    }
    CarPart {
        part: Part::Bonnet,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// Bumper wrapped round one end of the car. `end` is -1 at the front.
fn bumper_skin(shape: &BodyShape, end: f32, low: f32, high: f32, depth: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let z_end = if end < 0.0 { shape.front } else { shape.rear };
    // Profile from the bottom lip to the top edge, as height and overhang.
    let profile = [
        (low, depth * 0.55),
        (lerp(low, high, 0.12), depth),
        (lerp(low, high, 0.8), depth * 0.9),
        (high, 0.0),
    ];
    let rows: Vec<Vec<Vec3>> = profile
        .into_iter()
        .map(|(y, overhang)| {
            (-7..=7)
                .map(|k| {
                    let t = k as f32 / 7.0;
                    // The outer steps run back along the sides.
                    let round = smoothstep(0.62, 1.0, t.abs());
                    let half = shape.side(z_end, y) + overhang * 0.35 + 0.012;
                    let back = 0.3 * round.powi(2);
                    let wide = (t.abs() / 0.86).min(1.0);
                    let z = z_end + end * (overhang * (1.0 - round * 0.5) + 0.03 - back);
                    let half = half.max(shape.side(z, y) + 0.012);
                    Vec3::new(half * wide * t.signum(), y, z)
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for k in 0..14 {
            let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            let middle = (p[0] + p[2]) * 0.5;
            let out = Vec3::new(middle.x * 0.8, 0.1, end * 0.7);
            mesh.quad(p, [PLAIN_UV; 4], WHITE, out);
        }
    }
    mesh
}

/// The skin of a bumper, painted or bright.
fn bumper(shape: &BodyShape, end: f32) -> (Material, Mesh) {
    let height = |y: f32| {
        if end < 0.0 {
            shape.on_nose(y)
        } else {
            shape.on_tail(y)
        }
    };
    if shape.style.chrome {
        let mut mesh = bumper_skin(shape, end, height(0.4), height(0.4) + 0.12, 0.13);
        mesh.colours.fill([0.82, 0.82, 0.84, 1.0]);
        return (Material::Metal, mesh);
    }
    let (low, high, depth) = if end < 0.0 {
        (0.2, 0.56, 0.12)
    } else {
        (0.24, 0.6, 0.09)
    };
    let skin = bumper_skin(shape, end, height(low), height(high), depth);
    (Material::Paint, skin)
}

fn front_bumper(shape: &BodyShape) -> CarPart {
    let z = shape.front;
    let mut dark = Mesh::default();
    let mut lamps = Mesh::default();
    let mut metal = Mesh::default();
    let black = [0.03, 0.03, 0.03, 1.0];
    let (up, wide) = (|y: f32| shape.on_nose(y), |x: f32| shape.across(x));
    let tall = (shape.nose_height - shape.sill) / 0.47;

    if !shape.style.chrome {
        // Lower intake and side ducts.
        dark.cuboid(
            Vec3::new(0.0, up(0.37), z - 0.145),
            Vec3::new(wide(0.82), 0.17 * tall, 0.02),
            Quat::IDENTITY,
            black,
        );
        for side in [-1.0, 1.0] {
            dark.cuboid(
                Vec3::new(side * wide(0.58), up(0.36), z - 0.13),
                Vec3::new(wide(0.2), 0.13 * tall, 0.03),
                Quat::from_rotation_y(-side * 0.18),
                black,
            );
        }
        // Family cars do without a splitter.
        if shape.style.wing != Wing::None || shape.style.hood != Hood::Plain {
            dark.cuboid(
                Vec3::new(0.0, up(0.19), z - 0.09),
                Vec3::new(wide(1.5), 0.025, 0.22),
                Quat::IDENTITY,
                black,
            );
        }
    }

    // Grille.
    let (centre, bright) = (up(0.645), [0.8, 0.8, 0.82, 1.0]);
    let grille = Vec3::new(wide(0.74), 0.11 * tall, 0.03);
    if shape.style.grille != Grille::Closed {
        dark.cuboid(
            Vec3::new(0.0, centre, z - 0.035),
            grille,
            Quat::IDENTITY,
            black,
        );
    }
    match shape.style.grille {
        Grille::Bars => {
            for k in 0..2 {
                dark.cuboid(
                    Vec3::new(0.0, centre + (0.04 * k as f32 - 0.02) * tall, z - 0.055),
                    Vec3::new(wide(0.7), 0.01, 0.015),
                    Quat::IDENTITY,
                    [0.45, 0.45, 0.45, 1.0],
                );
            }
        }
        Grille::Chrome => {
            for k in -1..=1 {
                metal.cuboid(
                    Vec3::new(0.0, centre + k as f32 * grille.y * 0.5, z - 0.055),
                    Vec3::new(grille.x + 0.02, 0.016, 0.02),
                    Quat::IDENTITY,
                    bright,
                );
            }
        }
        Grille::Slots => {
            for k in -3..=3 {
                dark.cuboid(
                    Vec3::new(k as f32 * grille.x / 7.0, centre, z - 0.055),
                    Vec3::new(0.035, grille.y, 0.02),
                    Quat::IDENTITY,
                    [0.5, 0.5, 0.52, 1.0],
                );
            }
        }
        Grille::Closed => {}
    }

    // Headlamps.
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, back: f32| Vec3::new(side * wide(x), up(y), z - 0.045 + back);
        let frame = match shape.style.head {
            HeadLamps::Slanted => [
                p(0.4, 0.585, 0.0),
                p(0.72, 0.595, 0.012),
                p(0.715, 0.715, 0.012),
                p(0.4, 0.7, 0.0),
            ],
            HeadLamps::Slim => [
                p(0.38, 0.65, 0.0),
                p(0.74, 0.675, 0.012),
                p(0.74, 0.725, 0.012),
                p(0.38, 0.69, 0.0),
            ],
            HeadLamps::Round => {
                let centre = p(0.57, 0.645, 0.02);
                round_lamp(&mut dark, &mut lamps, centre, 0.1);
                continue;
            }
            HeadLamps::Twin => {
                for x in [0.49, 0.67] {
                    let centre = p(x, 0.645, 0.02);
                    round_lamp(&mut dark, &mut lamps, centre, 0.072);
                }
                continue;
            }
        };
        dark.quad(frame, UNIT_SQUARE, [0.08, 0.08, 0.08, 1.0], Vec3::NEG_Z);
        let middle = frame.iter().sum::<Vec3>() / 4.0;
        lamps.quad(
            frame.map(|q| middle + (q - middle) * 0.84 - Vec3::Z * 0.012),
            UNIT_SQUARE,
            WHITE,
            Vec3::NEG_Z,
        );
    }
    CarPart {
        part: Part::FrontBumper,
        surfaces: vec![
            bumper(shape, -1.0),
            (Material::Plastic, dark),
            (Material::HeadLamp, lamps),
            (Material::Metal, metal),
        ],
    }
}

fn rear_bumper(shape: &BodyShape) -> CarPart {
    let mut dark = Mesh::default();
    let z = shape.rear;
    if !shape.style.chrome {
        let y = shape.on_tail(0.29);
        dark.cuboid(
            Vec3::new(0.0, y, z + 0.09),
            Vec3::new(0.9, 0.12, 0.05),
            Quat::from_rotation_x(0.3),
            [0.05, 0.05, 0.05, 1.0],
        );
        for k in -2..=2 {
            dark.cuboid(
                Vec3::new(k as f32 * 0.17, y - 0.02, z + 0.12),
                Vec3::new(0.012, 0.11, 0.09),
                Quat::IDENTITY,
                [0.09, 0.09, 0.09, 1.0],
            );
        }
    }
    CarPart {
        part: Part::RearBumper,
        surfaces: vec![bumper(shape, 1.0), (Material::Plastic, dark)],
    }
}

fn wing(shape: &BodyShape) -> CarPart {
    let tail = shape.shoulder(shape.rear);
    // Where it stands, half its width, and how tall its stands are.
    let (y, z, half, stand) = match shape.style.wing {
        Wing::Racing => (tail + 0.34, shape.rear - 0.08, shape.half_width - 0.06, 0.4),
        Wing::Lip | Wing::None => (tail + 0.05, shape.rear - 0.1, shape.half_width - 0.2, 0.1),
        Wing::Rally => (
            shape.roof_height + 0.05,
            shape.roof_rear + 0.3,
            shape.roof_half_width + 0.1,
            0.22,
        ),
    };
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    // Curved blade: under and over surfaces from leading to trailing edge.
    let profile = [
        (-0.17, 0.0, 0.0),
        (-0.09, 0.03, -0.012),
        (0.03, 0.045, 0.01),
        (0.15, 0.085, 0.075),
    ];
    for pair in profile.windows(2) {
        for (upper, out) in [(true, Vec3::Y), (false, Vec3::NEG_Y)] {
            let at = |x: f32, (dz, top, bottom): (f32, f32, f32)| {
                Vec3::new(x, y + if upper { top } else { bottom }, z + dz)
            };
            let p = [
                at(-half, pair[0]),
                at(half, pair[0]),
                at(half, pair[1]),
                at(-half, pair[1]),
            ];
            let accent = [shape.accent[0], shape.accent[1], shape.accent[2], 1.0];
            dark.quad(p, UNIT_SQUARE, accent, out);
        }
    }
    for side in [-1.0, 1.0] {
        paint.cuboid(
            Vec3::new(side * half, y + 0.02, z),
            Vec3::new(0.02, if stand < 0.2 { 0.06 } else { 0.13 }, 0.34),
            Quat::IDENTITY,
            WHITE,
        );
        dark.cuboid(
            Vec3::new(side * 0.36, y + 0.03 - stand / 2.0, z - 0.12),
            Vec3::new(0.025, stand, 0.14),
            Quat::from_rotation_x(0.3),
            [0.05, 0.05, 0.05, 1.0],
        );
    }
    paint.uvs.fill(PLAIN_UV);
    CarPart {
        part: Part::Wing,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// Row of four round lamps across the nose.
fn lamp_pod(shape: &BodyShape) -> CarPart {
    let mut dark = Mesh::default();
    let mut lamps = Mesh::default();
    let (y, z) = (shape.nose_height + 0.13, shape.front - 0.02);
    dark.cuboid(
        Vec3::new(0.0, y - 0.09, z + 0.05),
        Vec3::new(1.0, 0.03, 0.05),
        Quat::IDENTITY,
        [0.06, 0.06, 0.06, 1.0],
    );
    for k in 0..4 {
        let centre = Vec3::new((k as f32 - 1.5) * 0.255, y, z);
        round_lamp(&mut dark, &mut lamps, centre, 0.102);
    }
    CarPart {
        part: Part::LampPod,
        surfaces: vec![(Material::Plastic, dark), (Material::HeadLamp, lamps)],
    }
}

fn mirror(shape: &BodyShape, part: Part, side: f32) -> CarPart {
    let z = shape.screen_base + 0.32;
    let y = shape.shoulder(z);
    let x = shape.side(z, y);
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    paint.cuboid(
        Vec3::new(side * (x + 0.12), y + 0.08, z),
        Vec3::new(0.18, 0.12, 0.08),
        Quat::from_rotation_y(-side * 0.2),
        WHITE,
    );
    paint.uvs.fill(PLAIN_UV);
    dark.cuboid(
        Vec3::new(side * (x + 0.02), y + 0.03, z),
        Vec3::new(0.12, 0.03, 0.05),
        Quat::from_rotation_z(side * 0.4),
        [0.05, 0.05, 0.05, 1.0],
    );
    CarPart {
        part,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// Scratches paint around a hit: the alpha of its colour goes from 1 towards 0.
pub fn scrape(paint: &mut Mesh, point: Vec3, severity: f32) {
    let radius = 0.55 + 0.65 * severity;
    for (p, colour) in paint.positions.iter().zip(&mut paint.colours) {
        let away = ((*p - point) * Vec3::new(1.0, 0.6, 1.0)).length() / radius;
        if away < 1.0 {
            colour[3] = (colour[3] - (0.35 + severity) * (1.0 - away)).max(0.0);
        }
    }
}

/// Pushes in the metal around a hit. `point` and `push` use the model's axes.
/// `original` is the undamaged mesh; it limits how far a point can move.
pub fn dent(mesh: &mut Mesh, original: &Mesh, point: Vec3, push: Vec3, severity: f32) {
    const MOST: f32 = 0.34;
    let radius = 0.55 + 0.65 * severity;
    let depth = 0.09 + 0.38 * severity;
    let crumple = Noise::new(7);
    let mut moved = false;
    for (p, start) in mesh.positions.iter_mut().zip(&original.positions) {
        // Hits are reported at mid height, so height counts for less.
        let away = ((*p - point) * Vec3::new(1.0, 0.6, 1.0)).length() / radius;
        if away >= 1.0 {
            continue;
        }
        let lumps = crumple.at(start.x * 7.0 + start.y * 5.0, start.z * 7.0 - start.y * 4.0);
        let amount = depth * (1.0 - away * away).powi(2) * (0.8 + 0.5 * lumps);
        let shift = push * amount + Vec3::new(0.0, 0.25 * lumps * amount, 0.0);
        *p = *start + (*p + shift - *start).clamp_length_max(MOST);
        moved = true;
    }
    if moved {
        mesh.smooth(CREASE);
    }
}
