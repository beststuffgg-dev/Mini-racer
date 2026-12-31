//! What is laid and painted on a circuit: kerbs, edge lines, the line the
//! race starts from and the boxes the cars wait in.

use glam::{Vec2, Vec3};

use crate::city::{City, HALF_STREET};
use crate::field::grid_place;
use crate::ground::KERB_WIDTH;
use crate::mesh::{Colour, Mesh};
use crate::track::{Course, STEP, Track};

const RED: Colour = [0.66, 0.07, 0.05, 1.0];
const WHITE: Colour = [0.82, 0.81, 0.77, 1.0];
const BLACK: Colour = [0.035, 0.035, 0.04, 1.0];
/// Above the road, so that they never sink into its coarser mesh.
const PAINT_HEIGHT: f32 = 0.025;
const KERB_HEIGHT: f32 = 0.055;

/// The meshes are cut into pieces along the lap, so that the ones out of view
/// need no drawing.
pub fn lay(track: &Track) -> Vec<Mesh> {
    const PIECE: usize = 40;
    let count = track.points.len();
    let parted = matches!(track.course, Course::Street | Course::Drag);
    let mut pieces: Vec<Mesh> = (0..count.div_ceil(PIECE))
        .map(|piece| {
            let mut mesh = Mesh::default();
            for i in piece * PIECE..((piece + 1) * PIECE).min(count) {
                if parted && (i / 2) % 3 == 0 {
                    // Dashes down the middle.
                    let s = i as f32 * STEP;
                    let along = (s, s + STEP);
                    strip(&mut mesh, track, along, (-0.07, 0.07), PAINT_HEIGHT, WHITE);
                }
                lay_edges(&mut mesh, track, i);
            }
            mesh
        })
        .collect();
    if let Some(first) = pieces.first_mut() {
        paint_start(first, track);
    }
    pieces
}

/// Kerbs in the corners and lines everywhere else, for one step of the road.
fn lay_edges(mesh: &mut Mesh, track: &Track, i: usize) {
    let s = i as f32 * STEP;
    let edge = track.at(s).half_width;
    let kerbed = track.at(s + STEP / 2.0).kerb > 0.5;
    for side in [-1.0, 1.0] {
        if kerbed {
            for half in 0..2 {
                let from = s + STEP / 2.0 * half as f32;
                let colour = if half == 0 { RED } else { WHITE };
                let across = (side * (edge - KERB_WIDTH), side * edge);
                strip(
                    mesh,
                    track,
                    (from, from + STEP / 2.0),
                    across,
                    KERB_HEIGHT,
                    colour,
                );
            }
        } else {
            let across = (side * (edge - 0.62), side * (edge - 0.48));
            strip(mesh, track, (s, s + STEP), across, PAINT_HEIGHT, WHITE);
        }
    }
}

fn paint_start(mesh: &mut Mesh, track: &Track) {
    const SQUARE: f32 = 0.55;
    let edge = track.at(track.start).half_width - 0.7;
    let squares = (2.0 * edge / SQUARE) as i32;
    for k in 0..squares {
        for row in 0..2 {
            let colour = if (k + row) % 2 == 0 { WHITE } else { BLACK };
            let left = -edge + k as f32 * SQUARE;
            let from = track.start + row as f32 * SQUARE;
            let along = (from, from + SQUARE);
            strip(
                mesh,
                track,
                along,
                (left, left + SQUARE),
                PAINT_HEIGHT,
                colour,
            );
        }
    }
    // A box is open at the back.
    for place in 0..=track.course.rivals() {
        let (s, middle) = grid_place(track, place);
        let front = s + 2.6;
        let (left, right) = (middle - 1.25, middle + 1.25);
        strip(
            mesh,
            track,
            (front, front + 0.14),
            (left, right),
            PAINT_HEIGHT,
            WHITE,
        );
        for at in [left, right - 0.14] {
            strip(
                mesh,
                track,
                (front - 1.3, front),
                (at, at + 0.14),
                PAINT_HEIGHT,
                WHITE,
            );
        }
    }
}

/// Zebra crossings at a city's junctions.
pub fn crossings(city: &City) -> Mesh {
    const STRIPE: f32 = 0.5;
    let mut mesh = Mesh::default();
    for (from, to) in city.stretches() {
        let ahead = (to - from).normalize();
        for (end, way) in [(from, ahead), (to, -ahead)] {
            let near = end + way * (HALF_STREET + 1.2);
            let mut across = -HALF_STREET + 0.7;
            while across < HALF_STREET - 0.7 {
                let corner = |along: f32, side: f32| {
                    let at = near + way * along + way.perp() * (across + side);
                    Vec3::new(at.x, PAINT_HEIGHT - 0.008, at.y)
                };
                mesh.quad(
                    [
                        corner(0.0, 0.0),
                        corner(3.0, 0.0),
                        corner(3.0, STRIPE),
                        corner(0.0, STRIPE),
                    ],
                    [Vec2::ZERO; 4],
                    WHITE,
                    Vec3::Y,
                );
                across += 2.0 * STRIPE;
            }
        }
    }
    mesh
}

/// A flat piece between two distances along the road and two across it.
fn strip(
    mesh: &mut Mesh,
    track: &Track,
    along: (f32, f32),
    across: (f32, f32),
    height: f32,
    colour: Colour,
) {
    let place = |s: f32, side: f32| {
        let point = track.at(s);
        let pos = point.pos + point.right() * side;
        pos.with_y(track.height(pos.x, pos.z) + height)
    };
    mesh.quad(
        [
            place(along.0, across.0),
            place(along.0, across.1),
            place(along.1, across.1),
            place(along.1, across.0),
        ],
        [Vec2::ZERO; 4],
        colour,
        Vec3::Y,
    );
}
