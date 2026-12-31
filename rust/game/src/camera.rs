//! Where the camera stands and what it looks at.

use godot::classes::{Camera3D, Time};
use godot::prelude::*;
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
}

/// What is in front of the camera this frame.
pub struct Shot<'a> {
    pub last: &'a Car,
    pub car: &'a Car,
    /// From the previous physics step (0) to the latest one (1).
    pub blend: f32,
    pub track: &'a Track,
    pub clock: f32,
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
    pub fn next_view(&mut self) {
        self.view = match self.view {
            View::Chase => View::Far,
            View::Far => View::Bonnet,
            View::Bonnet => View::Chase,
        };
    }

    /// Looks back at the front of the car, which stands above the right half of
    /// the menu, and sways a little.
    pub fn show_off(&self, camera: &mut Gd<Camera3D>, shot: &Shot) {
        let (pos, rot) = shot.place();
        let clock = Time::singleton().get_ticks_msec() as f32 / 1000.0;
        let turn = Quat::from_rotation_y(2.55 + 0.3 * (clock * 0.16).sin());
        let away = turn * rot * Vec3::Z;
        let mut eye = pos + away * 6.0 + Vec3::Y * 0.9;
        eye.y = eye.y.max(shot.track.height(eye.x, eye.z) + 0.5);
        let beside = Vec3::Y.cross(away).normalize_or_zero();
        camera.set_fov(48.0);
        camera.look_at_from_position(vector(eye), vector(pos - beside * 1.45 - Vec3::Y * 0.65));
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

        if self.view == View::Bonnet {
            let eye = pos + rot * (Vec3::new(0.0, 0.62, -0.55) + shake * 0.4);
            let ahead = rot * Vec3::new(0.0, -0.06, -1.0);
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
        let mut eye = pos - self.heading * (back - 0.5 * fast) + Vec3::Y * above + shake;
        eye.y = eye.y.max(shot.track.height(eye.x, eye.z) + 0.9);
        let target = pos + self.heading * 3.5 + Vec3::Y * 0.35;
        camera.look_at_from_position(vector(eye), vector(target));
    }
}
