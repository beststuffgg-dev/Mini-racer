//! Car bodies built from numbers, and the way they crumple.
//!
//! The model's origin is the centre of the car at ground level. Panels that
//! can fall off are separate parts.

use glam::{Affine3A, Quat, Vec2, Vec3};

use crate::mesh::{Colour, Mesh, UNIT_SQUARE, WHITE};
use crate::noise::Noise;
use crate::texture::Image;
use crate::{lerp, smoothstep};

/// Shape of a car. All cars are described by data like this.
#[derive(Clone, Debug)]
pub struct BodyShape {
    pub half_width: f32,
    /// Front and rear end, along Z (front is negative).
    pub front: f32,
    pub rear: f32,
    pub front_axle: f32,
    pub rear_axle: f32,
    pub half_track: f32,
    pub wheel_radius: f32,
    pub arch_radius: f32,
    /// How far the arches stick out from the sides.
    pub flare: f32,
    pub sill: f32,
    /// Height of the bonnet at its front edge and at the windscreen.
    pub nose_height: f32,
    pub cowl_height: f32,
    pub tail_height: f32,
    pub roof_height: f32,
    /// Where the windscreen, roof and rear window start and end, along Z.
    pub screen_base: f32,
    pub roof_front: f32,
    pub roof_rear: f32,
    pub window_rear: f32,
    pub roof_half_width: f32,
    pub paint: [f32; 3],
    pub accent: [f32; 3],
    /// Number for the doors, along with everything else a rally car carries:
    /// lamp pod, wing, vents and mudflaps.
    pub rally: Option<u8>,
}

impl BodyShape {
    pub fn rally_hatch() -> Self {
        Self {
            half_width: 0.86,
            front: -2.02,
            rear: 1.98,
            front_axle: -1.24,
            rear_axle: 1.3,
            half_track: 0.79,
            wheel_radius: 0.325,
            arch_radius: 0.42,
            flare: 0.07,
            sill: 0.27,
            nose_height: 0.74,
            cowl_height: 0.95,
            tail_height: 1.0,
            roof_height: 1.42,
            screen_base: -0.78,
            roof_front: -0.12,
            roof_rear: 1.22,
            window_rear: 1.78,
            roof_half_width: 0.58,
            paint: [0.93, 0.93, 0.9],
            accent: [0.86, 0.2, 0.1],
            rally: Some(27),
        }
    }

    /// Where the headlamps are.
    pub fn lamps(&self) -> [Vec3; 2] {
        [-1.0, 1.0].map(|side| {
            Vec3::new(
                side * (self.half_width - 0.26),
                self.nose_height - 0.02,
                self.front + 0.07,
            )
        })
    }

    /// Long bonnet, short tail, low roof.
    pub fn muscle_coupe() -> Self {
        Self {
            half_width: 0.91,
            front: -2.21,
            rear: 2.35,
            front_axle: -1.32,
            rear_axle: 1.46,
            half_track: 0.8,
            wheel_radius: 0.34,
            arch_radius: 0.42,
            flare: 0.035,
            sill: 0.26,
            nose_height: 0.78,
            cowl_height: 0.9,
            tail_height: 0.89,
            roof_height: 1.37,
            screen_base: -0.37,
            roof_front: 0.27,
            roof_rear: 1.12,
            window_rear: 1.8,
            roof_half_width: 0.6,
            paint: [0.8, 0.33, 0.05],
            accent: [0.045, 0.04, 0.04],
            rally: None,
        }
    }

    /// Height of the body's top edge below the windows.
    fn shoulder(&self, z: f32) -> f32 {
        if z < self.screen_base {
            let t = (z - self.front) / (self.screen_base - self.front);
            lerp(
                self.nose_height,
                self.cowl_height,
                t.clamp(0.0, 1.0).powf(0.75),
            )
        } else {
            let t = (z - self.screen_base) / (self.rear - self.screen_base);
            lerp(self.cowl_height, self.tail_height, t)
        }
    }

    /// The body and its windows as seen from the right, for drawings: metres
    /// ahead of the middle, and above the ground.
    pub fn side_view(&self) -> [Vec<Vec2>; 2] {
        let steps = |from: f32, to: f32| (0..=6).map(move |i| lerp(from, to, i as f32 / 6.0));
        let top = |z: f32| Vec2::new(-z, self.shoulder(z));
        let mut body: Vec<Vec2> = vec![
            Vec2::new(-self.front, self.sill),
            Vec2::new(-self.front - 0.04, self.nose_height - 0.1),
        ];
        body.extend(steps(self.front + 0.12, self.screen_base).map(top));
        body.extend([
            Vec2::new(-self.roof_front, self.roof_height - 0.02),
            Vec2::new(
                -lerp(self.roof_front, self.roof_rear, 0.4),
                self.roof_height,
            ),
            Vec2::new(-self.roof_rear, self.roof_height - 0.04),
        ]);
        body.extend(steps(self.window_rear, self.rear - 0.04).map(top));
        body.push(Vec2::new(-self.rear, self.sill + 0.12));
        let glass = self.roof_height - 0.1;
        let windows = vec![
            top(self.screen_base + 0.14) + Vec2::Y * 0.02,
            Vec2::new(-self.roof_front - 0.03, glass),
            Vec2::new(-self.roof_rear + 0.04, glass - 0.02),
            top(self.window_rear - 0.2) + Vec2::Y * 0.02,
        ];
        [body, windows]
    }

    /// Lower edge of the side, cut away around the wheels.
    fn skirt(&self, z: f32) -> f32 {
        [self.front_axle, self.rear_axle]
            .into_iter()
            .map(|axle| {
                let d = (z - axle) / self.arch_radius;
                if d.abs() < 1.0 {
                    self.wheel_radius + 0.02 + self.arch_radius * (1.0 - d * d).sqrt()
                } else {
                    self.sill
                }
            })
            .fold(self.sill, f32::max)
    }

    /// Half width of the body: narrower at the ends, pinched towards the
    /// bottom and the window line, and swollen over the wheels.
    fn side(&self, z: f32, y: f32) -> f32 {
        let plan = 1.0
            - 0.13 * smoothstep(self.front_axle, self.front, z).powi(2)
            - 0.08 * smoothstep(self.rear_axle, self.rear, z).powi(2);
        let shoulder = self.shoulder(z);
        let belt = self.sill + (shoulder - self.sill) * 0.62;
        let tuck = if y > belt {
            0.075 * ((y - belt) / (shoulder - belt).max(0.01)).powi(2)
        } else {
            0.05 * ((belt - y) / (belt - self.sill)).powi(2)
        };
        let swell: f32 = [self.front_axle, self.rear_axle]
            .into_iter()
            .map(|axle| {
                let away = Vec2::new(z - axle, (y - self.wheel_radius) * 0.95).length();
                smoothstep(self.arch_radius + 0.17, self.arch_radius + 0.06, away)
            })
            .fold(0.0, f32::max);
        self.half_width * plan - tuck + self.flare * swell
    }
}

/// Which material a mesh uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    /// Textured with [`livery`].
    Paint,
    Glass,
    /// Bumpers, trim and tyres.
    Plastic,
    Metal,
    HeadLamp,
    TailLamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Shell,
    Bonnet,
    FrontBumper,
    RearBumper,
    Wing,
    LampPod,
    LeftMirror,
    RightMirror,
}

impl Part {
    /// Total hit severity it takes before falling off. The shell never does.
    pub fn strength(self) -> f32 {
        match self {
            Part::Shell => f32::INFINITY,
            Part::Bonnet => 0.75,
            Part::FrontBumper => 0.35,
            Part::RearBumper => 0.35,
            Part::Wing => 0.7,
            Part::LampPod => 0.5,
            Part::LeftMirror | Part::RightMirror => 0.12,
        }
    }
}

pub struct CarPart {
    pub part: Part,
    pub surfaces: Vec<(Material, Mesh)>,
}

impl CarPart {
    pub fn centre(&self) -> Vec3 {
        let (sum, count) = self
            .surfaces
            .iter()
            .flat_map(|(_, mesh)| &mesh.positions)
            .fold((Vec3::ZERO, 0.0), |(sum, n), p| (sum + *p, n + 1.0));
        sum / f32::max(count, 1.0)
    }
}

const CREASE: f32 = 0.62;

/// Where a point lands on the livery texture: side view in the upper half,
/// top view in the lower half.
fn livery_uv(shape: &BodyShape, p: Vec3, from_above: bool) -> Vec2 {
    let along = (p.z - shape.front) / (shape.rear - shape.front);
    if from_above {
        Vec2::new(along, 0.75 + p.x / (shape.half_width + 0.1) * 0.24)
    } else {
        Vec2::new(along, (1.0 - p.y / shape.roof_height) * 0.5)
    }
}

/// Adds a grid of points as a painted surface facing `outward`.
fn sheet(
    mesh: &mut Mesh,
    shape: &BodyShape,
    rows: &[Vec<Vec3>],
    from_above: bool,
    colour: Colour,
    outward: Vec3,
) {
    for pair in rows.windows(2) {
        for k in 0..pair[0].len() - 1 {
            let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            let uv = p.map(|p| livery_uv(shape, p, from_above));
            mesh.quad(p, uv, colour, outward);
        }
    }
}

fn mirrored(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Builds every part of the car's body. Wheels come from [`wheel`].
pub fn body(shape: &BodyShape) -> Vec<CarPart> {
    let mut parts = vec![
        shell(shape),
        bonnet(shape),
        front_bumper(shape),
        rear_bumper(shape),
        mirror(shape, Part::LeftMirror, -1.0),
        mirror(shape, Part::RightMirror, 1.0),
    ];
    if shape.rally.is_some() {
        parts.extend([wing(shape), lamp_pod(shape)]);
    }
    for part in &mut parts {
        part.surfaces.retain(|(_, mesh)| !mesh.is_empty());
        for (_, mesh) in &mut part.surfaces {
            mesh.smooth(CREASE);
        }
    }
    parts
}

/// Heights of the points on the sides, from the bottom edge to the top.
const SIDE_ROWS: [f32; 6] = [0.0, 0.14, 0.32, 0.55, 0.8, 1.0];

fn shell(shape: &BodyShape) -> CarPart {
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    let mut glass = Mesh::default();
    let mut tail = Mesh::default();
    let mut metal = Mesh::default();

    // Sides, with extra slices around the arches so they come out round.
    let mut slices: Vec<f32> = (0..=20)
        .map(|i| lerp(shape.front, shape.rear, i as f32 / 20.0))
        .collect();
    for axle in [shape.front_axle, shape.rear_axle] {
        slices.retain(|z| (z - axle).abs() > shape.arch_radius + 0.19);
        for k in 0..=12 {
            let angle = std::f32::consts::PI * k as f32 / 12.0;
            slices.push(axle - shape.arch_radius * 0.9999 * angle.cos());
        }
        slices.push(axle - shape.arch_radius - 0.08);
        slices.push(axle - shape.arch_radius - 0.17);
        slices.push(axle + shape.arch_radius + 0.08);
        slices.push(axle + shape.arch_radius + 0.17);
    }
    slices.retain(|z| (shape.front..=shape.rear).contains(z));
    slices.sort_by(f32::total_cmp);

    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        let out = place(Vec3::X);
        let rows: Vec<Vec<Vec3>> = slices
            .iter()
            .map(|&z| {
                let (low, high) = (shape.skirt(z), shape.shoulder(z));
                SIDE_ROWS
                    .into_iter()
                    .map(|v| {
                        let y = lerp(low, high, v);
                        place(Vec3::new(shape.side(z, y), y, z))
                    })
                    .collect()
            })
            .collect();
        sheet(&mut paint, shape, &rows, false, WHITE, out);

        // Dark lining inside each wheel arch.
        for axle in [shape.front_axle, shape.rear_axle] {
            let ring: Vec<Vec<Vec3>> = (0..=10)
                .map(|k| {
                    let angle = std::f32::consts::PI * k as f32 / 10.0;
                    let z = axle - shape.arch_radius * angle.cos() * 0.999;
                    let y = shape.wheel_radius + 0.02 + shape.arch_radius * angle.sin();
                    vec![
                        place(Vec3::new(shape.side(z, y), y, z)),
                        place(Vec3::new(0.42, y, z)),
                    ]
                })
                .collect();
            for pair in ring.windows(2) {
                let p = [pair[0][0], pair[0][1], pair[1][1], pair[1][0]];
                let middle = (p[0] + p[2]) * 0.5;
                let inward = Vec3::new(0.0, shape.wheel_radius - middle.y, axle - middle.z);
                dark.quad(p, UNIT_SQUARE, [0.05, 0.05, 0.05, 1.0], inward);
                let hub = place(Vec3::new(0.42, shape.wheel_radius, axle));
                dark.triangle(
                    [pair[0][1], pair[1][1], hub],
                    [Vec2::ZERO; 3],
                    [0.03, 0.03, 0.03, 1.0],
                    out,
                );
            }
            let corner = |dz: f32, y: f32| place(Vec3::new(0.42, y, axle + dz * shape.arch_radius));
            let top = shape.wheel_radius + 0.02;
            dark.quad(
                [
                    corner(-1.0, shape.sill - 0.02),
                    corner(1.0, shape.sill - 0.02),
                    corner(1.0, top),
                    corner(-1.0, top),
                ],
                UNIT_SQUARE,
                [0.03, 0.03, 0.03, 1.0],
                out,
            );
        }

        // Ledge between the body's top edge and the windows.
        let ledge: Vec<Vec<Vec3>> = (0..=8)
            .map(|i| {
                let z = lerp(shape.screen_base - 0.05, shape.rear, i as f32 / 8.0);
                let y = shape.shoulder(z);
                let x = shape.side(z, y);
                vec![
                    place(Vec3::new(x, y, z)),
                    place(Vec3::new(x - 0.16, y + 0.004, z)),
                ]
            })
            .collect();
        for pair in ledge.windows(2) {
            let p = [pair[0][0], pair[0][1], pair[1][1], pair[1][0]];
            paint.quad(p, [PLAIN_UV; 4], WHITE, Vec3::Y);
        }

        // Number plate on the door, just proud of the paint. The left side
        // runs front to back and the right side back to front, so that both
        // read correctly.
        const STEPS: usize = 4;
        let steps = if shape.rally.is_some() { STEPS } else { 0 };
        let plate = |i: usize, k: usize| {
            let (u, v) = (i as f32 / STEPS as f32, k as f32 / STEPS as f32);
            let (z, y) = (lerp(-0.4, 0.16, u), lerp(0.44, 0.88, v));
            let point = place(Vec3::new(shape.side(z, y) + 0.006, y, z));
            let across = if flip { u } else { 1.0 - u };
            (
                point,
                (NUMBER_AT + Vec2::new(across, 1.0 - v) * NUMBER_SIZE) / LIVERY as f32,
            )
        };
        for i in 0..steps {
            for k in 0..STEPS {
                let q = [
                    plate(i, k),
                    plate(i + 1, k),
                    plate(i + 1, k + 1),
                    plate(i, k + 1),
                ];
                paint.quad(q.map(|q| q.0), q.map(|q| q.1), WHITE, out);
            }
        }

        // Mudflaps.
        for axle in [shape.front_axle, shape.rear_axle] {
            if shape.rally.is_none() {
                continue;
            }
            dark.cuboid(
                place(Vec3::new(
                    shape.half_track,
                    0.27,
                    axle + shape.arch_radius + 0.03,
                )),
                Vec3::new(0.24, 0.3, 0.015),
                Quat::from_rotation_x(-0.12),
                [
                    shape.accent[0] * 0.8,
                    shape.accent[1] * 0.8,
                    shape.accent[2] * 0.8,
                    1.0,
                ],
            );
        }

        // Rear lamps, set back in a frame that stands out from the tail.
        let (inner, outer) = (0.45, shape.side(shape.rear, 0.8) - 0.055);
        let (low, high) = (0.685, 0.875);
        let lamp = |x: f32, y: f32| place(Vec3::new(x, y, shape.rear + 0.014));
        tail.quad(
            [
                lamp(inner, low),
                lamp(outer, low),
                lamp(outer, high),
                lamp(inner, high),
            ],
            UNIT_SQUARE,
            WHITE,
            Vec3::Z,
        );
        let (across, up) = ((inner + outer) / 2.0, (low + high) / 2.0);
        let (wide, tall) = (outer - inner, high - low);
        const RIM: f32 = 0.022;
        for (x, y, w, h) in [
            (across, high + RIM / 2.0, wide + 2.0 * RIM, RIM),
            (across, low - RIM / 2.0, wide + 2.0 * RIM, RIM),
            (inner - RIM / 2.0, up, RIM, tall),
            (outer + RIM / 2.0, up, RIM, tall),
        ] {
            dark.cuboid(
                place(Vec3::new(x, y, shape.rear + 0.022)),
                Vec3::new(w, h, 0.05),
                Quat::IDENTITY,
                [0.035, 0.035, 0.04, 1.0],
            );
        }
    }

    // Floor.
    let (w, y) = (shape.half_width - 0.1, shape.sill);
    dark.quad(
        [
            Vec3::new(-w, y, shape.front + 0.05),
            Vec3::new(w, y, shape.front + 0.05),
            Vec3::new(w, y, shape.rear - 0.05),
            Vec3::new(-w, y, shape.rear - 0.05),
        ],
        UNIT_SQUARE,
        [0.06, 0.06, 0.06, 1.0],
        Vec3::NEG_Y,
    );

    // Nose and tail panels between the bumper and the top edge.
    for (z, out) in [(shape.front, Vec3::NEG_Z), (shape.rear, Vec3::Z)] {
        let top = shape.shoulder(z);
        // At the heights of the sides' rows, so that they meet.
        let rows: Vec<Vec<Vec3>> = SIDE_ROWS
            .into_iter()
            .map(|up| {
                let y = lerp(shape.sill, top, up);
                (-4..=4)
                    .map(|k| {
                        let across = k as f32 / 4.0;
                        let x = across * shape.side(z, y);
                        let bulge = 0.02 * (1.0 - across * across);
                        Vec3::new(x, y, z + out.z * bulge)
                    })
                    .collect()
            })
            .collect();
        // Plain paint: sample a spot the livery leaves alone.
        for pair in rows.windows(2) {
            for k in 0..8 {
                let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
                paint.quad(p, [PLAIN_UV; 4], WHITE, out);
            }
        }
    }
    // Tail panel plate and exhaust.
    dark.cuboid(
        Vec3::new(0.0, 0.76, shape.rear + 0.025),
        Vec3::new(0.52, 0.13, 0.01),
        Quat::IDENTITY,
        [0.75, 0.75, 0.7, 1.0],
    );
    metal.tube(
        &[
            (Vec3::new(0.42, 0.26, shape.rear - 0.3), 0.05),
            (Vec3::new(0.42, 0.26, shape.rear + 0.07), 0.055),
        ],
        8,
        Vec2::ONE,
        [0.6, 0.6, 0.6, 1.0],
    );

    cabin(shape, &mut paint, &mut glass, &mut dark);

    CarPart {
        part: Part::Shell,
        surfaces: vec![
            (Material::Paint, paint),
            (Material::Glass, glass),
            (Material::Plastic, dark),
            (Material::TailLamp, tail),
            (Material::Metal, metal),
        ],
    }
}

/// Width and height of the livery texture.
const LIVERY: usize = 512;
/// Where the race number is kept: a corner that no panel shows.
const NUMBER_AT: Vec2 = Vec2::new(436.0, 351.0);
const NUMBER_SIZE: f32 = 66.0;

/// Where the door ends, along Z.
const DOOR_REAR: f32 = 0.42;

/// A spot on the livery with nothing but paint.
const PLAIN_UV: Vec2 = Vec2::new(0.006, 0.006);

/// Four-sided panel with a window let into it.
fn window(paint: &mut Mesh, glass: &mut Mesh, p: [Vec3; 4], border: f32, outward: Vec3) {
    let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
    let normal = if normal.dot(outward) < 0.0 {
        -normal
    } else {
        normal
    };
    let inset: [Vec3; 4] = std::array::from_fn(|i| {
        let (next, last) = (p[(i + 1) % 4] - p[i], p[(i + 3) % 4] - p[i]);
        let toward = |edge: Vec3| edge.normalize_or_zero() * border.min(edge.length() * 0.35);
        p[i] + toward(next) + toward(last)
    });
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

fn cabin(shape: &BodyShape, paint: &mut Mesh, glass: &mut Mesh, dark: &mut Mesh) {
    let base = |z: f32| {
        let y = shape.shoulder(z);
        Vec3::new(shape.side(z, y) - 0.015, y, z)
    };
    let roof_at = |z: f32, across: f32| {
        // Slightly domed.
        let t = (z - shape.roof_front) / (shape.roof_rear - shape.roof_front);
        let y = shape.roof_height - 0.05 * (2.0 * t - 0.9).powi(2) - 0.035 * across * across;
        Vec3::new(shape.roof_half_width * across, y, z)
    };

    let (a, d) = (base(shape.screen_base), base(shape.window_rear));
    let (b, c) = (
        roof_at(shape.roof_front, 1.0),
        roof_at(shape.roof_rear, 1.0),
    );
    let up = Vec3::Y * 0.3;

    window(
        paint,
        glass,
        [mirrored(a), a, b, mirrored(b)],
        0.055,
        Vec3::NEG_Z + up,
    );
    window(
        paint,
        glass,
        [mirrored(d), d, c, mirrored(c)],
        0.075,
        Vec3::Z + up,
    );

    // Side windows, split by a pillar behind the door.
    let split = DOOR_REAR;
    let (low, high) = (base(split), roof_at(split + 0.04, 1.0));
    for flip in [false, true] {
        let place = |p: Vec3| if flip { mirrored(p) } else { p };
        let out = place(Vec3::X) + up;
        window(paint, glass, [a, low, high, b].map(place), 0.05, out);
        window(paint, glass, [low, d, c, high].map(place), 0.05, out);
    }

    let rows: Vec<Vec<Vec3>> = (0..=5)
        .map(|i| {
            let z = lerp(shape.roof_front, shape.roof_rear, i as f32 / 5.0);
            (-3..=3).map(|k| roof_at(z, k as f32 / 3.0)).collect()
        })
        .collect();
    sheet(paint, shape, &rows, true, WHITE, Vec3::Y);

    // Deck between the rear window and the tail.
    let edge = base(shape.rear) + Vec3::new(0.015, 0.0, 0.025);
    paint.quad(
        [mirrored(d), d, edge, mirrored(edge)],
        [PLAIN_UV; 4],
        WHITE,
        Vec3::Y,
    );

    if shape.rally.is_none() {
        return;
    }
    // Roof scoop.
    let z = shape.roof_front + 0.2;
    let y = shape.roof_height;
    dark.cuboid(
        Vec3::new(0.0, y + 0.02, z),
        Vec3::new(0.34, 0.07, 0.02),
        Quat::IDENTITY,
        [0.04, 0.04, 0.04, 1.0],
    );
    paint.quad(
        [
            Vec3::new(-0.2, y + 0.065, z - 0.01),
            Vec3::new(0.2, y + 0.065, z - 0.01),
            Vec3::new(0.14, y - 0.005, z + 0.36),
            Vec3::new(-0.14, y - 0.005, z + 0.36),
        ],
        [PLAIN_UV; 4],
        WHITE,
        Vec3::Y,
    );
}

fn bonnet(shape: &BodyShape) -> CarPart {
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    let rows: Vec<Vec<Vec3>> = (0..=6)
        .map(|i| {
            let z = lerp(shape.front, shape.screen_base + 0.02, i as f32 / 6.0);
            let y = shape.shoulder(z);
            let half = shape.side(z, y);
            (-6..=6)
                .map(|k| {
                    let across = k as f32 / 6.0;
                    // Raised middle between two creases.
                    let crown = 0.035 * (1.0 - across * across)
                        + 0.018 * smoothstep(0.62, 0.45, across.abs());
                    Vec3::new(across * half, y + crown, z)
                })
                .collect()
        })
        .collect();
    sheet(&mut paint, shape, &rows, true, WHITE, Vec3::Y);
    if shape.rally.is_none() {
        // Air intake standing up through the bonnet.
        let z = shape.screen_base - 0.62;
        let y = shape.shoulder(z) + 0.05;
        dark.cuboid(
            Vec3::new(0.0, y + 0.035, z - 0.3),
            Vec3::new(0.44, 0.075, 0.03),
            Quat::IDENTITY,
            [0.03, 0.03, 0.03, 1.0],
        );
        let first = paint.positions.len();
        paint.cuboid(
            Vec3::new(0.0, y + 0.03, z),
            Vec3::new(0.52, 0.1, 0.6),
            Quat::from_rotation_x(0.03),
            WHITE,
        );
        for i in first..paint.positions.len() {
            paint.uvs[i] = livery_uv(shape, paint.positions[i], true);
        }
    }
    let vents = if shape.rally.is_some() { 3 } else { 0 };
    for x in [-0.27, 0.27] {
        for k in 0..vents {
            let z = -1.36 + 0.085 * k as f32;
            dark.cuboid(
                Vec3::new(x, shape.shoulder(z) + 0.047, z),
                Vec3::new(0.24, 0.018, 0.045),
                Quat::from_rotation_x(0.35),
                [0.05, 0.05, 0.05, 1.0],
            );
        }
    }
    CarPart {
        part: Part::Bonnet,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// Bumper wrapped round one end of the car. `end` is -1 at the front.
fn bumper_skin(shape: &BodyShape, end: f32, low: f32, high: f32, depth: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let z_end = if end < 0.0 { shape.front } else { shape.rear };
    // Profile from the bottom lip to the top edge, as height and overhang.
    let profile = [
        (low, depth * 0.55),
        (lerp(low, high, 0.12), depth),
        (lerp(low, high, 0.8), depth * 0.9),
        (high, 0.0),
    ];
    let rows: Vec<Vec<Vec3>> = profile
        .into_iter()
        .map(|(y, overhang)| {
            (-7..=7)
                .map(|k| {
                    let t = k as f32 / 7.0;
                    // The outer steps run back along the sides.
                    let round = smoothstep(0.62, 1.0, t.abs());
                    let half = shape.side(z_end, y) + overhang * 0.35 + 0.012;
                    let back = 0.3 * round.powi(2);
                    let wide = (t.abs() / 0.86).min(1.0);
                    let z = z_end + end * (overhang * (1.0 - round * 0.5) + 0.03 - back);
                    let half = half.max(shape.side(z, y) + 0.012);
                    Vec3::new(half * wide * t.signum(), y, z)
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for k in 0..14 {
            let p = [pair[0][k], pair[0][k + 1], pair[1][k + 1], pair[1][k]];
            let middle = (p[0] + p[2]) * 0.5;
            let out = Vec3::new(middle.x * 0.8, 0.1, end * 0.7);
            mesh.quad(p, [PLAIN_UV; 4], WHITE, out);
        }
    }
    mesh
}

fn front_bumper(shape: &BodyShape) -> CarPart {
    let z = shape.front;
    let paint = bumper_skin(shape, -1.0, 0.2, 0.56, 0.12);
    let mut dark = Mesh::default();
    let mut lamps = Mesh::default();
    let black = [0.03, 0.03, 0.03, 1.0];

    // Lower intake, side ducts and splitter.
    dark.cuboid(
        Vec3::new(0.0, 0.37, z - 0.145),
        Vec3::new(0.82, 0.17, 0.02),
        Quat::IDENTITY,
        black,
    );
    for side in [-1.0, 1.0] {
        dark.cuboid(
            Vec3::new(side * 0.58, 0.36, z - 0.13),
            Vec3::new(0.2, 0.13, 0.03),
            Quat::from_rotation_y(-side * 0.18),
            black,
        );
    }
    dark.cuboid(
        Vec3::new(0.0, 0.19, z - 0.09),
        Vec3::new(1.5, 0.025, 0.22),
        Quat::IDENTITY,
        black,
    );

    // Grille with bars, and slanted headlamps.
    dark.cuboid(
        Vec3::new(0.0, 0.645, z - 0.035),
        Vec3::new(0.74, 0.11, 0.03),
        Quat::IDENTITY,
        black,
    );
    for k in 0..2 {
        dark.cuboid(
            Vec3::new(0.0, 0.625 + 0.04 * k as f32, z - 0.055),
            Vec3::new(0.7, 0.01, 0.015),
            Quat::IDENTITY,
            [0.45, 0.45, 0.45, 1.0],
        );
    }
    for side in [-1.0, 1.0] {
        let p = |x: f32, y: f32, back: f32| Vec3::new(side * x, y, z - 0.045 + back);
        let frame = [
            p(0.4, 0.585, 0.0),
            p(0.72, 0.595, 0.012),
            p(0.715, 0.715, 0.012),
            p(0.4, 0.7, 0.0),
        ];
        dark.quad(frame, UNIT_SQUARE, [0.08, 0.08, 0.08, 1.0], Vec3::NEG_Z);
        let middle = frame.iter().sum::<Vec3>() / 4.0;
        lamps.quad(
            frame.map(|q| middle + (q - middle) * 0.84 - Vec3::Z * 0.012),
            UNIT_SQUARE,
            WHITE,
            Vec3::NEG_Z,
        );
    }
    CarPart {
        part: Part::FrontBumper,
        surfaces: vec![
            (Material::Paint, paint),
            (Material::Plastic, dark),
            (Material::HeadLamp, lamps),
        ],
    }
}

fn rear_bumper(shape: &BodyShape) -> CarPart {
    let mut dark = Mesh::default();
    let z = shape.rear;
    dark.cuboid(
        Vec3::new(0.0, 0.29, z + 0.09),
        Vec3::new(0.9, 0.12, 0.05),
        Quat::from_rotation_x(0.3),
        [0.05, 0.05, 0.05, 1.0],
    );
    for k in -2..=2 {
        dark.cuboid(
            Vec3::new(k as f32 * 0.17, 0.27, z + 0.12),
            Vec3::new(0.012, 0.11, 0.09),
            Quat::IDENTITY,
            [0.09, 0.09, 0.09, 1.0],
        );
    }
    CarPart {
        part: Part::RearBumper,
        surfaces: vec![
            (Material::Paint, bumper_skin(shape, 1.0, 0.24, 0.6, 0.09)),
            (Material::Plastic, dark),
        ],
    }
}

fn wing(shape: &BodyShape) -> CarPart {
    let (y, z) = (shape.roof_height + 0.05, shape.roof_rear + 0.3);
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    // Curved blade: under and over surfaces from leading to trailing edge.
    let profile = [
        (-0.17, 0.0, 0.0),
        (-0.09, 0.03, -0.012),
        (0.03, 0.045, 0.01),
        (0.15, 0.085, 0.075),
    ];
    let half = shape.roof_half_width + 0.1;
    for pair in profile.windows(2) {
        for (upper, out) in [(true, Vec3::Y), (false, Vec3::NEG_Y)] {
            let at = |x: f32, (dz, top, bottom): (f32, f32, f32)| {
                Vec3::new(x, y + if upper { top } else { bottom }, z + dz)
            };
            let p = [
                at(-half, pair[0]),
                at(half, pair[0]),
                at(half, pair[1]),
                at(-half, pair[1]),
            ];
            let accent = [shape.accent[0], shape.accent[1], shape.accent[2], 1.0];
            dark.quad(p, UNIT_SQUARE, accent, out);
        }
    }
    for side in [-1.0, 1.0] {
        paint.cuboid(
            Vec3::new(side * half, y + 0.02, z),
            Vec3::new(0.02, 0.13, 0.34),
            Quat::IDENTITY,
            WHITE,
        );
        dark.cuboid(
            Vec3::new(side * 0.36, y - 0.08, z - 0.12),
            Vec3::new(0.025, 0.22, 0.14),
            Quat::from_rotation_x(0.3),
            [0.05, 0.05, 0.05, 1.0],
        );
    }
    paint.uvs.fill(PLAIN_UV);
    CarPart {
        part: Part::Wing,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// Row of four round lamps across the nose.
fn lamp_pod(shape: &BodyShape) -> CarPart {
    let mut dark = Mesh::default();
    let mut lamps = Mesh::default();
    let (y, z) = (shape.nose_height + 0.13, shape.front - 0.02);
    dark.cuboid(
        Vec3::new(0.0, y - 0.09, z + 0.05),
        Vec3::new(1.0, 0.03, 0.05),
        Quat::IDENTITY,
        [0.06, 0.06, 0.06, 1.0],
    );
    for k in 0..4 {
        let centre = Vec3::new((k as f32 - 1.5) * 0.255, y, z);
        dark.tube(
            &[
                (centre + Vec3::Z * 0.13, 0.03),
                (centre + Vec3::Z * 0.1, 0.085),
                (centre - Vec3::Z * 0.025, 0.112),
            ],
            10,
            Vec2::ONE,
            [0.07, 0.07, 0.07, 1.0],
        );
        const SIDES: usize = 16;
        let round = |i: usize| Vec2::from_angle(i as f32 / SIDES as f32 * std::f32::consts::TAU);
        let rim = |i: usize| centre + (round(i) * 0.102).extend(-0.022);
        let on_glass = |i: usize| Vec2::splat(0.5) + round(i) * Vec2::new(0.5, -0.5);
        for i in 0..SIDES {
            lamps.triangle(
                [centre - Vec3::Z * 0.045, rim(i), rim(i + 1)],
                [Vec2::splat(0.5), on_glass(i), on_glass(i + 1)],
                WHITE,
                Vec3::NEG_Z,
            );
        }
    }
    CarPart {
        part: Part::LampPod,
        surfaces: vec![(Material::Plastic, dark), (Material::HeadLamp, lamps)],
    }
}

fn mirror(shape: &BodyShape, part: Part, side: f32) -> CarPart {
    let z = shape.screen_base + 0.32;
    let y = shape.shoulder(z);
    let x = shape.side(z, y);
    let mut paint = Mesh::default();
    let mut dark = Mesh::default();
    paint.cuboid(
        Vec3::new(side * (x + 0.12), y + 0.08, z),
        Vec3::new(0.18, 0.12, 0.08),
        Quat::from_rotation_y(-side * 0.2),
        WHITE,
    );
    paint.uvs.fill(PLAIN_UV);
    dark.cuboid(
        Vec3::new(side * (x + 0.02), y + 0.03, z),
        Vec3::new(0.12, 0.03, 0.05),
        Quat::from_rotation_z(side * 0.4),
        [0.05, 0.05, 0.05, 1.0],
    );
    CarPart {
        part,
        surfaces: vec![(Material::Paint, paint), (Material::Plastic, dark)],
    }
}

/// One wheel, centred on its axle, with its outer face towards +X.
pub fn wheel(shape: &BodyShape) -> Vec<(Material, Mesh)> {
    const SIDES: usize = 22;
    let radius = shape.wheel_radius;
    let half = 0.115;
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
    let spokes = 8;
    for k in 0..spokes {
        let turn = Quat::from_rotation_x(k as f32 / spokes as f32 * std::f32::consts::TAU);
        metal.cuboid(
            turn * Vec3::new(0.0, rim * 0.5, 0.0) + Vec3::X * half * 0.62,
            Vec3::new(0.03, rim * 0.88, 0.045),
            turn * Quat::from_rotation_z(0.1),
            white,
        );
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

/// Digits 0 to 9 as rows of a 3 by 5 grid.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

fn draw_number(image: &mut Image, number: u8, x: usize, y: usize, scale: usize, colour: [f32; 3]) {
    for (place, digit) in [number / 10, number % 10].into_iter().enumerate() {
        for (row, bits) in DIGITS[digit as usize].into_iter().enumerate() {
            for column in 0..3 {
                if bits >> (2 - column) & 1 == 1 {
                    image.fill_rect(
                        x + (place * 4 + column) * scale,
                        y + row * scale,
                        scale,
                        scale,
                        colour,
                    );
                }
            }
        }
    }
}

/// Low-resolution paint texture: stripes, panel gaps, race number and mud.
pub fn livery(shape: &BodyShape) -> Image {
    const W: usize = LIVERY;
    const H: usize = LIVERY;
    let length = shape.rear - shape.front;
    let column = |z: f32| ((z - shape.front) / length * W as f32) as usize;
    let row = |y: f32| ((1.0 - y / shape.roof_height) * 0.5 * H as f32) as usize;
    let second = [0.1, 0.13, 0.22];

    let mut image = Image::paint(W, H, |x, y| {
        let along = x as f32 / W as f32;
        let colour = if y < H / 2 {
            // Side: a band that sweeps up towards the tail.
            let height = (1.0 - y as f32 / (H / 2) as f32) * shape.roof_height;
            let sweep = match shape.rally {
                Some(_) => 0.42 + 0.26 * along + 0.1 * (along - 0.4).max(0.0),
                // Low down, along the sills.
                None => 0.3,
            };
            match height - sweep {
                d if (0.0..0.13).contains(&d) => shape.accent,
                d if (-0.055..-0.02).contains(&d) => second,
                _ => shape.paint,
            }
        } else {
            // Top: twin stripes.
            let across = ((y as f32 / H as f32) - 0.75) / 0.24 * (shape.half_width + 0.1);
            match across.abs() {
                a if (0.07..0.24).contains(&a) => shape.accent,
                a if (0.27..0.3).contains(&a) => second,
                _ => shape.paint,
            }
        };
        [colour[0], colour[1], colour[2], 1.0]
    });

    // Door gaps and handle.
    let gap = [0.13, 0.13, 0.13];
    let (door_front, door_rear) = (column(shape.screen_base + 0.12), column(DOOR_REAR + 0.02));
    let (top, bottom) = (row(1.0), row(0.33));
    for x in [door_front, door_rear] {
        image.fill_rect(x, top, 2, bottom - top, gap);
    }
    image.fill_rect(door_front, bottom, door_rear - door_front + 2, 2, gap);
    image.fill_rect(door_rear - 24, row(0.84), 15, 4, gap);

    // Race number.
    let (plate_x, plate_y) = (NUMBER_AT.x as usize, NUMBER_AT.y as usize);
    image.fill_rect(plate_x, plate_y, 66, 66, [0.96, 0.96, 0.94]);
    draw_number(
        &mut image,
        shape.rally.unwrap_or(0),
        plate_x + 5,
        plate_y + 13,
        8,
        [0.05, 0.05, 0.06],
    );

    // Dried mud, thickest low down and behind the wheels.
    let noise = Noise::new(5);
    for y in 0..H / 2 {
        let height = (1.0 - y as f32 / (H / 2) as f32) * shape.roof_height;
        for x in 0..W {
            let z = shape.front + x as f32 / W as f32 * length;
            let behind = [shape.front_axle, shape.rear_axle]
                .into_iter()
                .map(|axle| smoothstep(0.95, 0.35, (z - axle - 0.15).abs()))
                .fold(0.0, f32::max);
            let splash = noise.fbm(x as f32 / 26.0, y as f32 / 16.0, 4) * 0.55 + 0.35;
            let mud = smoothstep(
                0.0,
                0.4,
                splash * (0.55 + 0.6 * behind) - (height - 0.25) * 1.15,
            ) * 0.85;
            let old = image.get(x, y);
            let brown = [0.40, 0.32, 0.23];
            image.set(
                x,
                y,
                [
                    lerp(old[0], brown[0], mud),
                    lerp(old[1], brown[1], mud),
                    lerp(old[2], brown[2], mud),
                    1.0,
                ],
            );
        }
    }
    image
}

/// Scratches paint around a hit: the alpha of its colour goes from 1 towards 0.
pub fn scrape(paint: &mut Mesh, point: Vec3, severity: f32) {
    let radius = 0.55 + 0.65 * severity;
    for (p, colour) in paint.positions.iter().zip(&mut paint.colours) {
        let away = ((*p - point) * Vec3::new(1.0, 0.6, 1.0)).length() / radius;
        if away < 1.0 {
            colour[3] = (colour[3] - (0.35 + severity) * (1.0 - away)).max(0.0);
        }
    }
}

/// Pushes in the metal around a hit. `point` and `push` use the model's axes.
/// `original` is the undamaged mesh; it limits how far a point can move.
pub fn dent(mesh: &mut Mesh, original: &Mesh, point: Vec3, push: Vec3, severity: f32) {
    const MOST: f32 = 0.34;
    let radius = 0.55 + 0.65 * severity;
    let depth = 0.09 + 0.38 * severity;
    let crumple = Noise::new(7);
    let mut moved = false;
    for (p, start) in mesh.positions.iter_mut().zip(&original.positions) {
        // Hits are reported at mid height, so height counts for less.
        let away = ((*p - point) * Vec3::new(1.0, 0.6, 1.0)).length() / radius;
        if away >= 1.0 {
            continue;
        }
        let lumps = crumple.at(start.x * 7.0 + start.y * 5.0, start.z * 7.0 - start.y * 4.0);
        let amount = depth * (1.0 - away * away).powi(2) * (0.8 + 0.5 * lumps);
        let shift = push * amount + Vec3::new(0.0, 0.25 * lumps * amount, 0.0);
        *p = *start + (*p + shift - *start).clamp_length_max(MOST);
        moved = true;
    }
    if moved {
        mesh.smooth(CREASE);
    }
}
