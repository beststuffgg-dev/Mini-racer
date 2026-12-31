//! A computer driver. Used to test handling now, and for rivals later.

use glam::Vec3;

use crate::track::{STEP, Track};
use crate::vehicle::{Car, Controls};

#[derive(Clone, Copy, Debug)]
pub struct Driver {
    /// Share of the available grip it plans to use, about 0.5 to 1.
    pub skill: f32,
    /// Where on the road it keeps to: metres right of the middle.
    pub lane: f32,
}

impl Driver {
    pub fn drive(&self, car: &Car, track: &Track) -> Controls {
        let Some((s, _)) = track.locate(car.pos.x, car.pos.z) else {
            return Controls::default();
        };
        let speed = car.speed().max(0.0);
        let point = track.at(s + 6.0 + speed * 0.42);
        let target = point.pos + point.right() * self.lane;
        let to = target - car.pos;
        let right = car.rot * Vec3::X;
        let angle = to.dot(right).atan2(to.dot(car.forward()));

        let limit = self.safe_speed(car, track, s);
        Controls {
            steer: (angle * 2.6).clamp(-1.0, 1.0),
            throttle: if speed < limit { 1.0 } else { 0.0 },
            brake: ((speed - limit - 0.8) * 0.4).clamp(0.0, 1.0),
            ..Controls::default()
        }
    }

    /// Fastest speed now that still allows braking for every corner ahead.
    fn safe_speed(&self, car: &Car, track: &Track, s: f32) -> f32 {
        let speed = car.speed().max(0.0);
        let here = track.road_surface(&track.at(s)).grip_of(&car.spec.tyres);
        let braking = 6.0 * here * car.spec.grip * self.skill;
        let ahead = 20.0 + speed * speed / (2.0 * braking);
        let mut limit = f32::MAX;
        let mut distance = 0.0;
        while distance < ahead {
            let point = track.at(s + distance);
            let grip = 9.81
                * track.road_surface(&point).grip_of(&car.spec.tyres)
                * car.spec.grip
                * self.skill;
            let corner = (grip / point.curvature.abs().max(1e-4)).sqrt();
            limit = limit.min((corner * corner + 2.0 * braking * distance).sqrt());
            distance += STEP;
        }
        limit
    }
}
