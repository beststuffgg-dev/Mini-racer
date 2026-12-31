//! Fits lamps, grilles, bumpers, scoops and all else in a car's [`Blueprint`]
//! to its body.

use glam::{Quat, Vec2, Vec3};

use crate::blueprint::{Blueprint, Detail, Finish, Line, View};
use crate::cabin::{pane_at, roof_at};
use crate::car_model::{CarPart, Material, disc, mirrored};
use crate::car_shape::{BodyShape, Cabin};
use crate::livery::PLAIN_UV;
use crate::mesh::{Colour, Mesh, WHITE};
use crate::smoothstep;

/// Adds every detail to its part. Parts that are not there yet are made.
pub(crate) fn fit(shape: &BodyShape, plan: &Blueprint, parts: &mut Vec<CarPart>) {
    for (part, detail) in plan.details {
        let found = parts.iter().position(|other| other.part == *part);
        let place = found.unwrap_or_else(|| {
            parts.push(CarPart {
                part: *part,
                surfaces: Vec::new(),
            });
            parts.len() - 1
        });
        let fitter = Fitter {
            shape,
            step: Vec3::ZERO,
        };
        fitter.add(detail, &mut parts[place]);
    }
}

/// Material, colour, and whether its place on the texture is fixed.
fn look(shape: &BodyShape, finish: Finish) -> (Material, Colour) {
    let plain = |[r, g, b]: [f32; 3]| [r, g, b, 1.0];
    match finish {
        Finish::Paint => (Material::Paint, WHITE),
        Finish::Accent => (Material::Plastic, plain(shape.accent)),
        Finish::Black => (Material::Plastic, [0.035, 0.035, 0.04, 1.0]),
        Finish::Chrome => (Material::Metal, [0.8, 0.8, 0.82, 1.0]),
        Finish::HeadLamp => (Material::HeadLamp, WHITE),
        Finish::TailLamp => (Material::TailLamp, WHITE),
        Finish::Glass => (Material::Glass, WHITE),
        Finish::Plain(colour) => (Material::Plastic, plain(colour)),
    }
}

#[derive(Clone, Copy)]
struct Fitter<'a> {
    shape: &'a BodyShape,
    step: Vec3,
}

impl Fitter<'_> {
    fn add(&self, detail: &Detail, part: &mut CarPart) {
        match *detail {
            Detail::Plate {
                view,
                outline,
                raise,
                finish,
            } => {
                let points: Vec<Vec2> = outline
                    .iter()
                    .map(|&(a, b)| Vec2::new(a, b) + self.step.truncate())
                    .collect();
                self.both(
                    part,
                    finish,
                    self.paired(view, &points),
                    |mesh, side, colour| {
                        self.plate(mesh, view, &points, raise, side, colour);
                    },
                );
            }
            Detail::Round {
                view,
                at,
                radius,
                raise,
                turned,
                finish,
                rim,
            } => {
                let at = Vec2::from(at) + self.step.truncate();
                let twice = self.paired(view, &[at]);
                self.both(part, finish, twice, |mesh, side, colour| {
                    self.round(mesh, view, at, radius, raise, turned, side, colour);
                });
                self.both(part, rim, twice, |mesh, side, colour| {
                    let out = self.facing(view, at, turned, side);
                    let middle = self.on_body(view, at, side) + out * raise;
                    let ring = [
                        (middle - out * (raise + 0.03), radius * 1.16),
                        (middle + out * 0.004, radius * 1.14),
                        (middle + out * 0.006, radius * 0.98),
                    ];
                    mesh.tube(&ring, 14, Vec2::ONE, colour);
                });
            }
            Detail::Slab {
                outline,
                across,
                finish,
            } => self.both(
                part,
                finish,
                across.0.min(across.1) >= 0.0,
                |mesh, side, colour| {
                    self.slab(mesh, outline, across, side, colour);
                },
            ),
            Detail::Bumper {
                view,
                profile,
                wrap,
                finish,
            } => self.both(part, finish, false, |mesh, _, colour| {
                self.bumper(mesh, view, profile, wrap, colour);
            }),
            Detail::Block {
                at,
                size,
                tip,
                finish,
            } => self.both(part, finish, at[0] > 0.0, |mesh, side, colour| {
                let middle = self.place(at, side);
                mesh.cuboid(
                    middle,
                    Vec3::from(size),
                    Quat::from_rotation_x(-tip),
                    colour,
                );
            }),
            Detail::Film { corners, finish } => {
                let beside = corners.iter().all(|corner| corner[0] > 0.0);
                self.both(part, finish, beside, |mesh, side, colour| {
                    let p = corners.map(|corner| self.place(corner, side));
                    let middle = p.into_iter().sum::<Vec3>() / 4.0;
                    mesh.quad(p, [PLAIN_UV; 4], colour, middle.with_y(0.0));
                });
            }
            Detail::Tube {
                path,
                radius,
                finish,
            } => {
                let twice = path.iter().all(|p| p[0] > 0.0);
                self.both(part, finish, twice, |mesh, side, colour| {
                    let path: Vec<(Vec3, f32)> = path
                        .iter()
                        .map(|p| (self.place(*p, side), radius))
                        .collect();
                    mesh.tube(&path, 6, Vec2::ONE, colour);
                });
            }
            Detail::Drum {
                from,
                to,
                radius,
                finish,
            } => self.both(
                part,
                finish,
                from[0] > 0.0 && to[0] > 0.0,
                |mesh, side, colour| {
                    let (from, to) = (self.place(from, side), self.place(to, side));
                    let path = [(from, 0.002), (from, radius), (to, radius), (to, 0.002)];
                    mesh.tube(
                        &path,
                        if radius > 0.15 { 18 } else { 10 },
                        Vec2::ONE,
                        colour,
                    );
                },
            ),
            Detail::Row { count, step, of } => {
                for k in 0..count {
                    let step = self.step + Vec3::from(step) * k as f32;
                    Fitter { step, ..*self }.add(of, part);
                }
            }
        }
    }

    /// Draws on the right, and for a pair on the left as well.
    fn both(
        &self,
        part: &mut CarPart,
        finish: Finish,
        twice: bool,
        draw: impl Fn(&mut Mesh, f32, Colour),
    ) {
        let (material, colour) = look(self.shape, finish);
        let found = part
            .surfaces
            .iter()
            .position(|(other, _)| *other == material);
        let place = found.unwrap_or_else(|| {
            part.surfaces.push((material, Mesh::default()));
            part.surfaces.len() - 1
        });
        let mesh = &mut part.surfaces[place].1;
        let first = mesh.uvs.len();
        for side in if twice { &[1.0, -1.0][..] } else { &[1.0] } {
            draw(mesh, *side, colour);
        }
        if material == Material::Paint {
            mesh.uvs[first..].fill(PLAIN_UV);
        }
    }

    fn paired(&self, view: View, points: &[Vec2]) -> bool {
        view == View::Side || points.iter().all(|p| p.x > 0.0)
    }

    /// A place given as from the middle, height and along.
    fn place(&self, [x, y, along]: [f32; 3], side: f32) -> Vec3 {
        let p = Vec3::new(x, y, along) + self.step;
        Vec3::new(p.x * side, p.y, self.shape.front + p.z)
    }

    /// Where a point of a view lies on the body.
    fn on_body(&self, view: View, p: Vec2, side: f32) -> Vec3 {
        let shape = self.shape;
        let right = match view {
            View::Front => shape.round_off(Vec3::new(p.x, p.y, shape.front)),
            View::Rear => shape.round_off(Vec3::new(p.x, p.y, shape.rear)),
            View::Side => {
                let z = shape.front + p.x;
                let closed = matches!(shape.style.cabin, Cabin::Closed | Cabin::Pickup);
                let cabin = closed && (shape.screen_base..shape.window_rear).contains(&z);
                if cabin && p.y > shape.deck(z) {
                    pane_at(shape, z, p.y)
                } else {
                    let y = p.y.min(shape.shoulder(z));
                    shape.round_off(Vec3::new(shape.side(z, y), p.y, z))
                }
            }
            View::Top => {
                let z = shape.front + p.y;
                let on_roof = shape.style.cabin != Cabin::Open
                    && (shape.roof_front..=shape.roof_rear).contains(&z);
                if on_roof {
                    let half = roof_at(shape, z, 1.0).x;
                    roof_at(shape, z, (p.x / half).clamp(-1.0, 1.0)).with_x(p.x)
                } else {
                    let half = shape.side(z, shape.shoulder(z));
                    let on_lid = shape.lid_at(z, (p.x / half).clamp(-1.0, 1.0));
                    shape.round_off(on_lid.with_x(p.x))
                }
            }
        };
        if side < 0.0 { mirrored(right) } else { right }
    }

    fn plate(
        &self,
        mesh: &mut Mesh,
        view: View,
        points: &[Vec2],
        raise: f32,
        side: f32,
        colour: Colour,
    ) {
        let out = outward(view, side);
        let low = points.iter().copied().reduce(Vec2::min).unwrap_or_default();
        let high = points.iter().copied().reduce(Vec2::max).unwrap_or_default();
        let on_glass = |p: Vec2| {
            let share = (p - low) / (high - low).max(Vec2::splat(1e-3));
            Vec2::new(share.x, 1.0 - share.y)
        };
        let at = |p: Vec2| self.on_body(view, p, side) + out * raise;
        // Long pieces are cut up, to follow the body's curves.
        let most = if view == View::Side { 0.4 } else { 0.18 };
        for face in split(points) {
            for [a, b, c] in finer(face, most) {
                mesh.triangle([a, b, c].map(at), [a, b, c].map(on_glass), colour, out);
            }
        }
        // The edge around it, down to the body.
        let middle = points.iter().sum::<Vec2>() / points.len() as f32;
        let centre = at(middle);
        for (k, p) in points.iter().enumerate() {
            let next = points[(k + 1) % points.len()];
            let (a, b) = (at(*p), at(next));
            let down = out * (raise + 0.012);
            let spot = on_glass(*p);
            mesh.quad(
                [a, b, b - down, a - down],
                [spot; 4],
                colour,
                (a + b) / 2.0 - centre,
            );
        }
    }

    /// Straight out of the view, or as far `turned` as the body slopes there.
    fn facing(&self, view: View, at: Vec2, turned: f32, side: f32) -> Vec3 {
        let out = outward(view, side);
        let near = |step: Vec2| self.on_body(view, at + step, side);
        let across = near(Vec2::X * 0.06) - near(Vec2::X * -0.06);
        let up = near(Vec2::Y * 0.05) - near(Vec2::Y * -0.05);
        let slope = across.cross(up).normalize_or(out);
        let slope = slope * slope.dot(out).signum();
        out.lerp(slope, turned).normalize_or(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn round(
        &self,
        mesh: &mut Mesh,
        view: View,
        at: Vec2,
        radius: f32,
        raise: f32,
        turned: f32,
        side: f32,
        colour: Colour,
    ) {
        let out = self.facing(view, at, turned, side);
        let middle = self.on_body(view, at, side) + out * raise;
        let turn = Quat::from_rotation_arc(Vec3::Z, out);
        let first = mesh.colours.len();
        // Tail lamps have two chambers on their texture; one is enough here.
        let on_glass = |p: Vec2| Vec2::new(0.3 + 0.29 * p.x, 0.5 - 0.48 * p.y);
        let whole = |p: Vec2| Vec2::splat(0.5) + p * Vec2::new(0.5, -0.5);
        let place = |p: Vec3| middle + turn * p;
        let mut pane = Mesh::default();
        if view == View::Rear {
            disc(&mut pane, Vec3::ZERO, radius, 1.0, on_glass, |p| p);
        } else {
            disc(&mut pane, Vec3::ZERO, radius, 1.0, whole, |p| p);
        }
        for face in pane.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| face[k] as usize);
            mesh.triangle(
                [a, b, c].map(|i| place(pane.positions[i])),
                [a, b, c].map(|i| pane.uvs[i]),
                colour,
                out,
            );
        }
        mesh.colours[first..].fill(colour);
    }

    fn slab(&self, mesh: &mut Mesh, outline: Line, across: (f32, f32), side: f32, colour: Colour) {
        let points: Vec<Vec2> = outline.iter().map(|&p| Vec2::from(p)).collect();
        let at = |p: Vec2, x: f32| self.place([x, p.y, p.x], side);
        let (inner, outer) = (across.0.min(across.1), across.0.max(across.1));
        for face in split(&points) {
            for (x, out) in [(inner, -side), (outer, side)] {
                let corners = face.map(|p| at(p, x));
                mesh.triangle(corners, [Vec2::ZERO; 3], colour, Vec3::X * out);
            }
        }
        let forwards = area(&points).signum();
        for (k, p) in points.iter().enumerate() {
            let next = points[(k + 1) % points.len()];
            let along = next - *p;
            // To the right of a line that goes round against the clock.
            let out = Vec3::new(0.0, -along.x, along.y) * forwards;
            let face = [
                at(*p, inner),
                at(next, inner),
                at(next, outer),
                at(*p, outer),
            ];
            mesh.quad(face, [Vec2::ZERO; 4], colour, out);
        }
    }

    fn bumper(&self, mesh: &mut Mesh, view: View, profile: Line, wrap: f32, colour: Colour) {
        const STEPS: i32 = 8;
        let shape = self.shape;
        let (end, forwards) = match view {
            View::Rear => (shape.rear, 1.0),
            _ => (shape.front, -1.0),
        };
        let row = |(y, out): (f32, f32)| -> Vec<Vec3> {
            (-STEPS..=STEPS)
                .map(|k| {
                    let t = k as f32 / STEPS as f32;
                    // The outer three steps run back along the sides.
                    let back = wrap * smoothstep(5.0 / 8.0, 1.0, t.abs());
                    let wide = (t.abs() * 8.0 / 6.0).min(1.0);
                    let z = end - forwards * back;
                    let x = wide * shape.side(z, y);
                    let on_body = shape.round_off(Vec3::new(x, y, z));
                    let round = smoothstep(0.5, 0.8, t.abs());
                    let push = Vec3::new(round, 0.0, forwards * (1.0 - round));
                    let away = push.normalize_or_zero() * (out + 0.004);
                    let p = on_body + away;
                    Vec3::new(p.x * t.signum(), p.y, p.z)
                })
                .collect()
        };
        let rows: Vec<Vec<Vec3>> = profile.iter().map(|p| row(*p)).collect();
        for pair in rows.windows(2) {
            for k in 0..2 * STEPS as usize {
                let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
                let middle = (p[0] + p[2]) / 2.0;
                let rise = pair[1][k].y - pair[0][k].y;
                let out = Vec3::new(middle.x * 0.6, 0.0, forwards * 0.7);
                // Level parts of the profile face up if it runs inwards there.
                let up = pair[0][k].distance(pair[1][k]) > 3.0 * rise.abs();
                let lift = (middle.y > (rows[0][k].y + rows[rows.len() - 1][k].y) / 2.0) as i32;
                let level = Vec3::Y * (lift as f32 * 2.0 - 1.0);
                let out = if up { level } else { out };
                mesh.quad(p, [Vec2::ZERO; 4], colour, out);
            }
        }
    }
}

fn outward(view: View, side: f32) -> Vec3 {
    match view {
        View::Front => Vec3::NEG_Z,
        View::Rear => Vec3::Z,
        View::Side => Vec3::X * side,
        View::Top => Vec3::Y,
    }
}

/// Twice the area inside, above 0 if the points go round against the clock.
fn area(points: &[Vec2]) -> f32 {
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum()
}

/// Cuts a shape without crossing edges into triangles.
fn split(points: &[Vec2]) -> Vec<[Vec2; 3]> {
    let mut left: Vec<Vec2> = points.to_vec();
    if area(points) < 0.0 {
        left.reverse();
    }
    let mut faces = Vec::new();
    while left.len() > 2 {
        let count = left.len();
        let ear = (0..count).find(|&i| {
            let [a, b, c] = [
                left[(i + count - 1) % count],
                left[i],
                left[(i + 1) % count],
            ];
            let corner = |a: Vec2, b: Vec2, p: Vec2| (b - a).perp_dot(p - a);
            corner(a, b, c) > 1e-7
                && left.iter().all(|&p| {
                    let own = p == a || p == b || p == c;
                    own || corner(a, b, p) < 0.0 || corner(b, c, p) < 0.0 || corner(c, a, p) < 0.0
                })
        });
        // Only corners without any width are left.
        let Some(i) = ear else { break };
        faces.push([
            left[(i + count - 1) % count],
            left[i],
            left[(i + 1) % count],
        ]);
        left.remove(i);
    }
    faces
}

/// Halves a triangle until no edge is longer than `most`.
fn finer(face: [Vec2; 3], most: f32) -> Vec<[Vec2; 3]> {
    let edge = |i: usize| face[i].distance(face[(i + 1) % 3]);
    let longest = (0..3)
        .max_by(|a, b| edge(*a).total_cmp(&edge(*b)))
        .unwrap_or(0);
    if edge(longest) <= most {
        return vec![face];
    }
    let [a, b, c] = [0, 1, 2].map(|k| face[(longest + k) % 3]);
    let middle = (a + b) / 2.0;
    let mut faces = finer([a, middle, c], most);
    faces.extend(finer([middle, b, c], most));
    faces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_split_whole() {
        // An L, both ways round.
        let shape = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ];
        let mut points = shape.map(Vec2::from).to_vec();
        for _ in 0..2 {
            let faces = split(&points);
            assert_eq!(faces.len(), 4);
            let whole: f32 = faces.iter().map(|face| area(face)).sum();
            assert!((whole - 8.0).abs() < 1e-5, "{whole}");
            let fine = faces.into_iter().flat_map(|face| finer(face, 0.5));
            let whole: f32 = fine.map(|face| area(&face)).sum();
            assert!((whole - 8.0).abs() < 1e-4, "{whole}");
            points.reverse();
        }
    }
}
