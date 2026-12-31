use racer_core::driver::Driver;
use racer_core::scenery::Scenery;
use racer_core::track::Track;
use racer_core::vehicle::{Car, CarSpec, Controls, DT, Impact};

struct Run {
    time: f32,
    finished: bool,
    impacts: usize,
    top_speed: f32,
    air_time: f32,
    furthest_off: f32,
}

fn bot_run(seed: u32, skill: f32) -> Run {
    let track = Track::generate(seed);
    let scenery = Scenery::generate(&track);
    let mut car = Car::on_road(CarSpec::rally_hatch(), &track, track.start);
    let driver = Driver { skill };
    let mut impacts = Vec::new();
    let mut run = Run {
        time: 0.0,
        finished: false,
        impacts: 0,
        top_speed: 0.0,
        air_time: 0.0,
        furthest_off: 0.0,
    };
    while run.time < 400.0 {
        let controls = driver.drive(&car, &track);
        car.step(&controls, &track, &scenery, &mut impacts);
        run.time += DT;
        run.top_speed = run.top_speed.max(car.speed());
        if car.wheels.iter().all(|w| !w.grounded) {
            run.air_time += DT;
        }
        let Some((s, side)) = track.locate(car.pos.x, car.pos.z) else {
            break;
        };
        run.furthest_off = run.furthest_off.max(side.abs());
        if s >= track.finish {
            run.finished = true;
            break;
        }
    }
    run.impacts = impacts.len();
    run
}

#[test]
fn bot_finishes_stages_cleanly() {
    let threads: Vec<_> = (1..=12)
        .map(|seed| std::thread::spawn(move || (seed, bot_run(seed, 0.62))))
        .collect();
    for thread in threads {
        let (seed, run) = thread.join().unwrap();
        println!(
            "seed {seed}: {:.1}s finished={} hits={} top={:.0}km/h air={:.1}s off={:.1}m",
            run.time,
            run.finished,
            run.impacts,
            run.top_speed * 3.6,
            run.air_time,
            run.furthest_off
        );
        assert!(run.finished, "seed {seed} did not finish");
    }
}

fn flat_out(seconds: f32, controls: impl Fn(f32, &Car) -> Controls) -> (Car, Track) {
    let track = Track::generate(3);
    let scenery = Scenery::generate(&track);
    let mut car = Car::on_road(CarSpec::rally_hatch(), &track, track.start);
    for i in 0..(seconds / DT) as usize {
        let c = controls(i as f32 * DT, &car);
        car.step(&c, &track, &scenery, &mut Vec::new());
    }
    (car, track)
}

#[test]
fn parked_car_settles_and_stays_put() {
    let (car, track) = flat_out(5.0, |_, _| Controls::default());
    let start = track.at(track.start).pos;
    let ride = car.pos.y - track.height(car.pos.x, car.pos.z);
    assert!(
        (ride - car.spec.com_height).abs() < 0.05,
        "ride height {ride}"
    );
    assert!(
        car.pos.distance(start) < 1.2,
        "moved {}",
        car.pos.distance(start)
    );
    assert!(car.up().y > 0.95);
}

#[test]
fn launches_and_brakes_like_a_rally_car() {
    let mut speed_at_4 = 0.0;
    let (car, _) = flat_out(4.0, |_, _| Controls {
        throttle: 1.0,
        ..Default::default()
    });
    speed_at_4 += car.speed();
    println!(
        "speed after 4 s: {:.0} km/h, gear {}",
        speed_at_4 * 3.6,
        car.gear
    );
    assert!((18.0..34.0).contains(&speed_at_4));

    let (car, _) = flat_out(6.5, |t, _| Controls {
        throttle: if t < 3.0 { 1.0 } else { 0.0 },
        brake: if (3.0..6.0).contains(&t) { 1.0 } else { 0.0 },
        ..Default::default()
    });
    println!("speed after braking: {:.1} m/s", car.speed());
    assert!(car.speed().abs() < 6.0);
}

#[test]
fn steering_turns_the_right_way() {
    let turn = |steer: f32| {
        let (car, _) = flat_out(2.2, |t, _| Controls {
            throttle: 0.6,
            steer: if t > 1.2 { steer } else { 0.0 },
            ..Default::default()
        });
        car.ang.y
    };
    assert!(turn(1.0) < -0.2, "right {}", turn(1.0));
    assert!(turn(-1.0) > 0.2, "left {}", turn(-1.0));
}

#[test]
fn handbrake_swings_the_tail() {
    let slide = |handbrake: bool| {
        let (car, _) = flat_out(3.3, |t, _| Controls {
            throttle: if t < 2.4 { 1.0 } else { 0.3 },
            steer: if t > 2.4 { 1.0 } else { 0.0 },
            handbrake: handbrake && t > 2.5,
            ..Default::default()
        });
        let side = car.vel.dot(car.rot * racer_core::glam::Vec3::X);
        side.atan2(car.speed()).abs().to_degrees()
    };
    let (without, with) = (slide(false), slide(true));
    println!("slide angle: {without:.0} without handbrake, {with:.0} with");
    assert!(with > without + 8.0 && with < 100.0);
}

/// Leaves the road flat out from many places. However hard the hit, a tree
/// must not throw the car into the air.
#[test]
fn crashes_stay_on_the_ground() {
    let mut hard_hits = 0;
    for seed in 1..=4 {
        let track = Track::generate(seed);
        let scenery = Scenery::generate(&track);
        for start in 1..12 {
            let mut car = Car::on_road(CarSpec::rally_hatch(), &track, start as f32 * 235.0);
            let flat_out = Controls {
                throttle: 1.0,
                ..Default::default()
            };
            let mut since_hit = None;
            for _ in 0..(12.0 / DT) as usize {
                let mut impacts = Vec::new();
                car.step(&flat_out, &track, &scenery, &mut impacts);
                let hit =
                    |i: &Impact| i.sign.is_none() && i.speed > 12.0 && i.local_push.y.abs() < 0.5;
                if since_hit.is_none() && impacts.iter().any(hit) {
                    since_hit = Some(0.0);
                    hard_hits += 1;
                }
                if let Some(time) = &mut since_hit {
                    *time += DT;
                    let height = car.pos.y - track.height(car.pos.x, car.pos.z);
                    assert!(
                        height < 2.5,
                        "seed {seed} from {start}: {height:.1} m up, {time:.2} s after the hit"
                    );
                    if *time > 2.0 {
                        break;
                    }
                }
            }
        }
    }
    assert!(hard_hits > 10, "only {hard_hits} hard hits");
}
