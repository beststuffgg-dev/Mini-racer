//! Draws every car on one sheet for each class, with its figures:
//! `cargo run --release -p racer_core --example cars -- some/folder`
//! With the ids of cars after the folder it draws only those, each large, from
//! six sides and twice from inside.

use std::fs;
use std::io::Write;

use racer_core::car_model::{self, Material};
use racer_core::figures::Figures;
use racer_core::garage::Model;
use racer_core::glam::{Affine3A, Quat, Vec3};
use racer_core::interior::{self, Cockpit};
use racer_core::livery;
use racer_core::mesh::Mesh;
use racer_core::roster::Class;
use racer_core::wheel;

/// The size of one view, and pixels to a metre.
#[derive(Clone, Copy)]
struct Scale {
    wide: usize,
    tall: usize,
    metre: f32,
}

const SMALL: Scale = Scale {
    wide: 420,
    tall: 250,
    metre: 74.0,
};
const LARGE: Scale = Scale {
    wide: 800,
    tall: 420,
    metre: 145.0,
};

struct Sheet {
    width: usize,
    colour: Vec<[f32; 3]>,
    depth: Vec<f32>,
}

/// Where a view is seen from.
#[derive(Clone, Copy)]
enum View {
    /// From far away, after this turn.
    Outside(Quat),
    /// From a place inside, looking down by an angle, with pixels to a unit at
    /// a distance of one metre.
    Inside(Vec3, f32, f32),
}

/// Nothing nearer than this is drawn from inside.
const NEAR: f32 = 0.05;

impl View {
    /// Sees a point of the car. The last number grows towards the eye.
    fn turned(self, p: Vec3) -> Vec3 {
        match self {
            View::Outside(turn) => turn * p,
            View::Inside(eye, down, _) => Quat::from_rotation_x(down) * (p - eye),
        }
    }

    fn eye(self) -> Vec3 {
        match self {
            View::Outside(_) => Vec3::ZERO,
            View::Inside(eye, ..) => eye,
        }
    }

    fn placed(self, q: Vec3, size: Scale) -> Vec3 {
        let (wide, tall) = (size.wide as f32 / 2.0, size.tall as f32 / 2.0);
        match self {
            View::Outside(turn) => {
                let middle = 0.62 * (turn * Vec3::Y).y;
                Vec3::new(
                    wide + q.x * size.metre,
                    tall - (q.y - middle) * size.metre,
                    q.z,
                )
            }
            View::Inside(_, _, pixels) => {
                let near = -1.0 / q.z;
                Vec3::new(wide + q.x * near * pixels, tall - q.y * near * pixels, near)
            }
        }
    }

    /// The part of a triangle in front of the eye.
    fn seen(self, p: [Vec3; 3]) -> Vec<Vec3> {
        if matches!(self, View::Outside(_)) {
            return p.to_vec();
        }
        let mut kept = Vec::new();
        for k in 0..3 {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            if a.z < -NEAR {
                kept.push(a);
            }
            if (a.z < -NEAR) != (b.z < -NEAR) {
                kept.push(a.lerp(b, (-NEAR - a.z) / (b.z - a.z)));
            }
        }
        kept
    }
}

fn draw(sheet: &mut Sheet, corner: (usize, usize), model: Model, view: View, size: Scale) {
    let shape = model.shape();
    let skin = livery::livery(&shape);
    let inside = matches!(view, View::Inside(..));
    let mut meshes: Vec<(Material, Mesh)> = car_model::body(&shape)
        .into_iter()
        .flat_map(|part| part.surfaces)
        .collect();
    for (material, wheel) in wheel::wheel(&shape) {
        for (x, z) in [
            (-1.0, shape.front_axle),
            (1.0, shape.front_axle),
            (-1.0, shape.rear_axle),
            (1.0, shape.rear_axle),
        ] {
            let mut mesh = wheel.clone();
            for p in &mut mesh.positions {
                p.x = p.x * x + x * shape.half_track;
                p.y += shape.wheel_radius;
                p.z = p.z * x + z;
            }
            meshes.push((material, mesh));
        }
    }
    if inside {
        meshes.extend(interior::interior(&shape).surfaces);
        let cockpit = Cockpit::of(&shape);
        let mut moving = |at, lean: f32, surfaces: Vec<(Material, Mesh)>| {
            let place = Affine3A::from_rotation_translation(Quat::from_rotation_x(-lean), at);
            for (material, mesh) in surfaces {
                let mut placed = Mesh::default();
                placed.append(&mesh, place);
                meshes.push((material, placed));
            }
        };
        let needle = || vec![(Material::Dial, interior::needle(cockpit.dial_radius))];
        moving(
            cockpit.wheel,
            cockpit.wheel_lean,
            interior::steering_wheel(&shape),
        );
        for dial in cockpit.dials {
            moving(dial, cockpit.dial_lean, needle());
        }
    }
    let sun = Vec3::new(-0.45, 0.8, 0.5).normalize();
    for (material, mesh) in &meshes {
        for face in mesh.indices.chunks(3) {
            let at = [0, 1, 2].map(|k| face[k] as usize);
            let turned = at.map(|i| view.turned(mesh.positions[i]));
            let [a, b, c] = turned;
            let normal = (b - a).cross(c - a).normalize_or_zero();
            if inside
                && (*material == Material::Glass
                    || mesh.normals[at[0]].dot(view.eye() - mesh.positions[at[0]]) < 0.0)
            {
                continue;
            }
            let normal = if normal.z < 0.0 { -normal } else { normal };
            let light = 0.45 + 0.65 * normal.dot(sun).max(0.0) + 0.15 * normal.y;
            let kept = view.seen(turned);
            for k in 1..kept.len().max(2) - 1 {
                let p = [kept[0], kept[k], kept[k + 1]].map(|q| view.placed(q, size));
                let area =
                    (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
                if area.abs() < 1e-4 {
                    continue;
                }
                let bound = |f: fn(f32, f32) -> f32, axis: usize, most: usize| {
                    f(f(p[0][axis], p[1][axis]), p[2][axis]).clamp(0.0, most as f32 - 1.0) as usize
                };
                for y in bound(f32::min, 1, size.tall)..=bound(f32::max, 1, size.tall) {
                    for x in bound(f32::min, 0, size.wide)..=bound(f32::max, 0, size.wide) {
                        let q = (x as f32 + 0.5, y as f32 + 0.5);
                        let share = |i: usize, j: usize| {
                            ((p[j].x - p[i].x) * (q.1 - p[i].y)
                                - (q.0 - p[i].x) * (p[j].y - p[i].y))
                                / area
                        };
                        let w = [share(1, 2), share(2, 0), share(0, 1)];
                        if w.iter().any(|w| *w < 0.0) {
                            continue;
                        }
                        let z = w[0] * p[0].z + w[1] * p[1].z + w[2] * p[2].z;
                        let spot = (corner.1 + y) * sheet.width + corner.0 + x;
                        if z <= sheet.depth[spot] {
                            continue;
                        }
                        sheet.depth[spot] = z;
                        let tint = mesh.colours[at[0]];
                        let base = match material {
                            Material::Paint => {
                                let uv = mesh.uvs[at[0]] * w[0]
                                    + mesh.uvs[at[1]] * w[1]
                                    + mesh.uvs[at[2]] * w[2];
                                let pixel = |v: f32, n: usize| ((v * n as f32) as usize).min(n - 1);
                                let [r, g, b, _] =
                                    skin.get(pixel(uv.x, skin.width), pixel(uv.y, skin.height));
                                [r, g, b]
                            }
                            Material::Glass => [0.05, 0.08, 0.12],
                            Material::HeadLamp => [1.0, 1.0, 0.85],
                            Material::TailLamp => [0.9, 0.02, 0.02],
                            _ => [tint[0], tint[1], tint[2]],
                        };
                        sheet.colour[spot] = base.map(|c| c * light);
                    }
                }
            }
        }
    }
}

impl Sheet {
    fn new(width: usize, height: usize) -> Sheet {
        Sheet {
            width,
            colour: vec![[0.3, 0.32, 0.35]; width * height],
            depth: vec![f32::MIN; width * height],
        }
    }

    fn save(&self, path: &str) {
        let height = self.colour.len() / self.width;
        let mut file = fs::File::create(path).unwrap();
        write!(file, "P6\n{} {height}\n255\n", self.width).unwrap();
        let bytes: Vec<u8> = self
            .colour
            .iter()
            .flatten()
            .map(|c| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8)
            .collect();
        file.write_all(&bytes).unwrap();
    }
}

/// From six sides: the front end points left when seen from the side.
fn draw_large(model: Model) -> Sheet {
    let mut sheet = Sheet::new(LARGE.wide * 2, LARGE.tall * 4);
    let (level, tilt) = (Quat::IDENTITY, Quat::from_rotation_x(0.3));
    let half = std::f32::consts::FRAC_PI_2;
    let views = [
        level * Quat::from_rotation_y(half),
        Quat::from_rotation_x(half) * Quat::from_rotation_y(half),
        level * Quat::from_rotation_y(half * 2.0),
        level,
        tilt * Quat::from_rotation_y(2.45),
        tilt * Quat::from_rotation_y(0.65),
    ]
    .map(View::Outside);
    // As the driver, and from between the front seats.
    let cockpit = Cockpit::of(&model.shape());
    let behind = (cockpit.head + Vec3::new(0.0, 0.05, 0.22)).with_x(0.0);
    let inside = [
        View::Inside(cockpit.eye, 0.32, 420.0),
        View::Inside(behind, 0.55, 300.0),
    ];
    for (i, view) in views.into_iter().chain(inside).enumerate() {
        let corner = (i % 2 * LARGE.wide, i / 2 * LARGE.tall);
        draw(&mut sheet, corner, model, view, LARGE);
    }
    sheet
}

fn main() {
    let folder = std::env::args().nth(1).expect("give an output folder");
    fs::create_dir_all(&folder).unwrap();
    let ids: Vec<String> = std::env::args().skip(2).collect();
    if !ids.is_empty() {
        for id in ids {
            let model = Model::all().find(|model| model.id() == id);
            let model = model.unwrap_or_else(|| panic!("there is no car {id}"));
            report(model);
            draw_large(model).save(&format!("{folder}/{id}.ppm"));
        }
        return;
    }
    for class in Class::ALL {
        let models: Vec<Model> = Model::of_class(class).collect();
        let mut sheet = Sheet::new(SMALL.wide * 4, SMALL.tall * models.len().div_ceil(2));
        println!("{}", class.name());
        for (i, model) in models.into_iter().enumerate() {
            let corner = (i % 2 * SMALL.wide * 2, i / 2 * SMALL.tall);
            let pitch = Quat::from_rotation_x(0.3);
            draw(
                &mut sheet,
                corner,
                model,
                View::Outside(pitch * Quat::from_rotation_y(2.45)),
                SMALL,
            );
            let behind = (corner.0 + SMALL.wide, corner.1);
            draw(
                &mut sheet,
                behind,
                model,
                View::Outside(pitch * Quat::from_rotation_y(-0.65)),
                SMALL,
            );
            report(model);
        }
        sheet.save(&format!("{folder}/{}.ppm", class.name().to_lowercase()));
    }
}

/// Its figures, and how much there is to draw.
fn report(model: Model) {
    let figures = Figures::of(&model.spec());
    let shape = model.shape();
    let body: usize = car_model::body(&shape)
        .iter()
        .flat_map(|part| &part.surfaces)
        .map(|(_, mesh)| mesh.triangles())
        .sum();
    println!(
        "  {:16} rated {:3.0}  {:5} credits  {:3.0} km/h  {:4.1} s  {:.2} g  {:2.0} m  {body} triangles",
        model.name(),
        figures.rating(),
        model.price(),
        figures.top_speed * 3.6,
        figures.to_hundred,
        figures.cornering,
        figures.stopping,
    );
}
