//! What moves in front of the driver: the steering wheel and two needles.

use godot::classes::{ArrayMesh, Material as GodotMaterial, MeshInstance3D};
use godot::prelude::*;
use racer_core::car_model::Material;
use racer_core::car_shape::BodyShape;
use racer_core::interior::{self, Cockpit, SWEEP};
use racer_core::lerp;
use racer_core::mesh::Mesh;
use racer_core::vehicle::Car;

use crate::convert::{add_surface, vector};
use crate::finish;

/// Turns of the steering wheel for one of the front wheels.
const STEERING: f32 = 3.6;
/// Where the speedometer ends, in m/s.
const FASTEST: f32 = 90.0;

pub struct CockpitView {
    wheel: Gd<Node3D>,
    revs: Gd<Node3D>,
    speed: Gd<Node3D>,
}

impl CockpitView {
    pub fn build(
        shape: &BodyShape,
        root: &mut Gd<Node3D>,
        material: &Gd<GodotMaterial>,
    ) -> CockpitView {
        let cockpit = Cockpit::of(shape);
        let mut add = |at, lean: f32, surfaces: Vec<(Material, Mesh)>| {
            let mut mesh = ArrayMesh::new_gd();
            add_surface(&mut mesh, &finish::merged(surfaces), material);
            let mut moving = MeshInstance3D::new_alloc();
            moving.set_mesh(&mesh);
            // The holder leans, and what is in it turns.
            let mut holder = Node3D::new_alloc();
            holder.set_position(vector(at));
            holder.set_rotation(Vector3::new(-lean, 0.0, 0.0));
            holder.add_child(&moving);
            root.add_child(&holder);
            moving.upcast::<Node3D>()
        };
        let needle = || vec![(Material::Dial, interior::needle(cockpit.dial_radius))];
        CockpitView {
            wheel: add(
                cockpit.wheel,
                cockpit.wheel_lean,
                interior::steering_wheel(shape),
            ),
            revs: add(cockpit.dials[0], cockpit.dial_lean, needle()),
            speed: add(cockpit.dials[1], cockpit.dial_lean, needle()),
        }
    }

    pub fn show(&mut self, steer: f32, car: &Car) {
        let turn = |node: &mut Gd<Node3D>, angle: f32| {
            node.set_rotation(Vector3::new(0.0, 0.0, angle));
        };
        turn(&mut self.wheel, -steer * STEERING);
        let needle = |share: f32| lerp(SWEEP, -SWEEP, share.clamp(0.0, 1.0));
        turn(&mut self.revs, needle(car.rpm / car.spec.redline * 0.9));
        turn(&mut self.speed, needle(car.vel.length() / FASTEST));
    }
}
