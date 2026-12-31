//! Stars for quick drives: the times it takes, and the drive that sets them.

use crate::drag::{Gearbox, Habits};
use crate::driver::Driver;
use crate::field::grid_place;
use crate::ghost::Ghost;
use crate::scenery::Scenery;
use crate::track::{Course, Track};
use crate::vehicle::{Car, CarSpec, Controls, DT};

/// The most there are for one drive.
pub const MOST: usize = 3;
/// How careful the driver is that sets the pace.
const SKILL: f32 = 0.6;
/// Times for two and three stars, compared to that driver's.
const SHARES: [f32; 2] = [0.99, 0.93];
/// The same for drag races, where the pace is that of perfect timing.
const DRAG_SHARES: [f32; 2] = [1.08, 1.035];
/// Seconds before the start of a drag race, to get the revs right.
const REVVING: f32 = 1.5;
/// Seconds until a driver who is stuck is helped back to the road, and until
/// it gives up.
const STUCK: f32 = 3.0;
const TOO_LONG: f32 = 500.0;
/// Credits for each star outside the career, for every second it should take.
const PAY: f32 = 2.0;
const LEAST_PAY: u32 = 50;

/// The times that two and three stars take. Whoever finishes has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Targets {
    pub two: f32,
    pub three: f32,
}

impl Targets {
    /// `par` is what the driver who sets the pace takes.
    pub fn of(course: Course, par: f32) -> Targets {
        let shares = if course == Course::Drag {
            DRAG_SHARES
        } else {
            SHARES
        };
        // As they are shown, so that a time that looks the same is enough.
        let [two, three] = shares.map(|share| (par * share * 10.0).round() / 10.0);
        Targets { two, three }
    }

    pub fn stars(&self, time: f32) -> usize {
        let within = |target: f32| (time * 10.0 + 0.001).floor() <= (target * 10.0).round();
        1 + usize::from(within(self.two)) + usize::from(within(self.three))
    }

    /// The most that can still be had at this time, and until when.
    pub fn within_reach(&self, time: f32) -> (usize, Option<f32>) {
        match self.stars(time) {
            1 => (1, None),
            stars => (stars, self.time_for(stars)),
        }
    }

    pub fn time_for(&self, stars: usize) -> Option<f32> {
        match stars {
            2 => Some(self.two),
            3 => Some(self.three),
            _ => None,
        }
    }
}

/// What each star is worth outside the career. Longer races pay more.
pub fn worth(par: f32) -> u32 {
    ((par * PAY / 10.0).round() as u32 * 10).max(LEAST_PAY)
}

/// A drive from the start to the finish without anyone in the way, and how
/// long it took.
pub fn pace(track: &Track, scenery: &Scenery, spec: CarSpec) -> (Ghost, f32) {
    let rivals = track.course.rivals();
    let (start, side) = if rivals > 0 {
        grid_place(track, rivals)
    } else {
        (track.start, 0.0)
    };
    let mut car = Car::on_road(spec, track, start);
    car.move_aside(track, side);
    let by_hand = track.course == Course::Drag;
    car.gearbox = by_hand.then(Gearbox::default);
    let choose = |car: &Car, since: Option<f32>| -> Controls {
        if by_hand {
            Habits::PERFECT.drive(car, track, side, since)
        } else {
            let (skill, lane) = (SKILL, 0.0);
            Driver { skill, lane }.drive(car, track)
        }
    };
    if by_hand {
        for _ in 0..(REVVING / DT) as usize {
            let controls = choose(&car, None);
            car.step(&controls, track, scenery, &mut Vec::new());
        }
    }
    let mut ghost = Ghost::default();
    let (mut progress, mut time, mut still) = (start, 0.0, 0.0);
    while progress < track.finish && time < TOO_LONG {
        let controls = choose(&car, Some(time));
        car.step(&controls, track, scenery, &mut Vec::new());
        ghost.record(time, &car);
        time += DT;
        if let Some((s, _)) = track.locate(car.pos.x, car.pos.z) {
            progress = track.carry_on(progress, s);
        }
        still = if car.speed().abs() < 1.0 {
            still + DT
        } else {
            0.0
        };
        if still > STUCK {
            car.place(track, progress);
            still = 0.0;
        }
    }
    (ghost, time)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicker_drives_get_more_stars() {
        let targets = Targets::of(Course::Stage, 100.0);
        assert_eq!((targets.two, targets.three), (99.0, 93.0));
        // A time that is shown as 1:33.0 will do.
        let times = [80.0, 93.09, 93.11, 99.0, 99.2, 300.0];
        let stars = times.map(|time| targets.stars(time));
        assert_eq!(stars, [3, 3, 2, 2, 1, 1]);
        assert_eq!(targets.within_reach(10.0), (3, Some(93.0)));
        assert_eq!(targets.within_reach(95.0), (2, Some(99.0)));
        assert_eq!(targets.within_reach(120.0), (1, None));
    }

    #[test]
    fn longer_races_are_worth_more() {
        assert_eq!([12.0, 100.0, 124.0].map(worth), [50, 200, 250]);
    }
}
