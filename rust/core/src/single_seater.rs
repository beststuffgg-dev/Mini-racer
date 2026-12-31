//! Racing cars with one seat and wheels that stand free of the body.

use glam::{Quat, Vec2, Vec3};

use crate::car_model::{CarPart, Material, Part, mirrored, round_lamp};
use crate::car_shape::{BodyShape, TUB};
use crate::details;
use crate::livery::{PLAIN_UV, livery_uv};
use crate::mesh::{Mesh, UNIT_SQUARE, WHITE};

const BLACK: [f32; 4] = [0.045, 0.045, 0.05, 1.0];

/// A skin over cross-sections. Each is a ring of the same number of points.
fn skin(mesh: &mut Mesh, shape: &BodyShape, rings: &[Vec<Vec3>]) {
    for pair in rings.windows(2) {
        let count = pair[0].len();
        let middle = |ring: &[Vec3]| ring.iter().sum::<Vec3>() / count as f32;
        let axis = (middle(&pair[0]) + middle(&pair[1])) / 2.0;
        for k in 0..count {
            let next = (k + 1) % count;
            let p = [pair[0][k], pair[0][next], pair[1][next], pair[1][k]];
            let out = (p[0] + p[2]) / 2.0 - axis;
            let from_above = out.y > out.x.abs();
            mesh.quad(p, p.map(|p| livery_uv(shape, p, from_above)), WHITE, out);
        }
    }
}

/// A box with its corners cut off, seen from the front.
fn section(z: f32, middle: f32, half: f32, low: f32, high: f32) -> Vec<Vec3> {
    let cut = (half * 0.45).min((high - low) * 0.35);
    [
        (half - cut, high),
        (half, high - cut),
        (half, low + cut * 0.5),
        (half - cut * 0.5, low),
        (cut * 0.5 - half, low),
        (-half, low + cut * 0.5),
        (-half, high - cut),
        (cut - half, high),
    ]
    .map(|(x, y)| Vec3::new(middle + x, y, z))
    .to_vec()
}

/// A wing blade with plates at its ends.
fn blade(shape: &BodyShape, at: Vec3, half: f32, depth: f32, plate: f32) -> (Mesh, Mesh) {
    let (mut paint, mut dark) = (Mesh::default(), Mesh::default());
    let [r, g, b] = shape.accent;
    for (k, lift) in [0.0, 0.07].into_iter().enumerate() {
        dark.cuboid(
            at + Vec3::new(0.0, lift, (k as f32 - 0.4) * depth * 0.6),
            Vec3::new(2.0 * half, 0.022, depth * 0.6),
            Quat::from_rotation_x(-0.16 - 0.2 * k as f32),
            [r, g, b, 1.0],
        );
    }
    for side in [-1.0, 1.0] {
        paint.cuboid(
            at + Vec3::new(side * half, plate * 0.2, 0.0),
            Vec3::new(0.02, plate, depth * 1.25),
            Quat::IDENTITY,
            WHITE,
        );
    }
    paint.uvs.fill(PLAIN_UV);
    (paint, dark)
}

pub(crate) fn parts(shape: &BodyShape) -> Vec<CarPart> {
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    let mut lamps = Mesh::default();
    let mut tail = Mesh::default();
    let mut metal = Mesh::default();

    let place = |along: f32| shape.front + along;
    let tub: Vec<Vec<Vec3>> = match shape.drawing {
        Some(plan) => plan
            .tub
            .iter()
            .map(|&(along, half, low, high)| section(place(along), 0.0, half, low, high))
            .collect(),
        None => TUB
            .iter()
            .map(|&(z, half, low, high)| section(z, 0.0, half, low, high))
            .collect(),
    };
    skin(&mut paint, shape, &tub);
    for (ring, out) in [(&tub[0], Vec3::NEG_Z), (&tub[tub.len() - 1], Vec3::Z)] {
        for k in 1..ring.len() - 1 {
            dark.triangle([ring[0], ring[k], ring[k + 1]], [Vec2::ZERO; 3], BLACK, out);
        }
    }

    let pods: Vec<(f32, f32, f32, f32, f32)> = match shape.drawing {
        Some(plan) => plan
            .pods
            .iter()
            .map(|&(along, middle, half, low, high)| (place(along), middle, half, low, high))
            .collect(),
        None => vec![
            (-0.15, 0.48, 0.2, 0.15, 0.46),
            (0.1, 0.5, 0.24, 0.13, 0.5),
            (0.7, 0.46, 0.22, 0.13, 0.47),
            (1.25, 0.28, 0.12, 0.15, 0.34),
        ],
    };
    for side in [-1.0, 1.0] {
        // Pods with an air intake at the front, tapering to the gearbox.
        let pod: Vec<Vec<Vec3>> = pods
            .iter()
            .map(|&(z, middle, half, low, high)| section(z, side * middle, half, low, high))
            .collect();
        skin(&mut paint, shape, &pod);
        let intake: Vec<Vec3> = pod.first().map_or(vec![], |ring| {
            ring.iter().map(|p| *p + Vec3::Z * 0.02).collect()
        });
        for k in 1..intake.len().max(1) - 1 {
            let face = [intake[0], intake[k], intake[k + 1]];
            dark.triangle(face, [Vec2::ZERO; 3], BLACK, Vec3::NEG_Z);
        }
        if shape.drawing.is_none() {
            let at = Vec3::new(side * 0.5, 0.31, -0.18);
            round_lamp(&mut dark, &mut lamps, at, 0.06);
        }

        // Arms that carry the wheels.
        for (axle, inner) in [(shape.front_axle, 0.17), (shape.rear_axle, 0.16)] {
            for (y, reach) in [(0.2, 0.2), (0.4, 0.14)] {
                for lean in [-1.0, 1.0] {
                    let from = Vec3::new(side * inner, y + 0.02, axle + lean * reach);
                    let to = Vec3::new(side * (shape.half_track - 0.1), y, axle);
                    dark.tube(&[(from, 0.014), (to, 0.014)], 5, Vec2::ONE, BLACK);
                }
            }
        }
    }

    // The seat, and the driver's helmet over its edge.
    let hole = [(-0.28, 0.17), (0.4, 0.24)].map(|(z, x)| Vec3::new(x, 0.685, z));
    dark.quad(
        [mirrored(hole[0]), hole[0], hole[1], mirrored(hole[1])],
        UNIT_SQUARE,
        BLACK,
        Vec3::Y,
    );
    let [r, g, b] = shape.accent;
    let helmet: Vec<(Vec3, f32)> = (0..=6)
        .map(|i| {
            let angle = std::f32::consts::PI * i as f32 / 6.0;
            let height = 0.76 - 0.14 * angle.cos();
            (Vec3::new(0.0, height, 0.2), 0.012 + 0.125 * angle.sin())
        })
        .collect();
    dark.tube(&helmet, 12, Vec2::ONE, [r, g, b, 1.0]);
    dark.cuboid(
        Vec3::new(0.0, 0.775, 0.1),
        Vec3::new(0.17, 0.05, 0.08),
        Quat::IDENTITY,
        BLACK,
    );
    let screen = [
        Vec3::new(-0.16, 0.64, -0.3),
        Vec3::new(0.16, 0.64, -0.3),
        Vec3::new(0.13, 0.74, -0.16),
        Vec3::new(-0.13, 0.74, -0.16),
    ];
    let mut glass = Mesh::default();
    glass.quad(screen, UNIT_SQUARE, WHITE, Vec3::new(0.0, 0.5, -1.0));

    let shell = |paint, glass, dark, lamps, tail, metal| CarPart {
        part: Part::Shell,
        surfaces: vec![
            (Material::Paint, paint),
            (Material::Glass, glass),
            (Material::Plastic, dark),
            (Material::HeadLamp, lamps),
            (Material::TailLamp, tail),
            (Material::Metal, metal),
        ],
    };
    if let Some(plan) = shape.drawing {
        let mut parts = vec![shell(paint, glass, dark, lamps, tail, metal)];
        if plan.mirrors {
            parts.extend(mirrors(shape));
        }
        details::fit(shape, plan, &mut parts);
        return parts;
    }

    // Rain lamp and exhaust.
    let lamp = [(-0.07, 0.29), (0.07, 0.29), (0.07, 0.39), (-0.07, 0.39)];
    tail.quad(
        lamp.map(|(x, y)| Vec3::new(x, y, 2.02)),
        UNIT_SQUARE,
        WHITE,
        Vec3::Z,
    );
    metal.tube(
        &[
            (Vec3::new(0.0, 0.5, 1.6), 0.05),
            (Vec3::new(0.0, 0.5, 2.06), 0.055),
        ],
        8,
        Vec2::ONE,
        [0.5, 0.48, 0.45, 1.0],
    );
    for side in [-1.0, 1.0] {
        dark.cuboid(
            Vec3::new(side * 0.12, 0.62, 1.86),
            Vec3::new(0.02, 0.56, 0.16),
            Quat::IDENTITY,
            BLACK,
        );
        dark.cuboid(
            Vec3::new(side * 0.12, 0.2, -2.12),
            Vec3::new(0.02, 0.14, 0.2),
            Quat::IDENTITY,
            BLACK,
        );
    }

    let front = blade(
        shape,
        Vec3::new(0.0, 0.13, -2.2),
        shape.half_width - 0.04,
        0.36,
        0.2,
    );
    let rear = blade(shape, Vec3::new(0.0, 0.9, 1.95), 0.56, 0.34, 0.42);
    let wing = |part: Part, (paint, dark): (Mesh, Mesh)| CarPart {
        part,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    };
    let mut parts = vec![
        shell(paint, glass, dark, lamps, tail, metal),
        wing(Part::FrontBumper, front),
        wing(Part::Wing, rear),
    ];
    parts.extend(mirrors(shape));
    parts
}

fn mirrors(shape: &BodyShape) -> [CarPart; 2] {
    let half = shape.half_width.min(0.42);
    [(Part::LeftMirror, -1.0), (Part::RightMirror, 1.0)].map(|(part, side)| {
        let mut paint = Mesh::default();
        paint.cuboid(
            Vec3::new(side * half, 0.7, -0.3),
            Vec3::new(0.15, 0.08, 0.05),
            Quat::IDENTITY,
            WHITE,
        );
        paint.uvs.fill(PLAIN_UV);
        let mut dark = Mesh::default();
        let arm = [
            Vec3::new(side * 0.26, 0.6, -0.3),
            Vec3::new(side * 0.4, 0.69, -0.3),
        ];
        dark.tube(&arm.map(|p| (p, 0.01)), 5, Vec2::ONE, BLACK);
        CarPart {
            part,
            surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
        }
    })
}
