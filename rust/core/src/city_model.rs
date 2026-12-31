//! What a city is built from: walls, windows, lamps, barriers and signs.

use glam::{Quat, Vec2, Vec3};

use crate::city::{Block, City};
use crate::mesh::{Colour, Mesh, UNIT_SQUARE, WHITE};
use crate::neon::WORDS;
use crate::rng::Rng;

/// Height of the ground floor, and of each one above it.
pub const GROUND_FLOOR: f32 = 4.2;
pub const STOREY: f32 = 3.3;
/// Kinds of wall: two of brick, plaster, and concrete with glass.
pub const STYLES: usize = 4;
/// Nobody sees behind this depth of building.
const DEPTH: f32 = 14.0;
const BAY: f32 = 2.9;
/// Height of a lamp, and how far it reaches over the road.
pub const LAMP_HEIGHT: f32 = 7.6;
pub const LAMP_REACH: f32 = 2.4;

/// The front of a building, along a street.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    /// Its ends on the ground, from left to right as seen from the street.
    pub from: Vec2,
    pub to: Vec2,
    pub storeys: u32,
    pub style: usize,
    /// Different for every building, from 0 to 1.
    pub luck: f32,
    /// Has shop windows at street level.
    pub shop: bool,
}

impl Front {
    pub fn height(&self) -> f32 {
        GROUND_FLOOR + STOREY * self.storeys as f32
    }

    fn length(&self) -> f32 {
        self.from.distance(self.to)
    }

    /// Rows of windows side by side.
    fn bays(&self) -> u32 {
        (self.length() / BAY).round().max(1.0) as u32
    }

    fn along(&self) -> Vec2 {
        (self.to - self.from).normalize()
    }

    /// Towards the street.
    pub fn out(&self) -> Vec2 {
        self.along().perp()
    }
}

/// A copy of something: its place, and the way it faces as a turn about Y.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub pos: Vec3,
    pub turn: f32,
}

fn facing(out: Vec2) -> f32 {
    libm::atan2f(out.x, out.y)
}

/// Fronts round every block, block by block.
pub fn fronts(city: &City, seed: u32) -> Vec<Vec<Front>> {
    let mut rng = Rng::stream(seed, 0xB10C);
    city.blocks
        .iter()
        .map(|block| line_with_fronts(block, &mut rng))
        .collect()
}

fn line_with_fronts(block: &Block, rng: &mut Rng) -> Vec<Front> {
    let outline = block.outline();
    let tall = rng.range(3.0, 7.5);
    let mut fronts = Vec::new();
    let mut build = |walls: &[(Vec2, Vec2)], rng: &mut Rng| {
        let storeys = (tall + rng.range(-1.6, 2.2)).round().max(2.0) as u32;
        let (style, luck, shop) = (rng.below(STYLES), rng.unit(), rng.chance(0.6));
        fronts.extend(walls.iter().map(|&(from, to)| Front {
            // Clockwise from above is from right to left from outside.
            from: to,
            to: from,
            storeys,
            style,
            luck,
            shop,
        }));
    };
    // Corner houses turn round the corner; the rest stand between them.
    let turns: Vec<[f32; 2]> = (0..4)
        .map(|_| [rng.range(6.0, 11.0), rng.range(6.0, 11.0)])
        .collect();
    let side = |i: usize| {
        let (from, to) = (outline[2 * i + 1], outline[(2 * i + 2) % 8]);
        (from, to, (to - from).normalize())
    };
    for i in 0..4 {
        let (from, to, ahead) = side(i);
        let (_, last, before) = side((i + 3) % 4);
        // Where the slanted wall of a big cut leaves little of a side.
        let room = from.distance(to) * 0.4;
        let room_before = side((i + 3) % 4).0.distance(last) * 0.4;
        let reach = turns[i][1].min(room);
        build(
            &[
                (last - before * turns[i][0].min(room_before), last),
                (last, from),
                (from, from + ahead * reach),
            ],
            rng,
        );
        let end = turns[(i + 1) % 4][0].min(room);
        let row = from.distance(to) - reach - end;
        let count = (row / rng.range(12.0, 17.0)).round().max(1.0) as usize;
        for k in 0..count {
            let at = |k: usize| from + ahead * (reach + row * k as f32 / count as f32);
            build(&[(at(k), at(k + 1))], rng);
        }
    }
    fronts
}

/// Walls of the buildings. The UV counts windows along the wall, and floors
/// above the ground floor. The colour holds the style, the building's luck,
/// how blank the wall is (1 has no windows, 0.5 a shop) and the share of the
/// way up the wall.
pub fn walls(fronts: &[Front]) -> Mesh {
    let mut mesh = Mesh::default();
    for front in fronts {
        let top = front.height();
        let bays = front.bays() as f32;
        let low = -GROUND_FLOOR / STOREY;
        let blank = if front.shop { 0.5 } else { 0.0 };
        let shade = |blank: f32| [front.style as f32 / STYLES as f32, front.luck, blank, 1.0];
        let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
        let out = Vec3::new(front.out().x, 0.0, front.out().y);
        let up = front.storeys as f32;
        mesh.quad(
            [
                at(front.from, 0.0),
                at(front.to, 0.0),
                at(front.to, top),
                at(front.from, top),
            ],
            [
                Vec2::new(0.0, low),
                Vec2::new(bays, low),
                Vec2::new(bays, up),
                Vec2::new(0.0, up),
            ],
            shade(blank),
            out,
        );
        // Bare side walls show above lower neighbours, and a roof edge from
        // far away.
        let back = -front.out() * DEPTH;
        for (corner, way) in [(front.from, -front.along()), (front.to, front.along())] {
            mesh.quad(
                [
                    at(corner, 0.0),
                    at(corner + back, 0.0),
                    at(corner + back, top),
                    at(corner, top),
                ],
                [Vec2::ZERO; 4],
                shade(1.0),
                at(way, 0.0),
            );
        }
        // A ledge along the top.
        let turn = Quat::from_rotation_y(facing(front.out()));
        let middle = (front.from + front.to) / 2.0 + front.out() * 0.1;
        let first = mesh.uvs.len();
        mesh.cuboid(
            at(middle, top + 0.1),
            Vec3::new(front.length() + 0.1, 0.7, 0.5),
            turn,
            shade(1.0),
        );
        mesh.uvs[first..].fill(Vec2::ZERO);
    }
    mesh
}

/// Where window frames go, which are all alike.
pub fn windows(fronts: &[Front]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for front in fronts {
        let bays = front.bays();
        for floor in 0..front.storeys {
            for bay in 0..bays {
                let share = (bay as f32 + 0.5) / bays as f32;
                let at = front.from.lerp(front.to, share);
                let y = GROUND_FLOOR + STOREY * (floor as f32 + 0.5);
                pieces.push(Piece {
                    pos: Vec3::new(at.x, y, at.y),
                    turn: facing(front.out()),
                });
            }
        }
    }
    pieces
}

/// Sill, lintel and jambs round a window, facing +Z.
pub fn window_frame() -> Mesh {
    let mut mesh = Mesh::default();
    let stone = [0.46, 0.44, 0.41, 1.0];
    let half = WINDOW * Vec2::new(BAY, STOREY) / 2.0;
    let mut bar = |at: Vec2, size: Vec3| {
        let centre = Vec3::new(at.x, at.y, size.z / 2.0 - 0.02);
        mesh.cuboid(centre, size, Quat::IDENTITY, stone);
    };
    bar(
        Vec2::new(0.0, -half.y - 0.06),
        Vec3::new(2.0 * half.x + 0.3, 0.12, 0.24),
    );
    bar(
        Vec2::new(0.0, half.y + 0.09),
        Vec3::new(2.0 * half.x + 0.24, 0.18, 0.13),
    );
    for side in [-1.0, 1.0] {
        bar(
            Vec2::new(side * (half.x + 0.05), 0.0),
            Vec3::new(0.1, 2.0 * half.y, 0.1),
        );
    }
    mesh
}

/// The same from further away: just the side that faces the street.
pub fn far_window_frame() -> Mesh {
    let mut mesh = Mesh::default();
    let stone = [0.46, 0.44, 0.41, 1.0];
    let half = WINDOW * Vec2::new(BAY, STOREY) / 2.0;
    let mut bar = |low: Vec2, high: Vec2| {
        let corners = [
            low,
            Vec2::new(high.x, low.y),
            high,
            Vec2::new(low.x, high.y),
        ];
        let [a, b, c, d] = corners.map(|p| p.extend(0.1));
        for face in [[a, b, c], [a, c, d]] {
            mesh.triangle(face, [Vec2::ZERO; 3], stone, Vec3::Z);
        }
    };
    let (wide, high) = (half.x + 0.13, half.y);
    bar(Vec2::new(-wide, -high - 0.12), Vec2::new(wide, -high));
    bar(Vec2::new(-wide, high), Vec2::new(wide, high + 0.18));
    for side in [-1.0, 1.0] {
        let middle = side * (half.x + 0.05);
        bar(
            Vec2::new(middle - 0.05, -high),
            Vec2::new(middle + 0.05, high),
        );
    }
    mesh
}

/// Share of its bay and floor that a window fills. The wall shader draws the
/// glass, and has the same numbers.
const WINDOW: Vec2 = Vec2::new(0.48, 0.6);

/// Mast, arm and head of a street lamp, with the arm along +Z.
pub fn lamp() -> Mesh {
    let mut mesh = Mesh::default();
    let iron = [0.13, 0.14, 0.15, 1.0];
    let mut bar = |centre: Vec3, size: Vec3| mesh.cuboid(centre, size, Quat::IDENTITY, iron);
    bar(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.24, 1.0, 0.24));
    bar(
        Vec3::new(0.0, LAMP_HEIGHT / 2.0, 0.0),
        Vec3::new(0.12, LAMP_HEIGHT, 0.12),
    );
    bar(
        Vec3::new(0.0, LAMP_HEIGHT + 0.05, LAMP_REACH / 2.0),
        Vec3::new(0.09, 0.09, LAMP_REACH),
    );
    bar(
        Vec3::new(0.0, LAMP_HEIGHT + 0.05, LAMP_REACH),
        Vec3::new(0.34, 0.16, 0.8),
    );
    mesh
}

/// The same from further away: a thicker mast, which stays visible.
pub fn far_lamp() -> Mesh {
    let mut mesh = Mesh::default();
    let iron = [0.13, 0.14, 0.15, 1.0];
    for (centre, size) in [
        (
            Vec3::new(0.0, LAMP_HEIGHT / 2.0, 0.0),
            Vec3::new(0.17, LAMP_HEIGHT, 0.17),
        ),
        (
            Vec3::new(0.0, LAMP_HEIGHT + 0.06, LAMP_REACH * 0.6),
            Vec3::new(0.2, 0.14, LAMP_REACH * 1.2),
        ),
    ] {
        mesh.cuboid(centre, size, Quat::IDENTITY, iron);
    }
    mesh
}

/// The glowing underside of its head.
pub fn lamp_glass() -> Mesh {
    let mut mesh = Mesh::default();
    mesh.cuboid(
        Vec3::new(0.0, LAMP_HEIGHT - 0.05, LAMP_REACH),
        Vec3::new(0.26, 0.06, 0.66),
        Quat::IDENTITY,
        WHITE,
    );
    mesh
}

/// Light hanging in the air below a lamp: a cone from its head to the ground.
/// UV.y runs from 0 at the lamp to 1.
pub fn lamp_beam() -> Mesh {
    const SIDES: u32 = 12;
    let mut mesh = Mesh::default();
    for (down, radius) in [(0.0, 0.2), (1.0, 3.4)] {
        for k in 0..=SIDES {
            let angle = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            let out = Vec3::new(libm::cosf(angle), 0.0, libm::sinf(angle));
            mesh.vertex(
                out * radius + Vec3::new(0.0, (LAMP_HEIGHT - 0.1) * (1.0 - down), LAMP_REACH),
                out,
                Vec2::new(0.0, down),
                WHITE,
            );
        }
    }
    for k in 0..SIDES {
        let below = k + SIDES + 1;
        mesh.indices
            .extend([k, k + 1, below + 1, k, below + 1, below]);
    }
    mesh
}

/// Striped plastic barrier, facing +Z.
pub fn barrier() -> Mesh {
    let (red, white) = ([0.72, 0.07, 0.04, 1.0], [0.8, 0.79, 0.76, 1.0]);
    let mut mesh = Mesh::default();
    const STRIPES: usize = 6;
    let width = 2.1 / STRIPES as f32;
    for i in 0..STRIPES {
        let x = -1.05 + width * (i as f32 + 0.5);
        let colour = if i % 2 == 0 { red } else { white };
        for y in [0.85, 0.5] {
            mesh.cuboid(
                Vec3::new(x, y, 0.0),
                Vec3::new(width, 0.24, 0.07),
                Quat::IDENTITY,
                colour,
            );
        }
    }
    let dark: Colour = [0.1, 0.1, 0.11, 1.0];
    for x in [-0.85, 0.85] {
        mesh.cuboid(
            Vec3::new(x, 0.5, -0.05),
            Vec3::new(0.07, 1.0, 0.05),
            Quat::IDENTITY,
            dark,
        );
        mesh.cuboid(
            Vec3::new(x, 0.05, 0.0),
            Vec3::new(0.16, 0.1, 0.6),
            Quat::IDENTITY,
            dark,
        );
    }
    mesh
}

const NEON: [Colour; 6] = [
    [1.0, 0.09, 0.16, 1.0],
    [0.08, 0.7, 1.0, 1.0],
    [1.0, 0.42, 0.06, 1.0],
    [0.15, 1.0, 0.42, 1.0],
    [1.0, 0.16, 0.75, 1.0],
    [1.0, 0.82, 0.45, 1.0],
];

/// Glowing signs above shops, and lengthwise ones sticking out over the
/// pavement. The UV is a place in [`crate::neon::lettering`].
pub fn signs(fronts: &[Front], rng: &mut Rng) -> Mesh {
    let mut mesh = Mesh::default();
    for front in fronts.iter().filter(|f| f.shop && f.length() > 6.5) {
        let (word, colour) = (rng.below(WORDS.len()), NEON[rng.below(NEON.len())]);
        let up_the_wall = rng.chance(0.4) && front.storeys >= 3;
        let along = Vec3::new(front.along().x, 0.0, front.along().y);
        let out = Vec3::new(front.out().x, 0.0, front.out().y);
        let (low, high) = (
            word as f32 / WORDS.len() as f32,
            (word + 1) as f32 / WORDS.len() as f32,
        );
        let picture = UNIT_SQUARE.map(|uv| Vec2::new(uv.x, low + (high - low) * uv.y));
        let foot = |share: f32| {
            let at = front.from.lerp(front.to, share);
            Vec3::new(at.x, 0.0, at.y)
        };
        if up_the_wall {
            let middle = foot(rng.range(0.15, 0.85)) + out * 0.95 + Vec3::Y * 8.0;
            for side in [-1.0, 1.0] {
                // Read from the top down.
                let right = Vec3::NEG_Y * 2.8;
                let up = Vec3::Y.cross(along) * side * 0.7;
                quad(
                    &mut mesh,
                    middle + along * side * 0.08,
                    right,
                    up,
                    picture,
                    colour,
                    along * side,
                );
            }
        } else {
            let wide = 2.6f32.min(front.length() * 0.42);
            let middle = foot(0.5) + out * 0.14 + Vec3::Y * (GROUND_FLOOR - 0.42);
            let up = Vec3::Y * wide * 0.25;
            quad(&mut mesh, middle, along * wide, up, picture, colour, out);
        }
    }
    mesh
}

/// `right` and `up` are half the sign's size.
fn quad(
    mesh: &mut Mesh,
    middle: Vec3,
    right: Vec3,
    up: Vec3,
    uv: [Vec2; 4],
    colour: Colour,
    outward: Vec3,
) {
    let corners = [
        middle - right - up,
        middle + right - up,
        middle + right + up,
        middle - right + up,
    ];
    mesh.quad(corners, uv, colour, outward);
}
