//! A wheel, for any car.

use glam::{Affine3A, Quat, Vec3};

use crate::car_model::Material;
use crate::car_shape::{BodyShape, Rims};
use crate::mesh::{Colour, Mesh, UNIT_SQUARE};

/// One wheel, centred on its axle, with its outer face towards +X.
pub fn wheel(shape: &BodyShape) -> Vec<(Material, Mesh)> {
    const SIDES: usize = 22;
    let radius = shape.wheel_radius;
    let half = shape.tread;
    let point = |r: f32, x: f32, k: usize| {
        let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        Vec3::new(x, r * sin, r * cos)
    };
    let ring = |mesh: &mut Mesh, from: (f32, f32), to: (f32, f32), colour: Colour, out: f32| {
        for k in 0..SIDES {
            let p = [
                point(from.0, from.1, k),
                point(from.0, from.1, k + 1),
                point(to.0, to.1, k + 1),
                point(to.0, to.1, k),
            ];
            let middle = (p[0] + p[2]) * 0.5;
            let radial = Vec3::new(0.0, middle.y, middle.z).normalize();
            // `out` blends between facing sideways and facing outwards.
            mesh.quad(
                p,
                UNIT_SQUARE,
                colour,
                radial * out + Vec3::X * (1.0 - out.abs()) * middle.x.signum(),
            );
        }
    };
    let mut tyre = Mesh::default();
    let (rubber, tread) = ([0.045, 0.045, 0.045, 1.0], [0.065, 0.06, 0.055, 1.0]);
    let rim = radius * 0.68;
    for side in [-1.0, 1.0] {
        ring(
            &mut tyre,
            (rim, side * half * 0.9),
            (radius * 0.93, side * half),
            rubber,
            0.0,
        );
        ring(
            &mut tyre,
            (radius * 0.93, side * half),
            (radius, side * half * 0.8),
            tread,
            0.6,
        );
    }
    ring(
        &mut tyre,
        (radius, -half * 0.8),
        (radius, half * 0.8),
        tread,
        1.0,
    );
    // Tread blocks.
    for k in 0..SIDES {
        let angle = (k as f32 + 0.5) / SIDES as f32 * std::f32::consts::TAU;
        let lean = if k % 2 == 0 { 0.045 } else { -0.045 };
        tyre.cuboid(
            Vec3::new(lean, radius * angle.sin(), radius * angle.cos()),
            Vec3::new(0.085, 0.02, 0.05),
            Quat::from_rotation_x(-angle + std::f32::consts::FRAC_PI_2),
            rubber,
        );
    }

    let mut metal = Mesh::default();
    let white = [0.86, 0.86, 0.84, 1.0];
    ring(
        &mut metal,
        (rim, half * 0.92),
        (rim * 0.9, half * 0.75),
        white,
        0.0,
    );
    ring(
        &mut metal,
        (rim * 0.9, half * 0.75),
        (rim * 0.88, -half * 0.8),
        [0.3, 0.3, 0.3, 1.0],
        -1.0,
    );
    ring(
        &mut metal,
        (rim * 0.8, half * 0.05),
        (0.03, half * 0.05),
        [0.28, 0.27, 0.26, 1.0],
        0.0,
    );
    match shape.style.rims {
        Rims::Spokes(spokes) => {
            // Fewer spokes are wider.
            let wide = 0.045 * (8.0 / spokes as f32).powf(0.8);
            for k in 0..spokes {
                let turn = Quat::from_rotation_x(k as f32 / spokes as f32 * std::f32::consts::TAU);
                metal.cuboid(
                    turn * Vec3::new(0.0, rim * 0.5, 0.0) + Vec3::X * half * 0.62,
                    Vec3::new(0.03, rim * 0.88, wide),
                    turn * Quat::from_rotation_z(0.1),
                    white,
                );
            }
        }
        Rims::Steel => {
            let steel = [0.62, 0.62, 0.6, 1.0];
            for (from, to) in [
                ((rim * 0.9, half * 0.5), (rim * 0.55, half * 0.62)),
                ((rim * 0.55, half * 0.62), (rim * 0.4, half * 0.5)),
            ] {
                ring(&mut metal, from, to, steel, 0.0);
            }
            ring(
                &mut metal,
                (rim * 0.4, half * 0.5),
                (0.02, half * 0.95),
                white,
                0.0,
            );
        }
    }
    metal.cuboid(
        Vec3::X * half * 0.66,
        Vec3::new(0.05, 0.09, 0.09),
        Quat::IDENTITY,
        [0.5, 0.5, 0.5, 1.0],
    );
    tyre.smooth(0.7);
    metal.smooth(0.6);
    // Back of the wheel, so it is not see-through from inside.
    let mut back = Mesh::default();
    ring(
        &mut back,
        (rim, -half * 0.9),
        (0.02, -half * 0.7),
        [0.05, 0.05, 0.05, 1.0],
        0.0,
    );
    tyre.append(&back, Affine3A::IDENTITY);
    vec![(Material::Plastic, tyre), (Material::Metal, metal)]
}
