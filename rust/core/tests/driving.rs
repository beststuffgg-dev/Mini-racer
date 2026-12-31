use racer_core::driver::Driver;
use racer_core::garage::Model;
use racer_core::scenery::{ObstacleKind, Scenery, Shrub};
use racer_core::track::{Season, Track};
use racer_core::vehicle::{Car, CarSpec, Controls, DT, Impact};

struct Run {
    time: f32,
    finished: bool,
    impacts: usize,
    top_speed: f32,
    air_time: f32,
    furthest_off: f32,
}

fn bot_run(model: Model, seed: u32, season: Season, skill: f32) -> Run {
    let track = Track::generate(seed, season);
    let scenery = Scenery::generate(&track);
    let mut car = Car::on_road(model.spec(), &track, track.start);
    let driver = Driver { skill, lane: 0.0 };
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

fn bot_finishes_every_stage(model: Model) {
    let threads: Vec<_> = (1..=12)
        .flat_map(|seed| Season::ALL.map(|season| (seed, season)))
        .map(|(seed, season)| {
            std::thread::spawn(move || (seed, season, bot_run(model, seed, season, 0.56)))
        })
        .collect();
    for thread in threads {
        let (seed, season, run) = thread.join().unwrap();
        println!(
            "seed {seed} {season:?}: {:.1}s finished={} hits={} top={:.0}km/h air={:.1}s off={:.1}m",
            run.time,
            run.finished,
            run.impacts,
            run.top_speed * 3.6,
            run.air_time,
            run.furthest_off
        );
        assert!(run.finished, "seed {seed} {season:?} did not finish");
    }
}

#[test]
fn bot_finishes_stages_in_the_hatchback() {
    bot_finishes_every_stage(Model::RALLY_HATCH);
}

#[test]
fn bot_finishes_stages_in_the_muscle_car() {
    bot_finishes_every_stage(Model::from_id("muscle").unwrap());
}

fn flat_out(seconds: f32, controls: impl Fn(f32, &Car) -> Controls) -> (Car, Track) {
    let track = Track::generate(3, Season::Summer);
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
        let track = Track::generate(seed, Season::Summer);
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
                let hit = |i: &Impact| {
                    i.struck == ObstacleKind::Solid && i.speed > 12.0 && i.local_push.y.abs() < 0.5
                };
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

/// Hardest sideways pull, in g, while turning fully from about 60 km/h.
fn cornering(throttle: f32) -> f32 {
    let (mut sum, mut count) = (0.0, 0);
    for seed in 1..=6 {
        let track = Track::generate(seed, Season::Summer);
        let scenery = Scenery::generate(&track);
        let mut car = Car::on_road(CarSpec::rally_hatch(), &track, track.start);
        for i in 0..(3.4 / DT) as usize {
            let turning = i as f32 * DT > 2.2;
            let controls = Controls {
                steer: f32::from(u8::from(turning)),
                throttle: if turning { throttle } else { 0.75 },
                ..Default::default()
            };
            let before = car.vel;
            car.step(&controls, &track, &scenery, &mut Vec::new());
            let ground = track.ground(car.pos.x, car.pos.z);
            // On grass or against a tree says nothing about cornering.
            if ground.distance > ground.half_width - 1.0 {
                if turning {
                    break;
                }
                continue;
            }
            if i as f32 * DT > 2.45 {
                let across = car
                    .vel
                    .with_y(0.0)
                    .normalize()
                    .cross(racer_core::glam::Vec3::Y);
                sum += (car.vel - before).dot(across) / DT / 9.81;
                count += 1;
            }
        }
    }
    assert!(count > 60, "only {count} steps on the road");
    sum / count as f32
}

#[test]
fn corners_hard_even_on_full_throttle() {
    let (power, coasting) = (cornering(1.0), cornering(0.2));
    println!("cornering: {power:.2} g on full throttle, {coasting:.2} g easing off");
    assert!(power > 1.05, "{power:.2} g on full throttle");
    assert!(coasting > 1.0, "{coasting:.2} g easing off");
}

/// Seconds from full lock to turning at 25 degrees a second, at 70 km/h.
#[test]
fn turns_in_quickly() {
    let track = Track::generate(3, Season::Summer);
    let scenery = Scenery::generate(&track);
    let mut car = Car::on_road(CarSpec::rally_hatch(), &track, track.start);
    let mut waited = None;
    for _ in 0..(6.0 / DT) as usize {
        if car.speed() > 70.0 / 3.6 && waited.is_none() {
            waited = Some(0.0);
        }
        let controls = Controls {
            throttle: 1.0,
            steer: f32::from(u8::from(waited.is_some())),
            ..Default::default()
        };
        car.step(&controls, &track, &scenery, &mut Vec::new());
        if let Some(time) = &mut waited {
            *time += DT;
            if car.ang.y.abs() > 25f32.to_radians() {
                break;
            }
        }
    }
    let waited = waited.expect("reaches 70 km/h");
    println!("turn-in: {waited:.2} s");
    assert!(waited < 0.2, "{waited:.2} s");
}

/// One knock hardly matters, a big crash hurts, and several kill the engine.
#[test]
fn damage_builds_up_until_the_engine_stops() {
    let track = Track::generate(1, Season::Summer);
    let scenery = Scenery::generate(&track);
    let mut car = Car::on_road(CarSpec::rally_hatch(), &track, track.start);
    let nose = racer_core::glam::Vec3::new(0.5, 0.0, -2.0);
    car.damage.add(nose, 20.0 / 3.6, &car.spec);
    assert!(car.damage.engine < 0.02, "{}", car.damage.engine);
    car.damage.add(nose, 60.0 / 3.6, &car.spec);
    assert!(
        (0.05..0.2).contains(&car.damage.engine),
        "{}",
        car.damage.engine
    );
    assert!(car.damage.wheels[1] > car.damage.wheels[0]);
    assert!(car.damage.wheels[3] < 0.02);
    for _ in 0..3 {
        car.damage.add(nose, 120.0 / 3.6, &car.spec);
    }
    assert!(car.damage.engine_dead());
    let flat_out = Controls {
        throttle: 1.0,
        ..Default::default()
    };
    for _ in 0..(4.0 / DT) as usize {
        car.step(&flat_out, &track, &scenery, &mut Vec::new());
    }
    assert!(
        car.speed().abs() < 3.0,
        "still drives at {} m/s",
        car.speed()
    );
}

/// Power alone swings the muscle car's tail out, but not the hatchback's, and
/// letting go of everything calms it again.
#[test]
fn muscle_car_slides_on_the_throttle() {
    let slides = |model: Model| {
        let track = Track::generate(3, Season::Summer);
        // Trees beside the road would spin the car as well.
        let scenery = Scenery::generate(&track).without_obstacles();
        let mut car = Car::on_road(model.spec(), &track, track.start);
        let (mut most, mut after) = (0.0f32, 0.0);
        for i in 0..(5.0 / DT) as usize {
            let t = i as f32 * DT;
            let controls = Controls {
                throttle: f32::from(u8::from(t < 3.3)),
                steer: if (2.2..3.3).contains(&t) { 1.0 } else { 0.0 },
                ..Default::default()
            };
            car.step(&controls, &track, &scenery, &mut Vec::new());
            let side = car.vel.dot(car.rot * racer_core::glam::Vec3::X);
            after = side.atan2(car.speed().max(0.1)).abs().to_degrees();
            most = most.max(after);
        }
        (most, after)
    };
    let (hatch, muscle) = (
        slides(Model::RALLY_HATCH),
        slides(Model::from_id("muscle").unwrap()),
    );
    println!("slide on power, then after: hatchback {hatch:.0?}, muscle car {muscle:.0?}");
    assert!(muscle.0 > hatch.0 + 4.0);
    assert!(muscle.0 < 60.0 && muscle.1 < 20.0);
}

/// Fast tyres float on standing water; slow ones cut through it.
#[test]
fn puddles_are_worst_at_speed() {
    use racer_core::ground::{PUDDLE, WET_TARMAC};
    assert_eq!(PUDDLE.at_speed(10.0).grip, PUDDLE.grip);
    assert!(PUDDLE.at_speed(35.0).grip < PUDDLE.grip * 0.6);
    assert_eq!(WET_TARMAC.at_speed(35.0).grip, WET_TARMAC.grip);
}

/// A bush slows the car a little, once, and does no damage.
#[test]
fn bushes_are_flattened_not_crashed_into() {
    let track = Track::generate(1, Season::Summer);
    let scenery = Scenery::generate(&track);
    let mut hits = 0;
    for (index, (_, plant)) in scenery
        .shrubs
        .iter()
        .enumerate()
        .filter(|(_, (kind, _))| *kind == Shrub::Bush)
        .take(20)
    {
        let mut car = Car::on_road(Model::RALLY_HATCH.spec(), &track, track.start);
        // Coming at it from in front.
        car.pos = plant.pos - car.forward() * 3.2 + racer_core::glam::Vec3::Y * 0.6;
        car.vel = car.forward() * 15.0;
        let mut impacts = Vec::new();
        for _ in 0..(0.3 / DT) as usize {
            car.step(&Controls::default(), &track, &scenery, &mut impacts);
        }
        let bush = ObstacleKind::Bush(index);
        let count = impacts.iter().filter(|i| i.struck == bush).count();
        assert!(count <= 1, "flattened {count} times");
        hits += count;
        if impacts.iter().all(|i| i.struck != ObstacleKind::Solid) {
            assert_eq!(car.damage.engine, 0.0);
            // Eight percent for each bush in its way, and some for the ground.
            let least = 15.0 * 0.92f32.powi(impacts.len() as i32) - 3.0;
            assert!(car.vel.length() > least, "{} m/s", car.vel.length());
        }
    }
    assert!(hits > 10, "{hits} bushes flattened");
}
