//! The doors from inside: panels, armrests, handles, speakers and pockets.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::{BLACK, Cockpit, Fittings, Kind, Meshes, PAPER, STEEL, fan, shaded};
use crate::cabin::foot_at;
use crate::car_model::mirrored;
use crate::car_shape::BodyShape;
use crate::lerp;
use crate::mesh::{Colour, UNIT_SQUARE};

pub(super) fn doors(
    shape: &BodyShape,
    cockpit: &Cockpit,
    fittings: &Fittings,
    meshes: &mut Meshes,
) {
    let floor = shape.sill + 0.08;
    let (from, to) = (shape.screen_base, shape.window_rear);
    let race = fittings.kind == Kind::Race;
    let steps = 6;
    let inner = |z: f32, share: f32| {
        let foot = foot_at(shape, z);
        let y = lerp(foot.y, floor, share);
        // A little wider at the elbows.
        Vec3::new(foot.x - 0.03 + 0.03 * (share * PI).sin(), y, z)
    };
    let [r, g, b] = shape.paint;
    let bands = if race {
        // Painted metal, as there is nothing over it.
        [[r * 0.55, g * 0.55, b * 0.55, 1.0]; 3]
    } else {
        [fittings.dark, fittings.seat, fittings.dark]
    };
    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        for k in 0..steps {
            let [z, next] = [k, k + 1].map(|k| lerp(from, to, k as f32 / steps as f32));
            for (band, colour) in bands.into_iter().enumerate() {
                let [high, low] = [[0.0, 0.3, 0.68], [0.3, 0.68, 1.0]].map(|edge| edge[band]);
                let face = [
                    inner(z, high),
                    inner(next, high),
                    inner(next, low),
                    inner(z, low),
                ]
                .map(place);
                meshes
                    .trim
                    .quad(face, UNIT_SQUARE, colour, place(Vec3::NEG_X));
            }
            // The ledge below the windows.
            let ledge = [
                foot_at(shape, z) + Vec3::Y * 0.004,
                foot_at(shape, next) + Vec3::Y * 0.004,
                inner(next, 0.0),
                inner(z, 0.0),
            ]
            .map(place);
            meshes.trim.quad(ledge, UNIT_SQUARE, fittings.dark, Vec3::Y);
        }
        let z = cockpit.head.z - 0.16;
        let handle = inner(z - 0.14, 0.2) - Vec3::X * 0.02;
        meshes.metal.cuboid(
            place(handle),
            Vec3::new(0.02, 0.02, 0.09),
            Quat::IDENTITY,
            STEEL,
        );
        if race {
            // A strap to pull it shut.
            meshes.block(
                place(inner(z, 0.5) - Vec3::X * 0.01),
                Vec3::new(0.012, 0.03, 0.2),
                0.0,
                fittings.bright,
            );
        } else {
            meshes.block(
                place(inner(z, 0.42) - Vec3::X * 0.03),
                Vec3::new(0.07, 0.05, 0.36),
                0.0,
                fittings.dark,
            );
            // Its speaker.
            let speaker = inner(cockpit.dash() + 0.1, 0.5) - Vec3::X * 0.006;
            let ring: Vec<Vec3> = (0..10)
                .map(|k| {
                    let (sin, cos) = (TAU * k as f32 / 10.0).sin_cos();
                    place(speaker + Vec3::new(0.0, sin, cos) * 0.06)
                })
                .collect();
            fan(&mut meshes.trim, &ring, BLACK, place(Vec3::NEG_X));
        }
        let start = cockpit.dash() + 0.02;
        pocket(
            [start, start + 0.46].map(|z| [0.7, 0.96].map(|share| place(inner(z, share)))),
            if race { fittings.dark } else { fittings.seat },
            meshes,
        );
    }
}

/// A bin low on a door with a map in it. Takes where its front and its rear end
/// are on the door, each at the top and at the bottom.
fn pocket(ends: [[Vec3; 2]; 2], colour: Colour, meshes: &mut Meshes) {
    let inward = -Vec3::X * ends[0][0].x.signum();
    // It leans into the car, to be reached.
    let lip = |[high, low]: [Vec3; 2]| [high + inward * 0.075, low + inward * 0.045];
    let [front, back] = ends;
    let [near, far] = [lip(front), lip(back)];
    let mut face = |corners: [Vec3; 4], colour: Colour, out: Vec3| {
        meshes.trim.quad(corners, UNIT_SQUARE, colour, out);
    };
    face([near[0], far[0], far[1], near[1]], colour, inward);
    face([front[0], near[0], near[1], front[1]], colour, Vec3::NEG_Z);
    face([back[0], far[0], far[1], back[1]], colour, Vec3::Z);
    // The rim, and how deep it is.
    let within = |p: Vec3| p - inward * 0.012;
    face(
        [near[0], far[0], within(far[0]), within(near[0])],
        shaded(colour, 1.4),
        Vec3::Y,
    );
    let down = Vec3::NEG_Y * 0.05;
    let depth = [within(near[0]), within(far[0]), back[0], front[0]].map(|p| p + down);
    face(depth, BLACK, Vec3::Y);
    face(
        [within(near[0]), within(far[0]), depth[1], depth[0]],
        BLACK,
        -inward,
    );
    let map = front[0].lerp(back[0], 0.4) + inward * 0.03;
    meshes.block(map, Vec3::new(0.012, 0.13, 0.11), 0.1, PAPER);
}
