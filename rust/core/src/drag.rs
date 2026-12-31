//! Drag racing: getting away with the right revs and changing gear by hand.

use crate::rng::Rng;
use crate::track::Track;
use crate::vehicle::{Car, Controls};
use crate::{driver::Driver, smoothstep};

/// A quarter of a mile.
pub const LENGTH: f32 = 402.0;
/// From the middle of the road to the middle of each lane.
pub const LANE: f32 = 2.9;
/// Good revs to start with, as shares of the engine's limit.
pub const LAUNCH: (f32, f32) = (0.52, 0.68);
/// Good revs to change up at.
pub const SHIFT: (f32, f32) = (0.86, 1.0);
/// Seconds that a start goes on being good or bad for.
const GETTING_AWAY: f32 = 1.4;
const IDLE: f32 = 1000.0;

/// How something the driver timed turned out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    SlowStart,
    GoodStart,
    Wheelspin,
    EarlyShift,
    GoodShift,
    LateShift,
}

/// The clutch and gear lever of a car whose driver works them.
#[derive(Clone, Debug, Default)]
pub struct Gearbox {
    /// Seconds since the clutch bit, or `None` while the car is held.
    away: Option<f32>,
    /// Revs it started with, as a share of the limit.
    launch: f32,
    /// The latest thing timed, and how many seconds ago.
    pub timed: Option<(Timing, f32)>,
}

impl Gearbox {
    pub fn is_held(&self) -> bool {
        self.away.is_none()
    }

    /// Revs that the engine runs up to with the clutch open.
    pub fn free_revs(throttle: f32, redline: f32) -> f32 {
        IDLE + throttle * (redline * 1.02 - IDLE)
    }

    /// The pedal for these revs, given as a share of the limit.
    pub fn throttle_for(revs: f32, redline: f32) -> f32 {
        ((revs * redline - IDLE) / (redline * 1.02 - IDLE)).clamp(0.0, 1.0)
    }

    /// Moves on by `delta` seconds. `held` is before the start.
    pub fn step(&mut self, held: bool, revs: f32, delta: f32) {
        if let Some((_, ago)) = &mut self.timed {
            *ago += delta;
        }
        if held {
            self.away = None;
        } else if let Some(away) = &mut self.away {
            *away += delta;
        } else {
            self.away = Some(0.0);
            self.launch = revs;
            self.tell(if revs < LAUNCH.0 {
                Timing::SlowStart
            } else if revs > LAUNCH.1 {
                Timing::Wheelspin
            } else {
                Timing::GoodStart
            });
        }
    }

    pub fn shifted(&mut self, revs: f32) {
        self.tell(if revs < SHIFT.0 {
            Timing::EarlyShift
        } else if revs < SHIFT.1 {
            Timing::GoodShift
        } else {
            Timing::LateShift
        });
    }

    fn tell(&mut self, timing: Timing) {
        self.timed = Some((timing, 0.0));
    }

    /// 1 just after the start, falling to 0 once the car is well away.
    fn getting_away(&self) -> f32 {
        1.0 - smoothstep(GETTING_AWAY * 0.6, GETTING_AWAY, self.away.unwrap_or(0.0))
    }

    /// Share of the engine's pull that gets through. It bogs down when it
    /// started with too few revs. With enough, the flywheel adds its push.
    pub fn pull(&self) -> f32 {
        let short = smoothstep(0.0, 0.4, LAUNCH.0 - self.launch);
        let kick = smoothstep(LAUNCH.0 - 0.1, LAUNCH.0, self.launch);
        1.0 + (0.5 * kick - 0.7 * short) * self.getting_away() + self.spin()
    }

    /// The most that gets to the road, as a share of what the tyres can hold:
    /// nearly all of it after a good start, however strong the engine is.
    /// `None` when nothing holds it back.
    pub fn most(&self) -> Option<f32> {
        let start = self.getting_away();
        if self.launch > LAUNCH.1 || start == 0.0 {
            return None;
        }
        let short = smoothstep(0.0, 0.3, LAUNCH.0 - self.launch);
        Some((0.95 - 0.6 * short) / start)
    }

    /// How far the tyres are let spin, 0 to 1, after too many revs.
    pub fn spin(&self) -> f32 {
        smoothstep(0.0, 0.16, self.launch - LAUNCH.1) * self.getting_away()
    }
}

/// How a computer driver times things.
#[derive(Clone, Copy, Debug)]
pub struct Habits {
    /// Revs it starts with and changes up at, as shares of the limit.
    pub launch: f32,
    pub shift: f32,
    /// Seconds before it notices the green lamp.
    pub reaction: f32,
}

impl Habits {
    pub const PERFECT: Habits = Habits {
        launch: 0.6,
        shift: 0.96,
        reaction: 0.0,
    };

    pub fn of_rival(rng: &mut Rng) -> Habits {
        Habits {
            launch: rng.range(0.42, 0.76),
            shift: rng.range(0.78, 0.98),
            reaction: rng.range(0.1, 0.3),
        }
    }

    /// `time` is that since the start, or `None` before it.
    pub fn drive(&self, car: &Car, track: &Track, lane: f32, time: Option<f32>) -> Controls {
        let redline = car.spec.redline;
        if time.is_none_or(|time| time < self.reaction) {
            return Controls {
                throttle: Gearbox::throttle_for(self.launch, redline),
                handbrake: true,
                ..Controls::default()
            };
        }
        let steer = Driver { skill: 1.0, lane }.drive(car, track).steer;
        Controls {
            steer,
            throttle: 1.0,
            shift: car.rpm > self.shift * redline,
            ..Controls::default()
        }
    }
}
