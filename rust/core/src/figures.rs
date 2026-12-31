//! What a car can do, worked out from its numbers: for the garage to show and
//! to find opponents of the same class.

use crate::ground::{KINDS, TARMAC};
use crate::vehicle::CarSpec;

const GRAVITY: f32 = 9.81;
/// A hundred kilometres an hour.
const HUNDRED: f32 = 100.0 / 3.6;

#[derive(Clone, Copy, Debug)]
pub struct Figures {
    /// Metres per second.
    pub top_speed: f32,
    /// Seconds from standing to a hundred kilometres an hour.
    pub to_hundred: f32,
    /// In corners at speed, as a share of gravity, on dry tarmac with road
    /// tyres. No tyres suit every road, so they do not count here.
    pub cornering: f32,
    /// Metres it takes to stop from a hundred kilometres an hour.
    pub stopping: f32,
    /// How well its tyres suit each kind of ground.
    pub grip: [f32; KINDS],
    pub toughness: f32,
}

impl Figures {
    pub fn of(spec: &CarSpec) -> Figures {
        let hold = TARMAC.grip * spec.grip;
        let traction = hold
            * GRAVITY
            * match spec.front_drive {
                0.0 => 0.6,
                // The nose lifts as the car pulls away.
                front if front >= 1.0 => 0.52,
                _ => 1.0,
            };
        let gain = |v: f32| {
            let air = spec.drag * v * v / spec.mass;
            (spec.pull_at(v) / spec.mass).min(traction) - air - 0.13
        };

        const TICK: f32 = 0.01;
        let (mut v, mut to_hundred, mut time) = (0.0, 20.0, 0.0);
        while time < 90.0 {
            let more = gain(v);
            if more < 0.02 {
                break;
            }
            if v < HUNDRED && v + more * TICK >= HUNDRED {
                to_hundred = time;
            }
            v += more * TICK;
            time += TICK;
        }

        let press = |v: f32| 1.0 + spec.downforce * v * v / (spec.mass * GRAVITY);
        let brakes = spec.brake_torque / spec.wheel_radius / spec.mass;
        let slowing = brakes.min(hold * GRAVITY * press(HUNDRED * 0.6));
        Figures {
            top_speed: v,
            to_hundred,
            cornering: hold * press(32.0),
            stopping: HUNDRED * HUNDRED / (2.0 * slowing),
            grip: spec.tyres,
            toughness: spec.toughness,
        }
    }

    /// One number for how quick the car is. The first car's is about 300.
    pub fn rating(&self) -> f32 {
        242.0
            * (0.34 * 4.4 / self.to_hundred
                + 0.16 * self.top_speed / 63.0
                + 0.36 * self.cornering / 2.18
                + 0.14 * 25.0 / self.stopping)
    }
}

/// The car made just so much better or worse that it has this rating.
pub fn matched(spec: &CarSpec, rating: f32) -> CarSpec {
    let better = |by: f32| {
        let mut spec = spec.clone();
        spec.torque
            .iter_mut()
            .for_each(|torque| *torque *= 1.0 + by);
        spec.grip *= 1.0 + 0.4 * by;
        spec.brake_torque *= 1.0 + 0.6 * by;
        spec
    };
    let (mut low, mut high) = (-0.75, 2.2);
    for _ in 0..14 {
        let middle = (low + high) / 2.0;
        if Figures::of(&better(middle)).rating() < rating {
            low = middle;
        } else {
            high = middle;
        }
    }
    better(low)
}
