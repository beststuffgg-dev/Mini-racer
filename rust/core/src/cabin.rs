//! The upper part of a car: roof and windows, or an open cockpit, and the bed
//! of a pickup.

use glam::{Quat, Vec2, Vec3};

use crate::blueprint::follow;
use crate::car_model::{mirrored, sheet};
use crate::car_shape::{BodyShape, Cabin};
use crate::lerp;
use crate::livery::PLAIN_UV;
use crate::mesh::{Mesh, UNIT_SQUARE, WHITE};

/// A window in its frame: the frame's corners, how wide it is, and which way
/// the window faces.
pub(crate) struct Window {
    pub corners: [Vec3; 4],
    pub border: f32,
    pub outward: Vec3,
    /// The corners of the glass, where the frame is not equally wide all round.
    pub glass: Option<[Vec3; 4]>,
}

impl Window {
    /// The corners of the glass.
    pub(crate) fn opening(&self) -> [Vec3; 4] {
        if let Some(glass) = self.glass {
            return glass;
        }
        let p = self.corners;
        std::array::from_fn(|i| {
            let (next, last) = (p[(i + 1) % 4] - p[i], p[(i + 3) % 4] - p[i]);
            let toward =
                |edge: Vec3| edge.normalize_or_zero() * self.border.min(edge.length() * 0.35);
            p[i] + toward(next) + toward(last)
        })
    }

    /// Straight out of the glass.
    pub(crate) fn normal(&self) -> Vec3 {
        let p = self.corners;
        let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
        normal * self.outward.dot(normal).signum()
    }
}

/// Where the roof is, from the middle (0) to its edges (-1 and 1).
pub(crate) fn roof_at(shape: &BodyShape, z: f32, across: f32) -> Vec3 {
    let along = z - shape.front;
    let half = follow(shape.drawing.roof_plan, along);
    let y = follow(shape.drawing.roof, along) - 0.035 * across * across;
    Vec3::new(half * across, y, z)
}

/// Where the windows stand on the body, on the right.
pub(crate) fn foot_at(shape: &BodyShape, z: f32) -> Vec3 {
    let y = shape.deck(z);
    let x = match shape.drawing.waist {
        [] => shape.side(z, y) - 0.015,
        line => follow(line, z - shape.front),
    };
    Vec3::new(x, y, z)
}

/// A place on the side of the cabin, on the right.
pub(crate) fn pane_at(shape: &BodyShape, z: f32, y: f32) -> Vec3 {
    let foot = foot_at(shape, z.clamp(shape.screen_base, shape.window_rear));
    let roof = roof_at(shape, z.clamp(shape.roof_front, shape.roof_rear), 1.0);
    let up = ((y - foot.y) / (roof.y - foot.y).max(0.05)).clamp(0.0, 1.0);
    Vec3::new(lerp(foot.x, roof.x, up), y, z)
}

/// All windows of a closed car.
pub(crate) fn windows(shape: &BodyShape) -> Vec<Window> {
    let (a, d) = (
        foot_at(shape, shape.screen_base),
        foot_at(shape, shape.window_rear),
    );
    let (b, c) = (
        roof_at(shape, shape.roof_front, 1.0),
        roof_at(shape, shape.roof_rear, 1.0),
    );
    let up = Vec3::Y * 0.3;
    let mut all = vec![
        Window {
            corners: [mirrored(a), a, b, mirrored(b)],
            border: shape.drawing.frames[0],
            outward: Vec3::NEG_Z + up,
            glass: None,
        },
        Window {
            corners: [mirrored(d), d, c, mirrored(c)],
            border: shape.drawing.frames[1],
            outward: Vec3::Z + up,
            glass: None,
        },
    ];
    side_panes(shape, &mut all);
    all
}

/// The side windows. Their frames meet halfway between them.
fn side_panes(shape: &BodyShape, all: &mut Vec<Window>) {
    let plan = shape.drawing;
    let (first, last) = (
        [shape.screen_base, shape.roof_front],
        [shape.window_rear, shape.roof_rear],
    );
    let halfway = |a: f32, b: f32, ends: [f32; 2]| {
        let middle = (a + b) / 2.0 + shape.front;
        middle.clamp(ends[0], ends[1])
    };
    let mut posts = vec![first];
    for pair in plan.panes.windows(2) {
        let [front, rear] = [pair[0], pair[1]];
        posts.push([
            halfway(front[1].0, rear[0].0, [first[0], last[0]]),
            halfway(front[2].0, rear[3].0, [first[1], last[1]]),
        ]);
    }
    posts.push(last);
    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        for (pane, ends) in plan.panes.iter().zip(posts.windows(2)) {
            let corners = [
                foot_at(shape, ends[0][0]),
                foot_at(shape, ends[1][0]),
                roof_at(shape, ends[1][1], 1.0),
                roof_at(shape, ends[0][1], 1.0),
            ];
            let glass = pane.map(|(along, y)| place(pane_at(shape, shape.front + along, y)));
            all.push(Window {
                corners: corners.map(place),
                border: 0.0,
                outward: place(Vec3::X) + Vec3::Y * 0.3,
                glass: Some(glass),
            });
        }
    }
}

/// Paint between the straight edges of a side window's frame and the curves of
/// the roof above it and the body below it.
fn fill_curves(shape: &BodyShape, paint: &mut Mesh, window: &Window) {
    const STEPS: usize = 4;
    let side = window.corners[0].x.signum();
    let own = |p: Vec3| Vec3::new(p.x.abs() * side, p.y, p.z);
    let [low, next_low, next_high, high] = window.corners;
    for (from, to, roof) in [(high, next_high, true), (low, next_low, false)] {
        let curve = |z: f32| {
            own(if roof {
                roof_at(shape, z, 1.0)
            } else {
                foot_at(shape, z)
            })
        };
        let at = |k: usize| from.lerp(to, k as f32 / STEPS as f32);
        for k in 0..STEPS {
            let (a, b) = (at(k), at(k + 1));
            let strip = [a, b, curve(b.z), curve(a.z)];
            paint.quad(strip, [PLAIN_UV; 4], WHITE, window.outward);
        }
    }
}

/// Four-sided panel with a window let into it.
fn window(paint: &mut Mesh, glass: &mut Mesh, window: &Window) {
    let (p, outward) = (window.corners, window.outward);
    let normal = window.normal();
    let inset = window.opening();
    for i in 0..4 {
        let j = (i + 1) % 4;
        paint.quad(
            [p[i], p[j], inset[j], inset[i]],
            [PLAIN_UV; 4],
            WHITE,
            outward,
        );
    }
    glass.quad(
        inset.map(|q| q - normal * 0.012),
        UNIT_SQUARE,
        WHITE,
        outward,
    );
}

pub(crate) fn cabin(shape: &BodyShape, paint: &mut Mesh, glass: &mut Mesh, dark: &mut Mesh) {
    for each in windows(shape) {
        window(paint, glass, &each);
        if each.glass.is_some() {
            fill_curves(shape, paint, &each);
        }
    }

    let mut places: Vec<f32> = (0..=5)
        .map(|i| lerp(shape.roof_front, shape.roof_rear, i as f32 / 5.0))
        .collect();
    let plan = shape.drawing;
    shape.add_knots(&mut places, &[plan.roof, plan.roof_plan]);
    let rows: Vec<Vec<Vec3>> = places
        .into_iter()
        .map(|z| {
            (-3..=3)
                .map(|k| roof_at(shape, z, k as f32 / 3.0))
                .collect()
        })
        .collect();
    sheet(paint, shape, &rows, true, WHITE, Vec3::Y);
    // The roof is domed and the window frames are straight.
    for (row, out) in [(&rows[0], Vec3::NEG_Z), (&rows[rows.len() - 1], Vec3::Z)] {
        let y = row[0].y;
        close_edge(paint, row, |_| y, out);
    }

    if shape.style.cabin == Cabin::Pickup {
        bed(shape, paint, dark);
    } else {
        lid(shape, paint, shape.window_rear - 0.02);
    }
}

/// The lid of the boot, from `front` to the tail.
fn lid(shape: &BodyShape, paint: &mut Mesh, front: f32) {
    let mut places: Vec<f32> = (0..=4)
        .map(|i| lerp(front, shape.rear, i as f32 / 4.0))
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
    sheet(paint, shape, &rows, true, WHITE, Vec3::Y);
}

/// Fills the gap between a curved edge and one at the given height below it.
pub(crate) fn close_edge(paint: &mut Mesh, edge: &[Vec3], height: impl Fn(Vec3) -> f32, out: Vec3) {
    let under = |p: Vec3| Vec3::new(p.x, height(p) - 0.004, p.z);
    for pair in edge.windows(2) {
        let p = [pair[0], pair[1], under(pair[1]), under(pair[0])];
        paint.quad(p, [PLAIN_UV; 4], WHITE, out);
    }
}

/// Load bed with walls around it.
fn bed(shape: &BodyShape, paint: &mut Mesh, dark: &mut Mesh) {
    const WALL: f32 = 0.08;
    let (from, to) = (shape.window_rear + 0.03, shape.rear + 0.02);
    let floor = shape.sill + 0.24;
    let top = |z: f32| shape.shoulder(z) + 0.005;
    let half = |z: f32| shape.side(z, shape.shoulder(z));
    let steps: Vec<f32> = (0..=6)
        .map(|i| lerp(from, to - WALL, i as f32 / 6.0))
        .collect();
    let liner = [0.05, 0.05, 0.055, 1.0];
    for side in [-1.0, 1.0] {
        for pair in steps.windows(2) {
            let edge = |z: f32, inset: f32, y: f32| Vec3::new(side * (half(z) - inset), y, z);
            let [a, b] = [pair[0], pair[1]];
            let rail = [
                edge(a, 0.0, top(a)),
                edge(b, 0.0, top(b)),
                edge(b, WALL, top(b)),
                edge(a, WALL, top(a)),
            ];
            paint.quad(rail, [PLAIN_UV; 4], WHITE, Vec3::Y);
            let wall = [
                edge(a, WALL, top(a)),
                edge(b, WALL, top(b)),
                edge(b, WALL, floor),
                edge(a, WALL, floor),
            ];
            dark.quad(wall, UNIT_SQUARE, liner, Vec3::X * -side);
        }
    }
    let across = |z: f32, y: f32, inset: f32| {
        let x = half(z.min(shape.rear)) - inset;
        [Vec3::new(-x, y, z), Vec3::new(x, y, z)]
    };
    let mut wall = |low: [Vec3; 2], high: [Vec3; 2], out: Vec3| {
        dark.quad([low[0], low[1], high[1], high[0]], UNIT_SQUARE, liner, out);
    };
    let inner = to - WALL;
    wall(
        across(from, floor, WALL),
        across(inner, floor, WALL),
        Vec3::Y,
    );
    wall(
        across(from, floor, WALL),
        across(from, top(from), WALL),
        Vec3::Z,
    );
    wall(
        across(inner, floor, WALL),
        across(inner, top(inner), WALL),
        Vec3::NEG_Z,
    );
    let (gate, end) = (
        across(inner, top(inner), 0.0),
        across(to, top(shape.rear), 0.0),
    );
    paint.quad(
        [gate[0], gate[1], end[1], end[0]],
        [PLAIN_UV; 4],
        WHITE,
        Vec3::Y,
    );
}

/// An open car: a windscreen, two seats and a hoop behind them.
pub(crate) fn cockpit(shape: &BodyShape, paint: &mut Mesh, glass: &mut Mesh, dark: &mut Mesh) {
    let edge = |z: f32, inset: f32| {
        let y = shape.shoulder(z);
        Vec3::new(shape.side(z, y) - inset, y + 0.004, z)
    };
    let a = edge(shape.screen_base, 0.05);
    let b = Vec3::new(shape.roof_half_width, shape.roof_height, shape.roof_front);
    let screen = [mirrored(a), a, b, mirrored(b)];
    // Seen from behind as well.
    let inside = screen.map(|p| p + Vec3::Z * 0.03);
    for (corners, outward) in [
        (screen, Vec3::NEG_Z + Vec3::Y * 0.3),
        (inside, Vec3::Z - Vec3::Y * 0.3),
    ] {
        let border = 0.04;
        window(
            paint,
            glass,
            &Window {
                corners,
                border,
                outward,
                glass: None,
            },
        );
    }

    let (from, to) = (shape.screen_base + 0.16, shape.door_ends()[0] + 0.32);
    let floor = shape.sill + 0.12;
    let trim = [0.06, 0.05, 0.045, 1.0];
    let ring = |z: f32| edge(z, 0.15);
    let low = |p: Vec3| Vec3::new(p.x, floor, p.z);
    let (front, back) = (ring(from), ring(to));
    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        let wall = [front, back, low(back), low(front)].map(place);
        dark.quad(wall, UNIT_SQUARE, trim, place(Vec3::NEG_X));
    }
    for (p, out) in [(front, Vec3::Z), (back, Vec3::NEG_Z)] {
        let wall = [mirrored(p), p, low(p), mirrored(low(p))];
        dark.quad(wall, UNIT_SQUARE, trim, out);
    }
    let ground = [
        low(mirrored(front)),
        low(front),
        low(back),
        low(mirrored(back)),
    ];
    dark.quad(ground, UNIT_SQUARE, trim, Vec3::Y);
    // Dashboard, and the deck behind the seats.
    let dash = edge(shape.screen_base - 0.02, 0.05);
    dark.quad(
        [mirrored(dash), dash, front, mirrored(front)],
        UNIT_SQUARE,
        trim,
        Vec3::Y,
    );
    lid(shape, paint, to);
    let [r, g, b] = shape.drawing.inside.seat;
    let leather = [r, g, b, 1.0];
    for side in [-1.0, 1.0] {
        let x = side * 0.34;
        dark.cuboid(
            Vec3::new(x, floor + 0.12, to - 0.5),
            Vec3::new(0.46, 0.18, 0.5),
            Quat::IDENTITY,
            leather,
        );
        dark.cuboid(
            Vec3::new(x, floor + 0.42, to - 0.2),
            Vec3::new(0.44, 0.7, 0.13),
            Quat::from_rotation_x(-0.2),
            leather,
        );
        let y = shape.shoulder(to);
        let hoop: Vec<(Vec3, f32)> = (0..=8)
            .map(|i| {
                let angle = std::f32::consts::PI * i as f32 / 8.0;
                let (up, along) = (angle.sin().max(0.0).sqrt(), angle.cos());
                (Vec3::new(x + 0.2 * along, y + 0.22 * up, to + 0.04), 0.022)
            })
            .collect();
        dark.tube(&hoop, 6, Vec2::ONE, [0.35, 0.35, 0.36, 1.0]);
    }
}
