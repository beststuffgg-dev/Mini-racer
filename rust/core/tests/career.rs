//! Drives through the career: whether parts do what they say, and whether the
//! events can be won.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use racer_core::car_shape::Cabin;
use racer_core::career::{Entry, opponent};
use racer_core::driver::Driver;
use racer_core::field::{Field, grid_place};
use racer_core::figures::matched;
use racer_core::garage::Model;
use racer_core::glam::Vec3;
use racer_core::parts::{Fitted, Slot};
use racer_core::scenery::Scenery;
use racer_core::stars;
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::{Car, CarSpec, Controls, DT};

/// A careful driver, so that a part shows and not luck.
const SKILL: f32 = 0.6;

/// A road and what stands beside it. Every car drives on the same few.
fn place(event: Event) -> Arc<(Track, Scenery)> {
    type Places = Mutex<Vec<(Event, Arc<(Track, Scenery)>)>>;
    static KNOWN: Places = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap();
    if let Some((_, place)) = known.iter().find(|(other, _)| *other == event) {
        return place.clone();
    }
    let track = Track::of(event);
    let scenery = Scenery::generate(&track);
    let place = Arc::new((track, scenery));
    known.push((event, place.clone()));
    place
}

/// Runs the jobs side by side, one for each core, and keeps their order.
fn side_by_side<T: Sync, R: Send>(jobs: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let crew = || {
        let mut done = Vec::new();
        while let Some((i, job)) =
            Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| jobs.get(i).map(|job| (i, job)))
        {
            done.push((i, work(job)));
        }
        done
    };
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut all: Vec<(usize, R)> = std::thread::scope(|scope| {
        let teams: Vec<_> = (0..cores).map(|_| scope.spawn(crew)).collect();
        let join = |team: std::thread::ScopedJoinHandle<_>| team.join().unwrap();
        teams.into_iter().flat_map(join).collect()
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, result)| result).collect()
}

/// Seconds that a computer driver takes, over one lap or a whole stage.
fn drive(event: Event, spec: CarSpec, skill: f32) -> f32 {
    let place = place(event);
    let (track, scenery) = &*place;
    let driver = Driver { skill, lane: 0.0 };
    let mut car = Car::on_road(spec, track, track.start);
    let goal = track.lap().map_or(track.finish, |lap| track.start + lap);
    let (mut progress, mut time, mut still) = (track.start, 0.0, 0.0);
    while progress < goal {
        let controls = driver.drive(&car, track);
        car.step(&controls, track, scenery, &mut Vec::new());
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
            car = Car::on_road(car.spec.clone(), track, progress);
            still = 0.0;
        }
        assert!(time < 400.0, "{event:?}: stuck at {progress} m");
    }
    time
}

fn on(course: Course, seed: u32, season: Season) -> Event {
    Event::new(course, seed, season)
}

/// A straight and nearly level road to try a car on.
struct Strip(Arc<(Track, Scenery)>);

impl Strip {
    fn new() -> Strip {
        Strip(place(on(Course::Drag, 4, Season::Summer)))
    }

    /// Drives for some seconds from a rolling start.
    fn run(&self, spec: &CarSpec, speed: f32, seconds: f32, controls: Controls) -> Car {
        let (track, empty) = &*self.0;
        let mut car = Car::on_road(spec.clone(), track, track.start);
        let ahead = car.forward();
        car.vel = ahead * speed;
        for wheel in &mut car.wheels {
            wheel.spin = speed / spec.wheel_radius;
        }
        for _ in 0..(seconds / DT) as usize {
            car.step(&controls, track, empty, &mut Vec::new());
            // Goes back some way before the road ends.
            if (track.locate(car.pos.x, car.pos.z)).is_some_and(|(s, _)| s > 330.0) {
                car.pos = track.at(track.start).pos + Vec3::Y * spec.com_height;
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
        (Slot::Gearbox, 1) => -strip.run(spec, 10.0, 5.0, flat_out).speed(),
        (Slot::Gearbox, _) => -strip.run(spec, 50.0, 25.0, flat_out).speed(),
        (Slot::Differential, _) => {
            // Out of slow and quick corners, tight and wide ones.
            // The more a car grips, the sooner it would leave the road.
            let out = |(speed, steer): (f32, f32)| {
                let controls = Controls {
                    steer: steer * (1.6 / spec.grip).min(1.0).powi(2),
                    ..flat_out
                };
                -strip.run(spec, speed, 1.0, controls).speed()
            };
            [(9.0, 0.25), (9.0, 0.5), (14.0, 0.25), (14.0, 0.4)]
                .map(out)
                .iter()
                .sum()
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
            let (_, aside) = strip.0.0.locate(car.pos.x, car.pos.z).unwrap();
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
    // Parts that are measured in the same way share the car as it comes.
    let alike = |slot: Slot, part: usize| match (slot, part) {
        (Slot::Tyres, 4) | (Slot::Suspension, 2) => (Slot::Tyres, 4),
        (Slot::Tyres, 3 | 5 | 6) | (Slot::Gearbox, _) => (slot, part),
        (Slot::Differential | Slot::Brakes | Slot::Aero, _) => (slot, 1),
        _ => (Slot::Engine, 1),
    };
    let parts: Vec<(Slot, usize)> = Slot::ALL
        .into_iter()
        .flat_map(|slot| (1..slot.parts().len()).map(move |part| (slot, part)))
        .collect();
    let models: Vec<Model> = Model::all().collect();
    let found = side_by_side(&models, |car| {
        let mut plain: Vec<((Slot, usize), f32)> = Vec::new();
        let mut useless = Vec::new();
        for (slot, part) in &parts {
            let kind = alike(*slot, *part);
            let known = plain.iter().find(|(other, _)| *other == kind);
            let before = known.map(|(_, before)| *before).unwrap_or_else(|| {
                let before = drill(kind.0, kind.1, &car.spec());
                plain.push((kind, before));
                before
            });
            let with = Fitted::default().with(*slot, *part).apply(car.spec());
            let after = drill(*slot, *part, &with);
            let name = slot.parts()[*part].name;
            println!("{car:?} {slot:?} {name}: {before:.2} to {after:.2}");
            // Single-seaters hardly lean, so that a differential has little to
            // do on them. It must not hurt.
            let single = car.shape().style.cabin == Cabin::Single;
            let least = if single && *slot == Slot::Differential {
                -0.01
            } else {
                0.01
            };
            if after > before - least {
                useless.push((*car, *slot, name, after - before));
            }
        }
        useless
    });
    let useless: Vec<_> = found.into_iter().flatten().collect();
    assert!(useless.is_empty(), "{useless:?}");
}

#[test]
fn star_times_fit_their_events() {
    let entries: Vec<Entry> = Entry::all().collect();
    let times = side_by_side(&entries, |entry| {
        let spec = matched(&Model::RALLY_HATCH.spec(), entry.rating());
        let place = place(entry.event());
        stars::pace(&place.0, &place.1, spec).1
    });
    let mut off = false;
    for (entry, time) in entries.iter().zip(times) {
        let par = entry.par();
        println!("{:?}: {time:.1} s, par {par}", entry.event());
        off |= (time / par - 1.0).abs() > 0.02;
    }
    assert!(!off);
}

#[test]
fn every_car_can_set_a_pace_on_random_roads() {
    let models: Vec<Model> = Model::all().collect();
    let slow = side_by_side(&models, |model| {
        let i = model.index();
        let course = Course::ALL[i % Course::ALL.len()];
        let season = Season::ALL[i / 5 % Season::ALL.len()];
        let track = Track::of(on(course, 30 + i as u32, season));
        let scenery = Scenery::generate(&track);
        let (ghost, time) = stars::pace(&track, &scenery, model.spec());
        println!("{model:?} {course:?} {season:?}: {time:.1} s");
        let sensible = if course == Course::Drag {
            8.0..25.0
        } else {
            60.0..260.0
        };
        (!sensible.contains(&time) || ghost.is_empty()).then_some((*model, time))
    });
    let slow: Vec<_> = slow.into_iter().flatten().collect();
    assert!(slow.is_empty(), "{slow:?}");
}

/// The place that a computer driver comes in at when it takes the player's
/// part in a race.
fn race(entry: Entry, spec: &CarSpec, skill: f32) -> usize {
    let track = Track::of(entry.event());
    let scenery = Scenery::generate(&track);
    let tune = |model| opponent(model, Some(entry), spec);
    let mut field = Field::line_up(&track, Model::RALLY_HATCH, tune, entry.nerve());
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
    fitted.apply(Model::RALLY_HATCH.spec())
}

#[test]
fn a_good_driver_can_work_up_through_the_career() {
    // The last three are the tries of a good driver: cars touch, so that no
    // race goes like the one before.
    let tests: Vec<(Entry, f32)> = Entry::all()
        .filter(|entry| entry.event().course.rivals() > 1)
        .flat_map(|entry| [0.6, 0.66, 0.71, 0.73, 0.75].map(|skill| (entry, skill)))
        .collect();
    let places = side_by_side(&tests, |(entry, skill)| {
        race(*entry, &prepared(*entry), *skill)
    });
    let mut hopeless = Vec::new();
    for (tests, places) in tests.chunks(5).zip(places.chunks(5)) {
        let entry = tests[0].0;
        let Event { course, season, .. } = entry.event();
        println!(
            "{course:?} {season:?} {}: places {places:?}",
            entry.is_second()
        );
        assert_ne!(places[0], 1, "too easy: {entry:?}");
        if places[2..]
            .iter()
            .all(|place| *place > entry.place_needed())
        {
            hopeless.push((entry, places.to_vec()));
        }
    }
    assert!(hopeless.is_empty(), "{hopeless:?}");
}
