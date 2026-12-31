//! Drives through the career: whether parts do what they say, and whether the
//! events can be won.

use racer_core::career::{Entry, PARS, opponent};
use racer_core::driver::Driver;
use racer_core::field::{Field, grid_place};
use racer_core::figures::matched;
use racer_core::garage::Model;
use racer_core::glam::Vec3;
use racer_core::parts::{Fitted, Slot};
use racer_core::scenery::Scenery;
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::{Car, CarSpec, Controls, DT};

/// A careful driver, so that a part shows and not luck.
const SKILL: f32 = 0.6;

/// Seconds that a computer driver takes, over one lap or a whole stage.
fn drive(event: Event, spec: CarSpec, skill: f32) -> f32 {
    let track = Track::of(event);
    let scenery = Scenery::generate(&track);
    let driver = Driver { skill, lane: 0.0 };
    let mut car = Car::on_road(spec, &track, track.start);
    let goal = track.lap().map_or(track.finish, |lap| track.start + lap);
    let (mut progress, mut time, mut still) = (track.start, 0.0, 0.0);
    while progress < goal {
        let controls = driver.drive(&car, &track);
        car.step(&controls, &track, &scenery, &mut Vec::new());
        time += DT;
        let (s, _) = track.locate(car.pos.x, car.pos.z).expect("on the road");
        progress = track.carry_on(progress, s);
        // Put back on the road, as in the game.
        still = if car.speed().abs() < 1.0 {
            still + DT
        } else {
            0.0
        };
        if still > 3.0 {
            car = Car::on_road(car.spec.clone(), &track, progress);
            still = 0.0;
        }
        assert!(time < 400.0, "{event:?}: stuck at {progress} m");
    }
    time
}

fn on(course: Course, seed: u32, season: Season) -> Event {
    Event {
        course,
        seed,
        season,
    }
}

/// A straight and nearly level road to try a car on.
struct Strip {
    track: Track,
    empty: Scenery,
}

impl Strip {
    fn new() -> Strip {
        let track = Track::of(on(Course::Drag, 4, Season::Summer));
        let empty = Scenery::generate(&track);
        Strip { track, empty }
    }

    /// Drives for some seconds from a rolling start.
    fn run(&self, spec: &CarSpec, speed: f32, seconds: f32, controls: Controls) -> Car {
        let mut car = Car::on_road(spec.clone(), &self.track, self.track.start);
        let ahead = car.forward();
        car.vel = ahead * speed;
        for wheel in &mut car.wheels {
            wheel.spin = speed / spec.wheel_radius;
        }
        for _ in 0..(seconds / DT) as usize {
            car.step(&controls, &self.track, &self.empty, &mut Vec::new());
            // Goes back some way before the road ends.
            if (self.track.locate(car.pos.x, car.pos.z)).is_some_and(|(s, _)| s > 330.0) {
                car.pos = self.track.at(self.track.start).pos + Vec3::Y * spec.com_height;
            }
        }
        car
    }
}

/// What a part should change, as a number that is better when lower.
fn drill(slot: Slot, part: usize, spec: &CarSpec) -> f32 {
    use Course::{Circuit, Offroad, Stage};
    use Season::{Spring, Summer, Winter};
    let laps = |course, seeds: [u32; 2], season| {
        let time = |seed| drive(on(course, seed, season), spec.clone(), SKILL);
        seeds.map(time).iter().sum()
    };
    let flat_out = Controls {
        throttle: 1.0,
        ..Controls::default()
    };
    let strip = Strip::new();
    match (slot, part) {
        (Slot::Gearbox, 1) => -strip.run(spec, 0.0, 3.0, flat_out).speed(),
        (Slot::Gearbox, _) => -strip.run(spec, 50.0, 25.0, flat_out).speed(),
        (Slot::Differential, _) => {
            let out = Controls {
                steer: 0.5,
                ..flat_out
            };
            -strip.run(spec, 9.0, 1.0, out).speed()
        }
        (Slot::Brakes, _) => {
            let stop = Controls {
                brake: 1.0,
                ..Controls::default()
            };
            strip.run(spec, 40.0, 1.0, stop).speed()
        }
        (Slot::Aero, _) => {
            let turn = Controls {
                steer: 1.0,
                ..Controls::default()
            };
            let car = strip.run(spec, 45.0, 0.6, turn);
            let (_, aside) = strip.track.locate(car.pos.x, car.pos.z).unwrap();
            -aside.abs()
        }
        (Slot::Tyres, 3) => laps(Stage, [4, 5], Summer),
        (Slot::Tyres, 4) | (Slot::Suspension, 2) => laps(Offroad, [2, 6], Spring),
        (Slot::Tyres, 5) => laps(Stage, [7, 3], Winter),
        (Slot::Tyres, 6) => laps(Circuit, [2, 5], Winter),
        _ => laps(Circuit, [4, 9], Summer),
    }
}

#[test]
fn every_part_does_what_it_says() {
    let mut tests = Vec::new();
    for car in Model::ALL {
        for slot in Slot::ALL {
            for part in 1..slot.parts().len() {
                tests.push(std::thread::spawn(move || {
                    let with = Fitted::default().with(slot, part).apply(car.spec());
                    let before = drill(slot, part, &car.spec());
                    (car, slot, part, before, drill(slot, part, &with))
                }));
            }
        }
    }
    let mut useless = Vec::new();
    for test in tests {
        let (car, slot, part, before, after) = test.join().unwrap();
        let name = slot.parts()[part].name;
        println!("{car:?} {slot:?} {name}: {before:.2} to {after:.2}");
        if after > before - 0.02 {
            useless.push((car, slot, name));
        }
    }
    assert!(useless.is_empty(), "{useless:?}");
}

#[test]
fn rally_times_fit_their_stages() {
    let mut off = false;
    for (entry, par) in Entry::all().take(4).zip(PARS) {
        let spec = matched(&Model::RallyHatch.spec(), entry.rating());
        let time = drive(entry.event(), spec, SKILL);
        println!("{:?}: {time:.1} s, par {par}", entry.event());
        off |= (time / par - 1.0).abs() > 0.03;
    }
    assert!(!off);
}

/// The place that a computer driver comes in at when it takes the player's
/// part in a race.
fn race(entry: Entry, spec: &CarSpec, skill: f32) -> usize {
    let track = Track::of(entry.event());
    let scenery = Scenery::generate(&track);
    let tune = |model| opponent(model, Some(entry), spec);
    let mut field = Field::line_up(&track, Model::RallyHatch, tune, entry.nerve());
    let (s, side) = grid_place(&track, field.rivals.len());
    let mut car = Car::on_road(spec.clone(), &track, s);
    car.move_aside(&track, side);
    let driver = Driver { skill, lane: 1.0 };
    let (mut progress, mut time, mut still) = (s, 0.0, 0.0);
    while progress < track.finish {
        let controls = driver.drive(&car, &track);
        car.step(&controls, &track, &scenery, &mut Vec::new());
        field.step(
            &mut car,
            progress,
            Some(time),
            &track,
            &scenery,
            &mut Vec::new(),
        );
        time += DT;
        if let Some((s, _)) = track.locate(car.pos.x, car.pos.z) {
            progress = track.carry_on(progress, s);
        }
        still = if car.speed().abs() < 1.5 {
            still + DT
        } else {
            0.0
        };
        if still > 3.0 {
            car.place(&track, progress);
            still = 0.0;
        }
        assert!(time < 600.0, "{entry:?}: stuck at {progress} m");
    }
    field.place(progress)
}

/// The first car, as it comes for the first event, and with the parts that a
/// player can pay for by then and would choose for the road.
fn prepared(entry: Entry) -> CarSpec {
    let Event { course, season, .. } = entry.event();
    let tyres = match (course, season) {
        (Course::Circuit, Season::Winter) => 6,
        (Course::Offroad, Season::Winter) => 5,
        (Course::Offroad, _) => 4,
        (Course::Circuit | Course::Street, _) => 1,
        _ => 0,
    };
    let fitted = match entry.step() {
        0 => Fitted::default(),
        1 => Fitted::default().with(Slot::Tyres, tyres),
        _ => Fitted::default()
            .with(Slot::Tyres, tyres)
            .with(Slot::Engine, 2)
            .with(Slot::Brakes, 1),
    };
    fitted.apply(Model::RallyHatch.spec())
}

#[test]
fn a_good_driver_can_work_up_through_the_career() {
    let tests: Vec<_> = Entry::all()
        .skip(4)
        .take(12)
        .flat_map(|entry| [0.6, 0.66, 0.72].map(|skill| (entry, skill)))
        .map(|(entry, skill)| {
            std::thread::spawn(move || (entry, skill, race(entry, &prepared(entry), skill)))
        })
        .collect();
    let mut hopeless = Vec::new();
    for test in tests {
        let (entry, skill, place) = test.join().unwrap();
        let Event { course, season, .. } = entry.event();
        println!("{course:?} {season:?}, skill {skill}: place {place}");
        if skill > 0.7 && place > entry.place_needed() {
            hopeless.push((entry, place));
        }
    }
    assert!(hopeless.is_empty(), "{hopeless:?}");
}
