//! The insides of all cars fit into them, and the driver can see out.

use std::f32::consts::{PI, TAU};

use racer_core::car_model::{self, Material};
use racer_core::car_shape::Cabin;
use racer_core::garage::Model;
use racer_core::glam::Vec3;
use racer_core::interior::{self, Cockpit};

#[test]
fn insides_fit() {
    for model in Model::all() {
        let (shape, name) = (model.shape(), model.name());
        let part = interior::interior(&shape);
        let triangles: usize = part.surfaces.iter().map(|(_, m)| m.triangles()).sum();
        assert!((100..3000).contains(&triangles), "{name}: {triangles}");
        for p in part.surfaces.iter().flat_map(|(_, m)| &m.positions) {
            assert!(p.is_finite(), "{name}: {p}");
            assert!(
                p.x.abs() < shape.half_width + shape.flare,
                "{name} is wider: {p}"
            );
            assert!(
                p.y > shape.sill && p.y < shape.roof_height.max(0.95),
                "{name}: {p}"
            );
        }
    }
}

#[test]
fn drivers_see_the_road_and_the_dials() {
    let mut bad = Vec::new();
    for model in Model::all() {
        let (shape, name) = (model.shape(), model.name());
        let cockpit = Cockpit::of(&shape);
        let faces: Vec<[Vec3; 3]> = interior::interior(&shape)
            .surfaces
            .iter()
            .flat_map(|(_, m)| {
                m.indices
                    .chunks(3)
                    .map(|f| [0, 1, 2].map(|k| m.positions[f[k] as usize]))
                    .collect::<Vec<_>>()
            })
            .collect();
        let blocked = |to: Vec3| faces.iter().any(|face| crosses(cockpit.eye, to, *face));
        // The road 12 m ahead of the driver, both sides of it and the woods.
        for to in [(0.0, 0.0), (-3.0, 0.0), (3.0, 0.0), (0.0, 1.6)] {
            let to = Vec3::new(cockpit.eye.x + to.0, to.1, cockpit.eye.z - 12.0);
            if blocked(to) {
                bad.push(format!("{name} cannot see {to}"));
            }
        }
        for dial in cockpit.dials {
            let near = dial.lerp(cockpit.eye, 0.12);
            if blocked(near) {
                bad.push(format!("{name} cannot see a dial"));
            }
        }
        if shape.style.cabin != Cabin::Single {
            assert!(cockpit.eye.y < shape.roof_height - 0.1, "{name}");
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Looks every way from the driver's seat, for places where the world shows
/// although there is no window.
#[test]
fn cabins_have_no_holes() {
    let models: Vec<Model> = Model::all().collect();
    let bad: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = models
            .chunks(models.len().div_ceil(4))
            .map(|models| scope.spawn(|| models.iter().filter_map(|m| holes(*m)).collect()))
            .collect();
        parts
            .into_iter()
            .flat_map(|part| -> Vec<String> { part.join().unwrap() })
            .collect()
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn holes(model: Model) -> Option<String> {
    let shape = model.shape();
    if matches!(shape.style.cabin, Cabin::Single | Cabin::Open) {
        return None;
    }
    let cockpit = Cockpit::of(&shape);
    // All around from the seat, and wherever the camera shows.
    gaps(model, cockpit.head, 180.0).or_else(|| gaps(model, cockpit.eye, 80.0))
}

fn gaps(model: Model, eye: Vec3, to_side: f32) -> Option<String> {
    let shape = model.shape();
    // Faces that can be seen from the eye. Glass can from both sides.
    let mut parts = car_model::body(&shape);
    parts.push(interior::interior(&shape));
    let faces: Vec<[Vec3; 3]> = parts
        .iter()
        .flat_map(|part| &part.surfaces)
        .flat_map(|(kind, m)| {
            m.indices.chunks(3).filter_map(|f| {
                let p = [0, 1, 2].map(|k| m.positions[f[k] as usize]);
                let seen = m.normals[f[0] as usize].dot(eye - p[0]) > 0.0;
                (seen || *kind == Material::Glass).then_some(p)
            })
        })
        .collect();
    let (rows, columns) = (90, 180);
    let mut open = Vec::new();
    for row in 0..rows {
        let (up, flat) = ((row as f32 + 0.5) / rows as f32 * PI - PI / 2.0).sin_cos();
        for column in 0..columns {
            let right = (column as f32 / columns as f32 * 360.0 + 180.0) % 360.0 - 180.0;
            if right.abs() > to_side {
                continue;
            }
            let (x, z) = (column as f32 / columns as f32 * TAU).sin_cos();
            let way = Vec3::new(x * flat, up, -z * flat);
            if !faces.iter().any(|f| crosses(eye, eye + way * 20.0, *f)) {
                open.push(format!("{right:.0}/{:.0}", up.asin().to_degrees()));
            }
        }
    }
    let first = open.iter().take(8).cloned().collect::<Vec<_>>().join(" ");
    (!open.is_empty()).then(|| format!("{}: {} holes, {first}", model.name(), open.len()))
}

/// Whether the way from one point to another goes through a triangle.
fn crosses(from: Vec3, to: Vec3, [a, b, c]: [Vec3; 3]) -> bool {
    let way = to - from;
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let t = from - a;
    let u = t.dot(p) / det;
    let q = t.cross(ab);
    let v = way.dot(q) / det;
    let at = ac.dot(q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..1.0).contains(&at)
}
