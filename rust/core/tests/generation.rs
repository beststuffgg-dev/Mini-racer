use std::collections::HashSet;

use racer_core::glam::Vec2;

use racer_core::city::HALF_STREET;
use racer_core::ground::Paving;
use racer_core::rock::Rock;
use racer_core::scenery::{Scenery, Shrub, Species};
use racer_core::track::{Course, Event, GENERATOR_VERSION, LAPS, ROAD_REACH, STEP, Season, Track};

/// Reduces a track to one number, so any change to it is noticed.
fn fingerprint(track: &Track) -> u64 {
    track.points.iter().fold(0xCBF2_9CE4_8422_2325, |hash, p| {
        [p.pos.x, p.pos.y, p.pos.z, p.half_width]
            .iter()
            .fold(hash, |h, v| {
                (h ^ (v * 100.0).round() as i64 as u64).wrapping_mul(0x100_0000_01B3)
            })
    })
}

#[test]
fn many_seeds_give_usable_stages() {
    let threads: Vec<_> = (0..4)
        .map(|part| {
            std::thread::spawn(move || {
                for seed in (part..1200).step_by(4) {
                    let track = Track::generate(seed, Season::Summer);
                    assert!((2700.0..3500.0).contains(&track.length()), "seed {seed}");
                    for pair in track.points.windows(2) {
                        let slope = (pair[1].pos.y - pair[0].pos.y).abs() / 2.0;
                        assert!(slope < 0.45, "seed {seed}: slope {slope}");
                    }
                    assert!(track.notes.len() > 12, "seed {seed}");
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|t| t.join().unwrap());
}

#[test]
fn ground_has_no_cliffs() {
    for (seed, season) in (1..6).flat_map(|s| Season::ALL.map(|season| (s, season))) {
        let track = Track::generate(seed, season);
        for i in (0..track.points.len()).step_by(3) {
            let p = track.points[i];
            let mut last = None;
            let mut side = -ROAD_REACH - 6.0;
            while side < ROAD_REACH + 6.0 {
                let at = p.pos + p.right() * side;
                let height = track.height(at.x, at.z);
                if let Some(last) = last {
                    let step: f32 = height - last;
                    assert!(
                        step.abs() < 0.5,
                        "seed {seed} s {} side {side}: {step}",
                        i * 2
                    );
                }
                last = Some(height);
                side += 0.25;
            }
        }
    }
}

#[test]
fn road_is_clear_of_trees() {
    for seed in 1..5 {
        let track = Track::generate(seed, Season::Summer);
        let scenery = Scenery::generate(&track);
        assert!(scenery.trees.len() > 1000, "{} trees", scenery.trees.len());
        println!(
            "seed {seed}: {} trees, {} grass, {} signs",
            scenery.trees.len(),
            scenery.grass.len(),
            scenery.signs.len()
        );
        for tree in &scenery.trees {
            let ground = track.ground(tree.plant.pos.x, tree.plant.pos.z);
            assert!(ground.distance > ground.half_width + 2.0);
        }
    }
}

#[test]
fn rocks_lie_beside_every_road() {
    for course in Course::ALL {
        for season in [Season::Summer, Season::Winter] {
            let track = Track::of(Event {
                course,
                season,
                seed: 3,
            });
            let scenery = Scenery::generate(&track);
            if track.city.is_some() {
                assert!(scenery.rocks.is_empty());
                continue;
            }
            let count = |kind| scenery.rocks.iter().filter(|r| r.0 == kind).count();
            let counts = Rock::ALL.map(count);
            println!("{course:?} {season:?}: {counts:?} in {} m", track.length());
            assert!(counts.iter().all(|c| *c > 8), "{course:?}: {counts:?}");
            assert!(scenery.rocks.len() < 6000);
            for (kind, _, plant) in &scenery.rocks {
                let ground = track.ground(plant.pos.x, plant.pos.z);
                let room = ground.distance - ground.half_width;
                let needed = if *kind == Rock::Stones { 0.0 } else { 2.0 };
                assert!(room > needed, "{kind:?} {room} m from the road");
            }
        }
    }
}

/// Fails when a seed stops giving the track it used to. If that is intended,
/// raise `GENERATOR_VERSION` and update the numbers.
#[test]
fn known_seeds_have_not_changed() {
    let prints: Vec<u64> = [1, 2, 3]
        .map(|s| fingerprint(&Track::generate(s, Season::Summer)))
        .into();
    assert_eq!(GENERATOR_VERSION, 2);
    assert_eq!(
        prints,
        [
            0x2cb0_e3b5_13e2_9313,
            0x0678_9152_7635_2162,
            0x6335_23f8_bf94_a53f
        ]
    );
}

#[test]
fn lakes_are_beside_the_road_and_level() {
    for seed in 1..60 {
        let track = Track::generate(seed, Season::Winter);
        let lake = track
            .lake
            .unwrap_or_else(|| panic!("seed {seed} has no lake"));
        let nearest = track
            .points
            .iter()
            .map(|p| lake.outside(p.pos.x, p.pos.z))
            .fold(f32::MAX, f32::min);
        assert!(
            (10.0..45.0).contains(&nearest),
            "seed {seed}: {nearest} m away"
        );
        for k in 0..200 {
            let angle = k as f32 * 0.7;
            let out = lake.shore(angle) * (k as f32 / 200.0) * 0.9;
            let at = lake.centre + racer_core::glam::Vec2::from_angle(angle) * out;
            assert!(
                (track.height(at.x, at.y) - lake.level).abs() < 0.01,
                "seed {seed}"
            );
        }
        // The banks must be climbable, not walls.
        for k in 0..64 {
            let angle = k as f32 * 0.1;
            let shore = lake.shore(angle);
            for step in 0..15 {
                let at = |r: f32| lake.centre + racer_core::glam::Vec2::from_angle(angle) * r;
                let (a, b) = (at(shore + step as f32), at(shore + step as f32 + 1.0));
                let climb = track.height(b.x, b.y) - track.height(a.x, a.y);
                assert!(climb.abs() < 1.6, "seed {seed}: bank climbs {climb} in 1 m");
            }
        }
    }
}

/// Puddles and leaves lie in patches: common enough to notice, with plenty of
/// clear road between them.
#[test]
fn wet_and_leafy_patches_leave_clear_road() {
    for season in Season::ALL {
        for seed in 1..=6 {
            let track = Track::generate(seed, season);
            let (mut covered, mut total) = (0.0, 0.0);
            for point in &track.points {
                for side in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                    let spot = point.pos + point.right() * side;
                    covered += track.ground(spot.x, spot.z).cover;
                    total += 1.0;
                }
            }
            let share = covered / total;
            println!("{season:?} seed {seed}: {:.0}% covered", share * 100.0);
            match season {
                Season::Spring | Season::Autumn => assert!((0.05..0.45).contains(&share)),
                Season::Summer | Season::Winter => assert_eq!(share, 0.0),
            }
        }
    }
}

/// Every surface and every plant turns up, and nothing grows on the road.
#[test]
fn stages_are_varied() {
    let mut most = Paving::default();
    let (mut species, mut shrubs) = (HashSet::new(), HashSet::new());
    for seed in 1..12 {
        let track = Track::generate(seed, Season::Summer);
        for point in &track.points {
            let p = point.paving;
            assert!(p.hard() + p.dirt + p.sand < 1.001);
            most.tarmac = most.tarmac.max(p.tarmac);
            most.cobbles = most.cobbles.max(p.cobbles);
            most.dirt = most.dirt.max(p.dirt);
            most.sand = most.sand.max(p.sand);
        }
        let scenery = Scenery::generate(&track);
        species.extend(scenery.trees.iter().map(|t| t.species));
        shrubs.extend(scenery.shrubs.iter().map(|(kind, _)| *kind));
        let count = |kind| scenery.shrubs.iter().filter(|s| s.0 == kind).count();
        println!("seed {seed}: {:?}", Shrub::ALL.map(|k| (k, count(k))));
        for (_, plant) in &scenery.shrubs {
            let ground = track.ground(plant.pos.x, plant.pos.z);
            assert!(ground.distance > ground.half_width + 1.0);
        }
    }
    assert!(most.tarmac.min(most.cobbles).min(most.dirt).min(most.sand) > 0.99);
    assert_eq!(species.len(), Species::ALL.len());
    assert_eq!(shrubs.len(), Shrub::ALL.len());
}

#[test]
fn circuits_close_and_stay_apart() {
    for seed in 1..400 {
        let course = [Course::Circuit, Course::Offroad][seed as usize % 2];
        let track = Track::circuit(course, seed, Season::Summer);
        let lap = track.lap().unwrap();
        assert!((800.0..1500.0).contains(&lap), "seed {seed}: {lap} m");
        assert_eq!(track.finish - track.start, lap * LAPS as f32);
        let mut s = 0.0;
        while s < lap {
            let (a, b) = (track.at(s), track.at(s + STEP));
            let step = (b.pos - a.pos).with_y(0.0).length();
            assert!((step - STEP).abs() < 0.12, "seed {seed} at {s}: {step}");
            assert!((b.pos.y - a.pos.y).abs() < 0.8, "seed {seed} at {s}");
            // A lap ends whole turns away from where it began.
            let turned = libm::remainderf(b.heading - a.heading, std::f32::consts::TAU).abs();
            assert!(turned < STEP / 13.0, "seed {seed} at {s}: {turned}");
            s += STEP;
        }
        // Counting goes on smoothly over the line where a lap begins again.
        let seam = track.at(lap - 1.0).pos;
        let (s, side) = track.locate(seam.x, seam.z).unwrap();
        assert!(side.abs() < 0.2);
        assert!((track.carry_on(lap + 3.0, s) - (lap - 1.0)).abs() < 0.3);
        assert!((track.carry_on(2.0 * lap - 9.0, s) - (2.0 * lap - 1.0)).abs() < 0.3);
        assert!(track.notes_ahead(2.0 * lap - 30.0, 420.0).count() > 0);
    }
}

#[test]
fn streets_run_between_the_buildings() {
    let mut corners = 0;
    for seed in 1..300 {
        let track = Track::circuit(Course::Street, seed, Season::Summer);
        let city = track.city.as_ref().unwrap();
        let lap = track.lap().unwrap();
        assert!((800.0..1500.0).contains(&lap), "seed {seed}: {lap} m");
        for point in &track.points {
            let at = Vec2::new(point.pos.x, point.pos.z);
            let (room, _) = city.to_wall(at);
            assert!(
                room > point.half_width + 2.0,
                "seed {seed}: {room} m to a wall"
            );
            let ground = track.ground(at.x, at.y);
            assert!(ground.distance < 0.1 && ground.height == 0.0);
        }
        corners += track.notes.len();
        let scenery = Scenery::generate(&track);
        assert!(scenery.lamps.len() > 100);
        for tree in &scenery.trees {
            let at = Vec2::new(tree.plant.pos.x, tree.plant.pos.z);
            assert!(city.to_wall(at).0 > 1.0);
        }
        // The road is free of everything that stops or slows a car.
        for point in &track.points {
            for obstacle in scenery.obstacles_near(point.pos.x, point.pos.z) {
                let away = obstacle
                    .centre
                    .distance(Vec2::new(point.pos.x, point.pos.z));
                assert!(
                    away - obstacle.radius > HALF_STREET,
                    "seed {seed}: {obstacle:?} {away} m from the middle"
                );
            }
        }
    }
    assert!(corners > 300 * 4, "{corners} corners");
}

#[test]
fn drag_strips_are_straight_and_all_but_flat() {
    for seed in 1..200 {
        let track = Track::strip(seed, Season::Summer);
        assert_eq!(track.length(), racer_core::drag::LENGTH);
        let first = &track.points[0];
        for pair in track.points.windows(2) {
            assert_eq!(pair[0].heading, first.heading);
            let slope = (pair[1].pos.y - pair[0].pos.y).abs() / STEP;
            assert!(slope < 0.02, "seed {seed}: slope {slope}");
        }
        let scenery = Scenery::generate(&track);
        for point in &track.points {
            for obstacle in scenery.obstacles_near(point.pos.x, point.pos.z) {
                let away = obstacle
                    .centre
                    .distance(Vec2::new(point.pos.x, point.pos.z));
                assert!(away - obstacle.radius > point.half_width, "seed {seed}");
            }
        }
    }
}
