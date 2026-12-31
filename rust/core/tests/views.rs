//! The views from on and in the car: nothing of the car may be cut open by the
//! edge of the picture, or stand in the way.

use racer_core::car_model::{self, CarPart, Material};
use racer_core::car_shape::NEAREST;
use racer_core::garage::Model;
use racer_core::glam::Vec3;
use racer_core::interior::{self, Cockpit};
use racer_core::side_by_side;

/// The widest phones, and the widest the camera opens on a fast road.
const ASPECT: f32 = 2.25;

/// Distance along the view at which something is first met, and the share of
/// the picture above the middle that is covered.
fn look(faces: &[[Vec3; 3]], eye: Vec3, down: f32, fov: f32) -> (f32, f32) {
    let half = (fov.to_radians() / 2.0).tan();
    let ahead = Vec3::new(0.0, -down, -1.0).normalize();
    let up = Vec3::X.cross(ahead).normalize();
    let (rows, columns) = (24, 54);
    let (mut nearest, mut covered) = (f32::MAX, 0);
    for row in 0..=rows {
        for column in 0..=columns {
            let y = (row as f32 / rows as f32 * 2.0 - 1.0) * half;
            let x = (column as f32 / columns as f32 * 2.0 - 1.0) * half * ASPECT;
            let way = ahead + up * y + Vec3::X * x;
            let met = faces
                .iter()
                .filter_map(|face| meets(eye, way, *face))
                .fold(f32::MAX, f32::min);
            nearest = nearest.min(met);
            if row > rows / 2 && met < 9.0 {
                covered += 1;
            }
        }
    }
    (nearest, covered as f32 / (rows / 2 * (columns + 1)) as f32)
}

fn meets(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let t = from - a;
    let u = t.dot(p) / det;
    let q = t.cross(ab);
    let v = way.dot(q) / det;
    let at = ac.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && at > 0.0).then_some(at)
}

/// The faces of all this that are turned to the eye, with or without the glass.
fn faces(parts: &[CarPart], eye: Vec3, glass: bool) -> Vec<[Vec3; 3]> {
    parts
        .iter()
        .flat_map(|part| &part.surfaces)
        .filter(|(kind, _)| glass || *kind != Material::Glass)
        .flat_map(|(_, m)| {
            m.indices.chunks(3).filter_map(move |f| {
                let p = [0, 1, 2].map(|k| m.positions[f[k] as usize]);
                (m.normals[f[0] as usize].dot(eye - p[0]) > 0.0).then_some(p)
            })
        })
        .collect()
}

#[test]
fn views_are_clear() {
    let models: Vec<Model> = Model::all().collect();
    let bad = side_by_side(&models, |model| {
        let shape = model.shape();
        let mut parts = car_model::body(&shape);
        let over = look(
            &faces(&parts, shape.bonnet_view(), true),
            shape.bonnet_view(),
            0.06,
            80.0,
        );
        parts.push(interior::interior(&shape));
        let inside = {
            let eye = Cockpit::of(&shape).eye;
            look(&faces(&parts, eye, false), eye, 0.13, 68.0)
        };
        // Dents and shaking may bring things a little closer.
        let good =
            over.0 > NEAREST + 0.1 && over.1 < 0.02 && inside.0 > NEAREST + 0.03 && inside.1 < 0.25;
        (!good).then(|| {
            let name = model.name();
            format!("{name}: over the bonnet {over:.2?}, inside {inside:.2?}")
        })
    });
    let bad: Vec<String> = bad.into_iter().flatten().collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
