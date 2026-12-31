//! Triangle meshes, built up from simple shapes.

use std::collections::HashMap;

use glam::{Affine3A, Quat, Vec2, Vec3};

pub type Colour = [f32; 4];
pub const WHITE: Colour = [1.0; 4];

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub colours: Vec<Colour>,
    /// Clockwise triangles when seen from the front, as Godot expects.
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn vertex(&mut self, position: Vec3, normal: Vec3, uv: Vec2, colour: Colour) -> u32 {
        self.positions.push(position);
        self.normals.push(normal);
        self.uvs.push(uv);
        self.colours.push(colour);
        self.positions.len() as u32 - 1
    }

    /// Flat triangle whose front faces `outward`.
    pub fn triangle(&mut self, p: [Vec3; 3], uv: [Vec2; 3], colour: Colour, outward: Vec3) {
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let facing = normal.dot(outward) >= 0.0;
        let normal = if facing { normal } else { -normal };
        let i = [0, 1, 2].map(|k| self.vertex(p[k], normal, uv[k], colour));
        self.indices
            .extend(if facing { [i[0], i[2], i[1]] } else { i });
    }

    /// Flat four-sided face; corners go round the edge in either direction.
    pub fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4], colour: Colour, outward: Vec3) {
        self.triangle([p[0], p[1], p[2]], [uv[0], uv[1], uv[2]], colour, outward);
        self.triangle([p[0], p[2], p[3]], [uv[0], uv[2], uv[3]], colour, outward);
    }

    pub fn cuboid(&mut self, centre: Vec3, size: Vec3, turn: Quat, colour: Colour) {
        const FACES: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::NEG_X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::X, Vec3::Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::X, Vec3::Y),
        ];
        let half = size * 0.5;
        for (out, u, v) in FACES {
            let corner = |a: f32, b: f32| centre + turn * ((out + u * a + v * b) * half);
            self.quad(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                UNIT_SQUARE,
                colour,
                turn * out,
            );
        }
    }

    /// Smooth tapered tube through `path`, given as centre and radius.
    pub fn tube(&mut self, path: &[(Vec3, f32)], sides: usize, uv_scale: Vec2, colour: Colour) {
        let mut along = 0.0;
        let mut across = Vec3::X;
        let mut previous: Option<u32> = None;
        for i in 0..path.len() {
            let (centre, radius) = path[i];
            let ahead = path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0;
            let ahead = ahead.normalize_or(Vec3::Y);
            across =
                (across - ahead * across.dot(ahead)).normalize_or(ahead.any_orthonormal_vector());
            let up = ahead.cross(across);
            if i > 0 {
                along += centre.distance(path[i - 1].0);
            }
            let first = self.positions.len() as u32;
            for k in 0..=sides {
                let turn = k as f32 / sides as f32;
                let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
                let out = across * cos + up * sin;
                self.vertex(
                    centre + out * radius,
                    out,
                    Vec2::new(turn, along) * uv_scale,
                    colour,
                );
            }
            if let Some(last) = previous {
                for k in 0..sides as u32 {
                    let (a, b, c, d) = (last + k, last + k + 1, first + k + 1, first + k);
                    self.indices.extend([a, c, b, a, d, c]);
                }
            }
            previous = Some(first);
        }
    }

    pub fn append(&mut self, other: &Mesh, place: Affine3A) {
        let base = self.positions.len() as u32;
        self.positions
            .extend(other.positions.iter().map(|p| place.transform_point3(*p)));
        self.normals.extend(
            other
                .normals
                .iter()
                .map(|n| place.transform_vector3(*n).normalize_or_zero()),
        );
        self.uvs.extend(&other.uvs);
        self.colours.extend(&other.colours);
        self.indices.extend(other.indices.iter().map(|i| base + i));
    }

    /// Rounds off edges flatter than `max_angle` and keeps sharper ones crisp.
    /// Expects each triangle to have its own vertices.
    pub fn smooth(&mut self, max_angle: f32) {
        let limit = max_angle.cos();
        let key = |p: Vec3| (p * 1000.0).round().as_ivec3();
        let mut corners: HashMap<_, Vec<Vec3>> = HashMap::new();
        for face in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| self.positions[face[k] as usize]);
            // Its length is twice the area, so large faces count for more.
            let weighted = (c - a).cross(b - a);
            for p in [a, b, c] {
                corners.entry(key(p)).or_default().push(weighted);
            }
        }
        for face in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| self.positions[face[k] as usize]);
            let flat = (c - a).cross(b - a).normalize_or_zero();
            for index in face {
                let i = *index as usize;
                let sum: Vec3 = corners[&key(self.positions[i])]
                    .iter()
                    .filter(|n| n.normalize_or_zero().dot(flat) > limit)
                    .sum();
                self.normals[i] = sum.normalize_or(flat);
            }
        }
    }
}

pub const UNIT_SQUARE: [Vec2; 4] = [
    Vec2::new(0.0, 1.0),
    Vec2::new(1.0, 1.0),
    Vec2::new(1.0, 0.0),
    Vec2::new(0.0, 0.0),
];
