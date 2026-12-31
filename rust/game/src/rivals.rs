//! The other cars on a circuit, drawn as cheaply as they can be: each is a
//! painted body and its trim, and all wheels of one model go in one go.

use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, AudioStreamPlayer3D, MeshInstance3D, MultiMesh, MultiMeshInstance3D, ShaderMaterial,
};
use godot::prelude::*;
use racer_core::car_model::{self, Material};
use racer_core::car_shape::{BodyShape, Style};
use racer_core::field::{Field, Rival};
use racer_core::garage::Model;
use racer_core::glam::{Affine3A, Quat, Vec3};
use racer_core::livery;
use racer_core::mesh::Mesh;
use racer_core::wheel;
use racer_core::{lerp, sound};

use crate::city_view::LAMPLIT;
use crate::convert::{self, add_surface, quaternion, vector};
use crate::finish::{self, Finish};

struct RivalView {
    body: Gd<MeshInstance3D>,
    trim: Gd<ShaderMaterial>,
    engine: Gd<AudioStreamPlayer3D>,
    /// Which set of wheels, and the first of its four there.
    wheels: (usize, i32),
}

pub struct RivalViews {
    pub root: Gd<Node3D>,
    views: Vec<RivalView>,
    wheels: Vec<Gd<MultiMesh>>,
}

impl RivalViews {
    pub fn build(field: &Field, finish: &Finish) -> RivalViews {
        let mut root = Node3D::new_alloc();
        root.set_name("Rivals");
        let mut views = Vec::new();
        let mut wheels = Vec::new();
        let mut models: Vec<Model> = field.rivals.iter().map(|rival| rival.model).collect();
        models.sort_by_key(|model| model.index());
        models.dedup();
        for (set, model) in models.into_iter().enumerate() {
            let shape = model.shape();
            let team: Vec<&Rival> = field.rivals.iter().filter(|r| r.model == model).collect();
            let rubber = finish.trim();
            let mut wheel = ArrayMesh::new_gd();
            add_surface(&mut wheel, &trim(wheel::wheel(&shape)), &rubber.upcast());
            let mut all = MultiMesh::new_gd();
            all.set_transform_format(TransformFormat::TRANSFORM_3D);
            all.set_mesh(&wheel);
            all.set_instance_count(4 * team.len() as i32);
            let mut node = MultiMeshInstance3D::new_alloc();
            node.set_multimesh(&all);
            root.add_child(&node);
            wheels.push(all);

            let mut paint = Mesh::default();
            let mut rest = Vec::new();
            for (kind, mesh) in car_model::body(&shape).into_iter().flat_map(|p| p.surfaces) {
                if kind == Material::Paint {
                    paint.append(&mesh, Affine3A::IDENTITY);
                } else {
                    rest.push((kind, mesh));
                }
            }
            let rest = trim(rest);
            let voice = convert::sound(&sound::engine(model.voice()), true);
            for (i, rival) in team.into_iter().enumerate() {
                let livery = livery::livery(&BodyShape {
                    paint: rival.colours.0,
                    accent: rival.colours.1,
                    style: Style {
                        number: shape.style.number.map(|_| rival.number),
                        ..shape.style
                    },
                    ..shape
                });
                let trim = finish.trim();
                let mut mesh = ArrayMesh::new_gd();
                let coat = finish.paint(&livery);
                add_surface(&mut mesh, &paint, &coat.upcast());
                add_surface(&mut mesh, &rest, &trim.clone().upcast());
                let mut body = MeshInstance3D::new_alloc();
                body.set_mesh(&mesh);
                let mut engine = AudioStreamPlayer3D::new_alloc();
                engine.set_stream(&voice);
                engine.set_autoplay(true);
                engine.set_unit_size(5.0);
                engine.set_max_distance(110.0);
                body.add_child(&engine);
                root.add_child(&body);
                views.push((
                    rival.number,
                    RivalView {
                        body,
                        trim,
                        engine,
                        wheels: (set, 4 * i as i32),
                    },
                ));
            }
        }
        // Back in the order of the field.
        views.sort_by_key(|(number, _)| {
            field
                .rivals
                .iter()
                .position(|rival| rival.number == *number)
        });
        let views = views.into_iter().map(|(_, view)| view).collect();
        convert::join_layer(&root, LAMPLIT);
        RivalViews {
            root,
            views,
            wheels,
        }
    }

    /// Moves everything to match the cars. `blend` goes from the previous
    /// physics step (0) to the latest one (1).
    pub fn update(&mut self, field: &Field, blend: f32) {
        for (view, rival) in self.views.iter_mut().zip(&field.rivals) {
            let (last, car) = (&rival.last, &rival.car);
            let rot = last.rot.slerp(car.rot, blend);
            let pos = last.pos.lerp(car.pos, blend);
            view.body
                .set_transform(place(pos - rot * Vec3::Y * car.spec.com_height, rot));
            let steer = lerp(last.steer_angle, car.steer_angle, blend);
            let (set, first) = view.wheels;
            for (i, wheel) in car.wheels.iter().enumerate() {
                let centre = last.wheel_centre(i).lerp(car.wheel_centre(i), blend);
                let turn = if i < 2 { -steer } else { 0.0 };
                // The mesh's outer face points right; turn it for the left.
                let (flip, spin) = if i % 2 == 0 {
                    (std::f32::consts::PI, wheel.angle)
                } else {
                    (0.0, -wheel.angle)
                };
                let turned = Quat::from_rotation_y(turn + flip) * Quat::from_rotation_x(spin);
                self.wheels[set].set_instance_transform(
                    first + i as i32,
                    place(pos + rot * centre, rot * turned),
                );
            }
            let glow: f32 = if rival.braking { 3.0 } else { 0.35 };
            view.trim
                .set_shader_parameter("tail_glow", &glow.to_variant());
            view.engine
                .set_pitch_scale((car.rpm / sound::ENGINE_RPM).clamp(0.3, 3.0));
            view.engine.set_volume_db(lerp(-15.0, -7.0, rival.throttle));
            view.engine.set_stream_paused(false);
        }
    }

    pub fn mute(&mut self) {
        for view in &mut self.views {
            view.engine.set_stream_paused(true);
        }
    }
}

fn place(pos: Vec3, rot: Quat) -> Transform3D {
    Transform3D::new(Basis::from_quaternion(quaternion(rot)), vector(pos))
}

/// Puts parts of several materials in one mesh.
fn trim(parts: Vec<(Material, Mesh)>) -> Mesh {
    let mut whole = Mesh::default();
    for (kind, mut mesh) in parts {
        finish::mark(kind, &mut mesh);
        whole.append(&mesh, Affine3A::IDENTITY);
    }
    whole
}
