use racer_core::drag::{Gearbox, Habits};
use racer_core::field::{Field, grid_place};
use racer_core::garage::Model;
use racer_core::scenery::Scenery;
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::{Car, Controls, DT};

/// A whole race with the player parked at the back.
fn race(course: Course, seed: u32, season: Season) -> (Vec<Option<f32>>, usize, f32) {
    let track = Track::of(Event {
        course,
        seed,
        season,
    });
    let scenery = Scenery::generate(&track);
    let mut field = Field::line_up(&track, Model::RALLY_HATCH, Model::spec, 1.0);
    let (s, _) = grid_place(&track, field.rivals.len());
    let mut player = Car::on_road(Model::RALLY_HATCH.spec(), &track, s - 8.0);
    player.move_aside(&track, 9.0);
    let (mut time, mut furthest) = (0.0, 0.0f32);
    let mut swaps = 0;
    let mut order: Vec<usize> = Vec::new();
    while time < 420.0 && field.rivals.iter().any(|r| r.finished.is_none()) {
        let still = Controls {
            handbrake: true,
            ..Controls::default()
        };
        player.step(&still, &track, &scenery, &mut Vec::new());
        field.step(
            &mut player,
            s,
            Some(time),
            &track,
            &scenery,
            &mut Vec::new(),
        );
        time += DT;
        let mut now: Vec<usize> = (0..field.rivals.len()).collect();
        now.sort_by(|a, b| {
            let progress = |i: &usize| field.rivals[*i].progress;
            progress(b).total_cmp(&progress(a))
        });
        swaps += usize::from(!order.is_empty() && now != order);
        order = now;
        for rival in &field.rivals {
            let side = track.locate(rival.car.pos.x, rival.car.pos.z);
            furthest = furthest.max(side.map_or(99.0, |(_, side)| side.abs()));
        }
    }
    let times = field.rivals.iter().map(|r| r.finished).collect();
    (times, swaps, furthest)
}

#[test]
fn rivals_finish_races_in_every_season() {
    let races: Vec<_> = [Course::Circuit, Course::Offroad, Course::Street]
        .into_iter()
        .flat_map(|course| (1..=4).map(move |seed| (course, seed)))
        .flat_map(|(course, seed)| Season::ALL.map(|season| (course, seed, season)))
        .map(|(course, seed, season)| {
            std::thread::spawn(move || (course, seed, season, race(course, seed, season)))
        })
        .collect();
    for thread in races {
        let (course, seed, season, (times, swaps, furthest)) = thread.join().unwrap();
        let shown: Vec<_> = times
            .iter()
            .map(|t| t.map_or(-1.0, |t| t.round()))
            .collect();
        println!("{course:?} {seed} {season:?}: {shown:?} s, {swaps} passes, {furthest:.0} m off");
        assert!(times.iter().all(Option::is_some));
    }
}

/// Seconds that a car takes for the quarter mile, driven like this.
fn sprint(model: Model, season: Season, habits: Habits) -> f32 {
    let track = Track::strip(3, season);
    let scenery = Scenery::generate(&track);
    let (s, side) = grid_place(&track, 1);
    let mut car = Car::on_road(model.spec(), &track, s);
    car.move_aside(&track, side);
    car.gearbox = Some(Gearbox::default());
    let mut time = -2.0;
    loop {
        let since = (time >= 0.0).then_some(time);
        let controls = habits.drive(&car, &track, side, since);
        car.step(&controls, &track, &scenery, &mut Vec::new());
        time += DT;
        let (s, off) = track.locate(car.pos.x, car.pos.z).unwrap();
        assert!((off - side).abs() < 1.0, "{off} m off after {time} s");
        if s >= track.finish || time > 60.0 {
            println!(
                "{model:?} {season:?} {habits:?}: {time:.2} s, {:.0} km/h",
                car.speed() * 3.6
            );
            return time;
        }
    }
}

#[test]
fn good_timing_wins_drag_races() {
    let models: Vec<Model> = Model::all().collect();
    let failed: Vec<String> = std::thread::scope(|scope| {
        let teams: Vec<_> = models
            .chunks(models.len().div_ceil(4))
            .map(|team| scope.spawn(|| team.iter().flat_map(|m| lucky_starts(*m)).collect()))
            .collect();
        let join = |team: std::thread::ScopedJoinHandle<Vec<String>>| team.join().unwrap();
        teams.into_iter().flat_map(join).collect()
    });
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Bad timing with which this car does no worse than with good timing.
fn lucky_starts(model: Model) -> Vec<String> {
    let mut failed = Vec::new();
    for season in [Season::Summer, Season::Winter] {
        let with = |launch: f32, shift: f32| {
            let habits = Habits {
                launch,
                shift,
                ..Habits::PERFECT
            };
            sprint(model, season, habits)
        };
        let best = with(0.6, 0.96);
        for (launch, shift) in [
            (0.15, 0.96),
            (0.4, 0.96),
            (0.8, 0.96),
            (1.0, 0.96),
            (0.6, 0.7),
            (0.6, 1.01),
        ] {
            let lost = with(launch, shift) - best;
            // On snow, a gentle start is no worse.
            let gentle = season == Season::Winter && launch == 0.4;
            if lost < if gentle { -0.05 } else { 0.03 } {
                failed.push(format!("{model:?} {season:?} {launch} {shift}: {lost:.3}"));
            }
        }
    }
    failed
}

#[test]
fn drag_races_are_close() {
    for seed in 1..=6 {
        let (times, _, furthest) = race(Course::Drag, seed, Season::ALL[seed as usize % 4]);
        println!("drag {seed}: {times:?}");
        assert!(times.len() == 1 && times[0].is_some());
        assert!(furthest < 5.0, "{furthest} m off");
    }
}

#[test]
fn cars_push_each_other_apart() {
    let track = Track::circuit(Course::Circuit, 1, Season::Summer);
    let mut front = Car::on_road(Model::RALLY_HATCH.spec(), &track, 60.0);
    let mut back = Car::on_road(Model::RALLY_HATCH.spec(), &track, 56.0);
    front.vel = front.forward() * 10.0;
    back.vel = back.forward() * 20.0;
    let before = front.vel + back.vel;
    let (closing, place, _) = back.collide(&mut front).unwrap();
    assert!((closing - 10.0).abs() < 0.5);
    assert!(place.z < -1.0, "hit at {place}");
    assert!(front.vel.length() > back.vel.length());
    assert!((front.vel + back.vel - before).length() < 0.01);
    assert!(front.pos.distance(back.pos) > 4.0);
}
