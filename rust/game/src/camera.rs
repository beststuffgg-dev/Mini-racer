//! Where the camera stands and what it looks at.

use godot::classes::{Camera3D, Time};
use godot::prelude::*;
use racer_core::car_shape::NEAREST;
use racer_core::glam::{Quat, Vec3};
use racer_core::track::Track;
use racer_core::vehicle::Car;
use racer_core::{lerp, smoothstep};

use crate::convert::vector;

#[derive(Clone, Copy, Default, PartialEq)]
enum View {
    #[default]
    Chase,
    Far,
    Bonnet,
    /// From the driver's seat.
    Inside,
}

/// What is in front of the camera this frame.
pub struct Shot<'a> {
    pub last: &'a Car,
    pub car: &'a Car,
    /// From the previous physics step (0) to the latest one (1).
    pub blend: f32,
    pub track: &'a Track,
    pub clock: f32,
    /// Where the view over the bonnet looks from, above the middle of the car.
    pub bonnet: Vec3,
    /// Where the driver's head is, likewise.
    pub driver: Vec3,
}

impl Shot<'_> {
    /// Where the car is, and how it is turned.
    pub fn place(&self) -> (Vec3, Quat) {
        (
            self.last.pos.lerp(self.car.pos, self.blend),
            self.last.rot.slerp(self.car.rot, self.blend),
        )
    }
}

pub struct Rig {
    view: View,
    pub heading: Vec3,
    /// From hits, and soon over.
    pub shake: f32,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            view: View::default(),
            heading: Vec3::NEG_Z,
            shake: 0.0,
        }
    }
}

impl Rig {
    /// Looks out from the driver's seat.
    pub fn sit_inside(&mut self) {
        self.view = View::Inside;
    }

    pub fn look_over_bonnet(&mut self) {
        self.view = View::Bonnet;
    }

    pub fn next_view(&mut self) {
        self.view = match self.view {
            View::Chase => View::Far,
            View::Far => View::Bonnet,
            View::Bonnet => View::Inside,
            View::Inside => View::Chase,
        };
    }

    pub fn inside(&self) -> bool {
        self.view == View::Inside
    }

    /// Looks back at the front of the car, which stands above the right half of
    /// the menu, and sways a little.
    pub fn show_off(&self, camera: &mut Gd<Camera3D>, shot: &Shot) {
        let (pos, rot) = shot.place();
        let clock = Time::singleton().get_ticks_msec() as f32 / 1000.0;
        let turn = Quat::from_rotation_y(2.55 + 0.3 * (clock * 0.16).sin());
        let away = turn * rot * Vec3::Z;
        // A wider view for a long or tall car, as the start gate stands in the
        // way further off. The first car is the measure.
        let half = shot.car.spec.half_size;
        let size = (half.z / 2.0).max(half.y / 0.62);
        let mut eye = pos + away * 6.0 + Vec3::Y * 0.9 * size;
        eye.y = eye.y.max(shot.track.height(eye.x, eye.z) + 0.5);
        let beside = Vec3::Y.cross(away).normalize_or_zero();
        let wide = (24.0_f32.to_radians().tan() * size).atan() * 2.0;
        camera.set_fov(wide.to_degrees());
        camera.look_at_from_position(
            vector(eye),
            vector(pos - (beside * 1.45 + Vec3::Y * 0.5) * size),
        );
    }

    pub fn follow(&mut self, camera: &mut Gd<Camera3D>, shot: &Shot, delta: f32) {
        let car = shot.car;
        let (pos, rot) = shot.place();
        let speed = car.vel.length();
        let fast = smoothstep(8.0, 45.0, speed);
        self.shake *= (-6.0 * delta).exp();
        let clock = shot.clock * 40.0;
        let shake = Vec3::new(clock.sin(), (clock * 1.3).cos(), 0.0) * self.shake * 0.25;
        camera.set_fov(lerp(64.0, 80.0, fast));
        let on_car = matches!(self.view, View::Bonnet | View::Inside);
        camera.set_near(if on_car { NEAREST } else { 0.15 });

        if on_car {
            let inside = self.inside();
            let seat = if inside { shot.driver } else { shot.bonnet };
            let eye = pos + rot * (seat - Vec3::Y * car.spec.com_height + shake * 0.4);
            // A driver looks a little into the corner.
            let steer = lerp(shot.last.steer_angle, car.steer_angle, shot.blend);
            let aside = if inside { steer * 0.35 } else { 0.0 };
            let ahead = rot * Vec3::new(aside, if inside { -0.13 } else { -0.06 }, -1.0);
            if inside {
                camera.set_fov(lerp(60.0, 68.0, fast));
            }
            camera
                .look_at_from_position_ex(vector(eye), vector(eye + ahead * 10.0))
                .up(vector(rot * Vec3::Y))
                .done();
            return;
        }

        // Follow a blend of where the car points and where it is going, so
        // slides show off the car's side without losing sight of the road.
        let flat = |v: Vec3| v.with_y(0.0).normalize_or_zero();
        let nose = flat(rot * Vec3::NEG_Z);
        let moving = smoothstep(3.0, 12.0, speed) * f32::from(u8::from(car.gear > 0));
        let wanted = (nose + flat(car.vel) * 0.9 * moving).normalize_or(nose);
        let follow = 1.0 - (-7.0 * delta).exp();
        self.heading = self.heading.lerp(wanted, follow).normalize_or(nose);

        let (back, above) = if self.view == View::Far {
            (7.6, 2.9)
        } else {
            (5.3, 2.0)
        };
        let half = car.spec.half_size;
        let back = back + (half.z - 2.0) - 0.5 * fast;
        let above = above + 1.6 * (half.y - 0.62);
        let mut eye = pos - self.heading * back + Vec3::Y * above + shake;
        eye.y = eye.y.max(shot.track.height(eye.x, eye.z) + 0.9);
        let target = pos + self.heading * 3.5 + Vec3::Y * 0.35;
        camera.look_at_from_position(vector(eye), vector(target));
    }
}
