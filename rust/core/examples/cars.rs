//! Draws every car on one sheet for each class, with its figures:
//! `cargo run --release -p racer_core --example cars -- some/folder`

use std::fs;
use std::io::Write;

use racer_core::car_model::{self, Material};
use racer_core::figures::Figures;
use racer_core::garage::Model;
use racer_core::glam::{Quat, Vec3};
use racer_core::livery;
use racer_core::mesh::Mesh;
use racer_core::roster::Class;
use racer_core::wheel;

const WIDE: usize = 420;
const TALL: usize = 250;

struct Sheet {
    width: usize,
    colour: Vec<[f32; 3]>,
    depth: Vec<f32>,
}

fn draw(sheet: &mut Sheet, corner: (usize, usize), model: Model, turn: Quat) {
    let shape = model.shape();
    let skin = livery::livery(&shape);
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
    let scale = 74.0;
    let sun = Vec3::new(-0.45, 0.8, 0.5).normalize();
    let place = |p: Vec3| {
        let q = turn * p;
        Vec3::new(
            WIDE as f32 / 2.0 + q.x * scale,
            TALL as f32 * 0.72 - q.y * scale,
            q.z,
        )
    };
    for (material, mesh) in &meshes {
        for face in mesh.indices.chunks(3) {
            let at = [0, 1, 2].map(|k| face[k] as usize);
            let p = at.map(|i| place(mesh.positions[i]));
            let [a, b, c] = at.map(|i| turn * mesh.positions[i]);
            let normal = (b - a).cross(c - a).normalize_or_zero();
            let normal = if normal.z < 0.0 { -normal } else { normal };
            let light = 0.45 + 0.65 * normal.dot(sun).max(0.0) + 0.15 * normal.y;
            let area =
                (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
            if area.abs() < 1e-4 {
                continue;
            }
            let bound = |f: fn(f32, f32) -> f32, axis: usize, most: usize| {
                f(f(p[0][axis], p[1][axis]), p[2][axis]).clamp(0.0, most as f32 - 1.0) as usize
            };
            for y in bound(f32::min, 1, TALL)..=bound(f32::max, 1, TALL) {
                for x in bound(f32::min, 0, WIDE)..=bound(f32::max, 0, WIDE) {
                    let q = (x as f32 + 0.5, y as f32 + 0.5);
                    let share = |i: usize, j: usize| {
                        ((p[j].x - p[i].x) * (q.1 - p[i].y) - (q.0 - p[i].x) * (p[j].y - p[i].y))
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

fn main() {
    let folder = std::env::args().nth(1).expect("give an output folder");
    fs::create_dir_all(&folder).unwrap();
    for class in Class::ALL {
        let models: Vec<Model> = Model::of_class(class).collect();
        let (width, height) = (WIDE * 4, TALL * models.len().div_ceil(2));
        let mut sheet = Sheet {
            width,
            colour: vec![[0.3, 0.32, 0.35]; width * height],
            depth: vec![f32::MIN; width * height],
        };
        println!("{}", class.name());
        for (i, model) in models.into_iter().enumerate() {
            let corner = (i % 2 * WIDE * 2, i / 2 * TALL);
            let pitch = Quat::from_rotation_x(0.3);
            draw(
                &mut sheet,
                corner,
                model,
                pitch * Quat::from_rotation_y(2.45),
            );
            let behind = (corner.0 + WIDE, corner.1);
            draw(
                &mut sheet,
                behind,
                model,
                pitch * Quat::from_rotation_y(-0.65),
            );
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
        let path = format!("{folder}/{}.ppm", class.name().to_lowercase());
        let mut file = fs::File::create(path).unwrap();
        write!(file, "P6\n{width} {height}\n255\n").unwrap();
        let bytes: Vec<u8> = sheet
            .colour
            .iter()
            .flatten()
            .map(|c| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8)
            .collect();
        file.write_all(&bytes).unwrap();
    }
}
