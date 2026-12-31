//! Rocks: a ball cut flat from a few sides, which leaves the facets and edges
//! that broken stone has.

use glam::{Quat, Vec2, Vec3};

use crate::mesh::Mesh;
use crate::rng::Rng;
use crate::tree::Detail;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rock {
    /// About as high as a bonnet. Stops a car.
    Boulder,
    /// Wide and low, sticking out of the ground. Stops a car as well.
    Slab,
    /// A handful of small ones, to drive over.
    Stones,
}

impl Rock {
    pub const ALL: [Rock; 3] = [Rock::Boulder, Rock::Slab, Rock::Stones];

    /// What a car runs into, for a rock one unit in size: circles, as how far
    /// along its length and how large.
    pub fn footprint(self) -> &'static [(f32, f32)] {
        match self {
            Rock::Boulder => &[(0.0, 0.46)],
            Rock::Slab => &[(-0.42, 0.38), (0.42, 0.38)],
            Rock::Stones => &[],
        }
    }
}

pub const VARIANTS: usize = 3;

/// A rock of about one metre, with the ground at height 0. From further away
/// it is the same rock with fewer facets.
pub fn rock(kind: Rock, variant: usize, detail: Detail) -> Mesh {
    let fine = match detail {
        Detail::Near => 2,
        Detail::Middle => 0,
    };
    let mut rng = Rng::stream(variant as u32 + 1, 0x80C4 + kind as u32);
    let mut mesh = Mesh::default();
    match kind {
        Rock::Boulder => {
            let size = Vec3::new(0.62, 0.55, 0.52);
            lump(&mut mesh, &mut rng, Vec3::Y * 0.22, size, fine);
            // A piece that broke off.
            let beside = Vec3::new(rng.range(0.5, 0.68), 0.06, rng.range(-0.3, 0.3));
            lump(&mut mesh, &mut rng, beside, Vec3::splat(0.19), fine / 2);
        }
        Rock::Slab => {
            let size = Vec3::new(0.95, 0.3, 0.55);
            lump(&mut mesh, &mut rng, Vec3::Y * 0.08, size, fine);
            let above = Vec3::new(rng.range(-0.3, 0.3), 0.24, 0.12);
            lump(&mut mesh, &mut rng, above, size * 0.55, fine / 2);
        }
        Rock::Stones => {
            for _ in 0..7 {
                let at = Vec3::new(rng.range(-0.55, 0.55), 0.015, rng.range(-0.55, 0.55));
                let size = 0.035 + 0.09 * rng.unit() * rng.unit();
                lump(&mut mesh, &mut rng, at, Vec3::new(1.2, 0.8, 1.0) * size, 0);
            }
        }
    }
    mesh
}

/// One rock around `centre`, about `size` from there to its sides.
fn lump(mesh: &mut Mesh, rng: &mut Rng, centre: Vec3, size: Vec3, detail: u32) {
    let mut any = || {
        Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        )
    };
    let cuts: Vec<(Vec3, f32)> = (0..11)
        .map(|k| {
            let out = any().normalize_or(Vec3::Y);
            (out, 0.68 + 0.026 * k as f32)
        })
        .collect();
    let turn = Quat::from_scaled_axis(any() * 0.35);
    let shaped = |way: Vec3| {
        let reach = cuts
            .iter()
            .map(|(out, away)| away / way.dot(*out).max(0.05))
            .fold(1.0, f32::min);
        centre + turn * (way * reach * size)
    };
    for face in ball(detail) {
        let corners = face.map(shaped);
        let out = corners.iter().sum::<Vec3>() / 3.0 - centre;
        // Buried parts are never seen.
        if corners.iter().all(|p| p.y < -0.05) {
            continue;
        }
        let light = 0.86 + 0.28 * ((out.x * 91.0 + out.z * 47.0).sin() * 0.5 + 0.5);
        let colour = [light, light, light, 1.0];
        mesh.triangle(corners, [Vec2::ZERO; 3], colour, out);
    }
}

/// The faces of a ball: an octahedron with every face cut in four, `detail`
/// times over and once more.
fn ball(detail: u32) -> Vec<[Vec3; 3]> {
    let mut faces = Vec::new();
    for x in [Vec3::X, Vec3::NEG_X] {
        for y in [Vec3::Y, Vec3::NEG_Y] {
            for z in [Vec3::Z, Vec3::NEG_Z] {
                faces.push([x, y, z]);
            }
        }
    }
    for _ in 0..=detail {
        faces = faces
            .into_iter()
            .flat_map(|[a, b, c]| {
                let [ab, bc, ca] = [a + b, b + c, c + a].map(Vec3::normalize);
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            })
            .collect();
    }
    faces
}
