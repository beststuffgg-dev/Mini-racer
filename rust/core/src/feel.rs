//! What comes through to the player's hands: tyres losing their hold, rough
//! ground and knocks.

use crate::smoothstep;
use crate::vehicle::Car;

/// Metres between bumps that are felt one by one.
const BUMPS_APART: f32 = 2.6;
/// Seconds between the shudders of a sliding tyre.
const SHUDDER: f32 = 0.085;
/// Weaker than this is not worth a buzz.
const LEAST: f32 = 0.08;

/// A short buzz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Buzz {
    /// 0 to 1.
    pub strength: f32,
    /// In seconds.
    pub lasts: f32,
    /// Whether it is a dull thump rather than a fine tremble.
    pub deep: bool,
}

/// How hard the tyres slide, and how rough the ground under them is, 0 to 1.
fn sensed(car: &Car) -> (f32, f32) {
    let speed = car.vel.length();
    let share = |of: &dyn Fn(usize) -> f32| (0..4).map(of).sum::<f32>() / 4.0;
    let slide = share(&|i| {
        let wheel = &car.wheels[i];
        if wheel.grounded {
            smoothstep(1.2, 3.0, wheel.slip)
        } else {
            0.0
        }
    });
    let rough = share(&|i| {
        let wheel = &car.wheels[i];
        if wheel.grounded {
            smoothstep(0.006, 0.034, wheel.surface.bumps) + wheel.surface.rumble
        } else {
            0.0
        }
    });
    (
        slide * smoothstep(3.0, 10.0, speed),
        rough.min(1.0) * smoothstep(2.0, 20.0, speed),
    )
}

/// Turns what the car does into buzzes, one at a time.
#[derive(Default)]
pub struct Feel {
    /// Metres until the next bump.
    until_bump: f32,
    /// Counts bumps, to make them uneven.
    bumps: u32,
    /// Seconds until the tyres shudder again.
    until_shudder: f32,
    /// A knock drowns out everything for a moment.
    numb_for: f32,
}

impl Feel {
    /// What is felt during the next `delta` seconds. `hit` is how hard the car
    /// was hit just now, 0 to 1.
    pub fn step(&mut self, car: &Car, hit: f32, delta: f32) -> Option<Buzz> {
        self.numb_for -= delta;
        self.until_shudder -= delta;
        self.until_bump -= car.vel.length() * delta;
        if hit > 0.0 {
            let lasts = 0.07 + 0.16 * hit;
            self.numb_for = lasts;
            return Some(Buzz {
                strength: 0.45 + 0.55 * hit,
                lasts,
                deep: true,
            });
        }
        if self.numb_for > 0.0 {
            return None;
        }
        let (slide, rough) = sensed(car);
        if slide > LEAST && self.until_shudder <= 0.0 {
            self.until_shudder = SHUDDER;
            return Some(Buzz {
                strength: 0.2 + 0.5 * slide,
                lasts: 0.03 + 0.03 * slide,
                deep: false,
            });
        }
        if self.until_bump <= 0.0 {
            self.bumps = self.bumps.wrapping_add(1);
            // No two bumps are alike.
            let uneven = (self.bumps as f32 * 0.618_034).fract();
            self.until_bump = BUMPS_APART * (0.6 + 0.8 * uneven);
            let strength = 0.6 * rough * (0.65 + 0.35 * uneven);
            return (strength > LEAST).then_some(Buzz {
                strength,
                lasts: 0.02 + 0.025 * rough,
                deep: true,
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garage::Model;
    use crate::ground::{GRASS, GRAVEL, Season, Surface, TARMAC};
    use crate::track::{Course, Event, Track};
    use crate::vehicle::DT;

    /// Mean strength over two seconds at 30 m/s.
    fn felt(surface: Surface, slip: f32) -> f32 {
        let track = Track::of(Event::new(Course::Drag, 4, Season::Summer));
        let mut car = Car::on_road(Model::default().spec(), &track, track.start);
        car.vel = car.forward() * 30.0;
        for wheel in &mut car.wheels {
            (wheel.surface, wheel.slip) = (surface, slip);
        }
        let mut feel = Feel::default();
        (0..(2.0 / DT) as usize)
            .filter_map(|_| feel.step(&car, 0.0, DT))
            .map(|buzz| buzz.strength * buzz.lasts)
            .sum::<f32>()
            / 2.0
    }

    #[test]
    fn grass_and_slides_are_felt_but_good_road_is_not() {
        assert_eq!(felt(TARMAC, 0.3), 0.0);
        let (gravel, grass) = (felt(GRAVEL, 0.3), felt(GRASS, 0.3));
        assert!(grass > 4.0 * gravel, "{grass} {gravel}");
        assert!(felt(TARMAC, 2.5) > 0.1);
    }

    #[test]
    fn a_hit_drowns_out_the_rest() {
        let track = Track::of(Event::new(Course::Drag, 4, Season::Summer));
        let mut car = Car::on_road(Model::default().spec(), &track, track.start);
        car.vel = car.forward() * 30.0;
        for wheel in &mut car.wheels {
            (wheel.surface, wheel.slip) = (GRASS, 3.0);
        }
        let mut feel = Feel::default();
        let knock = feel.step(&car, 1.0, DT).unwrap();
        assert!(knock.deep && knock.strength == 1.0);
        let steps = (knock.lasts * 0.9 / DT) as usize;
        assert!((0..steps).all(|_| feel.step(&car, 0.0, DT).is_none()));
    }
}
