//! Every car there is: that it can be driven, and that no two are alike.

use racer_core::car_model;
use racer_core::driver::Driver;
use racer_core::figures::{Figures, matched};
use racer_core::garage::Model;
use racer_core::roster::Class;
use racer_core::scenery::Scenery;
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::{Car, DT};
use racer_core::wheel;

/// Seconds that a car needs for a lap, and how often it had to be put back.
fn lap(model: Model, track: &Track, scenery: &Scenery) -> (f32, usize) {
    let mut car = Car::on_road(model.spec(), track, track.start);
    let driver = Driver {
        skill: 0.6,
        lane: 0.0,
    };
    let (mut progress, mut time, mut still, mut stuck) = (track.start, 0.0, 0.0, 0);
    let end = track.start + track.lap().unwrap();
    while progress < end {
        let controls = driver.drive(&car, track);
        car.step(&controls, track, scenery, &mut Vec::new());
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
            car.place(track, progress);
            (still, stuck) = (0.0, stuck + 1);
        }
        assert!(time < 300.0, "{model:?} is stuck at {progress} m");
    }
    (time, stuck)
}

#[test]
fn every_car_gets_round() {
    let places = [(Course::Circuit, 4), (Course::Offroad, 2)].map(|(course, seed)| {
        let track = Track::of(Event::new(course, seed, Season::Summer));
        let scenery = Scenery::generate(&track);
        (track, scenery)
    });
    let models: Vec<Model> = Model::all().collect();
    let mut failed = Vec::new();
    std::thread::scope(|scope| {
        let teams: Vec<_> = models
            .chunks(models.len().div_ceil(4))
            .map(|team| {
                let places = &places;
                scope.spawn(move || {
                    team.iter()
                        .map(|model| {
                            let laps = [0, 1].map(|i| lap(*model, &places[i].0, &places[i].1));
                            (*model, laps)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for (model, [road, dirt]) in teams.into_iter().flat_map(|team| team.join().unwrap()) {
            let rating = Figures::of(&model.spec()).rating();
            println!(
                "{:16} rated {rating:3.0}: circuit {:4.1} s, off-road {:4.1} s, put back {} {}",
                model.name(),
                road.0,
                dirt.0,
                road.1,
                dirt.1
            );
            if road.1 + dirt.1 > 0 {
                failed.push(model);
            }
        }
    });
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn every_car_is_its_own() {
    for class in Class::ALL {
        assert!(Model::of_class(class).count() >= 10, "{}", class.name());
    }
    let models: Vec<Model> = Model::all().collect();
    for (i, a) in models.iter().enumerate() {
        for b in &models[i + 1..] {
            assert!(a.id() != b.id() && a.name() != b.name(), "{a:?}");
            let (one, other) = (a.shape(), b.shape());
            // Single-seaters are told apart by their colours and wheels.
            let sizes = |s: &racer_core::car_shape::BodyShape| {
                [
                    s.rear - s.front,
                    s.half_width,
                    s.roof_height,
                    s.roof_rear,
                    s.tread,
                ]
            };
            let same = sizes(&one)
                .iter()
                .zip(sizes(&other))
                .all(|(x, y)| (x - y).abs() < 0.012);
            assert!(!same || one.paint != other.paint, "{a:?} looks like {b:?}");
        }
    }
}

#[test]
fn cars_keep_to_their_limits() {
    let mut heavy = Vec::new();
    for model in Model::all() {
        let shape = model.shape();
        let meshes: Vec<_> = car_model::body(&shape)
            .into_iter()
            .flat_map(|part| part.surfaces)
            .chain(wheel::wheel(&shape))
            .collect();
        let count: usize = meshes.iter().map(|(_, mesh)| mesh.triangles()).sum();
        if count >= 5000 {
            heavy.push((model, count));
        }
        for (kind, mesh) in &meshes {
            let fine = mesh
                .positions
                .iter()
                .chain(&mesh.normals)
                .all(|p| p.is_finite());
            assert!(fine, "{model:?} {kind:?}");
        }
        let spec = model.spec();
        assert!((500.0..3600.0).contains(&spec.mass), "{model:?}");
        assert!(spec.redline < 8001.0, "{model:?}: torque ends at 8000");
        assert!((900..60_000).contains(&model.price()), "{model:?}");
        for wanted in [285.0, 350.0] {
            let rating = Figures::of(&matched(&spec, wanted)).rating();
            assert!((rating - wanted).abs() < 3.0, "{model:?}: {rating}");
        }
    }
    assert!(heavy.is_empty(), "too many triangles: {heavy:?}");
}
