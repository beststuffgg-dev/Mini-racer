//! The steering wheel, and the needles of the dials: all that moves.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::{BLACK, Cockpit, Fittings, Kind, RED, STEEL, ball, cover, fan};
use crate::blueprint::Helm;
use crate::car_model::Material;
use crate::car_shape::{BodyShape, Cabin};
use crate::mesh::{Mesh, UNIT_SQUARE};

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
    if let Some(inside) = fittings.inside {
        return drawn(&inside.helm, &fittings);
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

/// A wheel after a car's drawing.
fn drawn(helm: &Helm, fittings: &Fittings) -> Vec<(Material, Mesh)> {
    let (mut trim, mut metal) = (Mesh::default(), Mesh::default());
    let radius = helm.radius;
    let [r, g, b] = helm.rim;
    let steps = 24;
    let arc = |from: f32, to: f32, steps: usize, thick: f32| -> Vec<(Vec3, f32)> {
        (0..=steps)
            .map(|k| {
                let (sin, cos) = (from + (to - from) * k as f32 / steps as f32).sin_cos();
                (Vec3::new(sin, cos, 0.0) * radius, thick)
            })
            .collect()
    };
    trim.tube(
        &arc(0.0, TAU, steps, helm.thick),
        7,
        Vec2::ONE,
        [r, g, b, 1.0],
    );
    for angle in helm.spokes {
        let turn = Quat::from_rotation_z(angle.to_radians());
        let spoke = turn * Vec3::Y * radius * 0.5 - Vec3::Z * 0.012;
        let size = Vec3::new(helm.spoke, radius, 0.008);
        if helm.spoke > 0.03 {
            trim.cuboid(spoke, size, turn, BLACK);
        } else {
            metal.cuboid(spoke, size, turn, STEEL);
        }
    }
    let hub = helm.hub;
    let column = [(Vec3::Z * -0.1, 0.03), (Vec3::Z * -0.02, hub.min(0.05))];
    trim.tube(&column, 10, Vec2::ONE, BLACK);
    if helm.square {
        let size = Vec3::new(2.4 * hub, 1.7 * hub, 0.026);
        trim.cuboid(Vec3::Z * -0.006, size, Quat::IDENTITY, BLACK);
    } else {
        let boss = [(-0.03, hub), (0.0, hub), (0.006, hub * 0.7)];
        let boss: Vec<(Vec3, f32)> = boss.map(|(z, r)| (Vec3::Z * z, r)).to_vec();
        trim.tube(&boss, 12, Vec2::ONE, BLACK);
        let cap: Vec<Vec3> = (0..12)
            .map(|k| {
                let (sin, cos) = (TAU * k as f32 / 12.0).sin_cos();
                Vec3::new(cos * hub * 0.7, sin * hub * 0.7, 0.006)
            })
            .collect();
        fan(&mut trim, &cap, fittings.bright, Vec3::Z);
    }
    if fittings.kind == Kind::Race {
        // Tells which way is up in the middle of a slide.
        let mark = arc(-0.09, 0.09, 2, helm.thick + 0.0015);
        trim.tube(&mark, 7, Vec2::ONE, [0.95, 0.7, 0.1, 1.0]);
    }
    cover(&mut trim);
    vec![(Material::Plastic, trim), (Material::Metal, metal)]
}
