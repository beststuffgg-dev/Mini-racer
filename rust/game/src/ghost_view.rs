//! The see-through car that repeats a drive.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{ArrayMesh, MeshInstance3D};
use godot::prelude::*;
use racer_core::car_model;
use racer_core::car_shape::BodyShape;
use racer_core::ghost::{Ghost, Pose};
use racer_core::glam::{Affine3A, Quat, Vec3};
use racer_core::mesh::Mesh;
use racer_core::vehicle::Car;
use racer_core::wheel;

use crate::convert::{self, add_surface, quaternion, vector};
use crate::effects::UNREFLECTED;

/// Metres from the player's car at which it can be seen.
const CLEAR: f32 = 2.5;

pub struct GhostView {
    pub root: Gd<MeshInstance3D>,
    ghost: Ghost,
    /// From the middle of the car's mass down to where its model starts.
    drop: f32,
}

impl GhostView {
    /// `car` stands at rest and shows where the wheels go.
    pub fn build(ghost: Ghost, shape: &BodyShape, car: &Car) -> GhostView {
        // One mesh, so that it is drawn in one go.
        let mut whole = Mesh::default();
        for part in car_model::body(shape) {
            for (_, mesh) in &part.surfaces {
                whole.append(mesh, Affine3A::IDENTITY);
            }
        }
        let drop = car.spec.com_height;
        for wheel in 0..4 {
            let turn = if wheel % 2 == 0 {
                std::f32::consts::PI
            } else {
                0.0
            };
            let place = Affine3A::from_rotation_translation(
                Quat::from_rotation_y(turn),
                car.wheel_centre(wheel) + Vec3::Y * drop,
            );
            for (_, mesh) in wheel::wheel(shape) {
                whole.append(&mesh, place);
            }
        }
        let material = convert::shader_material("res://shaders/ghost.gdshader");
        let mut mesh = ArrayMesh::new_gd();
        add_surface(&mut mesh, &whole, &material.upcast());
        let mut root = MeshInstance3D::new_alloc();
        root.set_name("Ghost");
        root.set_mesh(&mesh);
        root.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        root.set_layer_mask(UNREFLECTED);
        GhostView { root, ghost, drop }
    }

    /// Shows the ghost as it was at `time`, unless it is inside `car`.
    pub fn update(&mut self, time: f32, shown: bool, car: &Car) {
        let pose = self.ghost.at(time);
        let clear = |pose: &Pose| pose.pos.distance(car.pos) > CLEAR;
        self.root
            .set_visible(shown && pose.as_ref().is_some_and(clear));
        if let Some(pose) = pose {
            self.stand(pose);
        }
    }

    /// Puts it in view before the start, so that everything it takes to draw
    /// it is ready.
    pub fn rehearse(&mut self, car: &Car) {
        self.root.set_visible(true);
        self.stand(Pose {
            pos: car.pos + car.rot * Vec3::X * 1.5,
            rot: car.rot,
        });
    }

    fn stand(&mut self, Pose { pos, rot }: Pose) {
        self.root.set_transform(Transform3D::new(
            Basis::from_quaternion(quaternion(rot)),
            vector(pos - rot * Vec3::Y * self.drop),
        ));
    }
}
