//! Car bodies built from numbers, and the way they crumple.
//!
//! The model's origin is the centre of the car at ground level. Panels that
//! can fall off are separate parts.

use glam::{Quat, Vec2, Vec3};

use crate::blueprint::follow;
use crate::cabin::{cabin, cockpit, foot_at};
use crate::car_shape::{BodyShape, Cabin};
use crate::details;
use crate::lerp;
use crate::livery::{LIVERY, NUMBER_AT, NUMBER_SIZE, PLAIN_UV, livery_uv};
use crate::mesh::{Colour, Mesh, UNIT_SQUARE, WHITE};
use crate::noise::Noise;
use crate::single_seater;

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
    let mut parts = vec![shell(shape), bonnet(shape)];
    if shape.drawing.mirrors {
        parts.push(mirror(shape, Part::LeftMirror, -1.0));
        parts.push(mirror(shape, Part::RightMirror, 1.0));
    }
    details::fit(shape, &mut parts);
    parts
}

fn shell(shape: &BodyShape) -> CarPart {
    let plan = shape.drawing;
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    let mut glass = Mesh::default();

    // Sides, with extra slices around the arches so they come out round.
    let mut slices: Vec<f32> = (0..=20)
        .map(|i| lerp(shape.front, shape.rear, i as f32 / 20.0))
        .collect();
    let lines = [plan.deck, plan.haunch, plan.plan, plan.under];
    shape.add_knots(&mut slices, &lines);
    // Heights of the points on the sides, from the bottom edge to the top.
    let rows_up: Vec<f32> = plan.section.iter().map(|p| p.0).collect();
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

        let arches = [shape.front_axle, shape.rear_axle].into_iter();
        let arches = arches.zip(plan.flare);
        for (axle, flare) in arches.clone() {
            flares(shape, axle, flare, &mut paint, place);
        }
        // Dark lining inside each wheel arch.
        for (axle, flare) in arches {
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
                let inner = foot_at(shape, z).x.min(x);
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
        let steps = if plan.number.is_some() { STEPS } else { 0 };
        let (_, along, high) = plan.number.unwrap_or_default();
        let (middle, low) = (shape.front + along, high - 0.22);
        let plate = |i: usize, k: usize| {
            let (u, v) = (i as f32 / STEPS as f32, k as f32 / STEPS as f32);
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
    }

    // Floor.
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
    close_ends(shape, &rows_up, &mut paint);

    match shape.style.cabin {
        Cabin::Open => cockpit(shape, &mut paint, &mut glass, &mut dark),
        _ => cabin(shape, &mut paint, &mut glass, &mut dark),
    }

    CarPart {
        part: Part::Shell,
        surfaces: vec![
            (Material::Paint, paint),
            (Material::Glass, glass),
            (Material::Plastic, dark),
        ],
    }
}

/// The rim of a wheel arch, standing out from the side.
fn flares(
    shape: &BodyShape,
    axle: f32,
    flare: f32,
    paint: &mut Mesh,
    place: impl Fn(Vec3) -> Vec3,
) {
    // How far from the arch's edge, and how far out.
    let profile = if shape.drawing.boxy {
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
    let end = match shape.style.cabin {
        Cabin::Pickup => shape.rear,
        // The lid of the boot goes all the way across.
        _ => shape.window_rear + 0.02,
    };
    let mut places: Vec<f32> = (0..=8)
        .map(|i| lerp(shape.screen_base - 0.05, end, i as f32 / 8.0))
        .collect();
    let plan = shape.drawing;
    let lines = [plan.deck, plan.haunch, plan.waist, plan.plan];
    shape.add_knots(&mut places, &lines);
    places
}

/// The nose and the tail, from the lower edge up to the bonnet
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

fn bonnet(shape: &BodyShape) -> CarPart {
    let mut paint = Mesh::default();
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
    let plan = shape.drawing;
    shape.add_knots(&mut places, &[plan.deck, plan.haunch, plan.plan]);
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
    CarPart {
        part: Part::Bonnet,
        surfaces: vec![(Material::Paint, paint)],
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
