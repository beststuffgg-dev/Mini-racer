use racer_core::scenery::Scenery;
use racer_core::track::{GENERATOR_VERSION, ROAD_REACH, Track};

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
                    let track = Track::generate(seed);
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
    for seed in 1..6 {
        let track = Track::generate(seed);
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
        let track = Track::generate(seed);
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

/// Fails when a seed stops giving the track it used to. If that is intended,
/// raise `GENERATOR_VERSION` and update the numbers.
#[test]
fn known_seeds_have_not_changed() {
    let prints: Vec<u64> = [1, 2, 3].map(|s| fingerprint(&Track::generate(s))).into();
    assert_eq!(GENERATOR_VERSION, 1);
    assert_eq!(
        prints,
        [
            0x2cb0_e3b5_13e2_9313,
            0x0678_9152_7635_2162,
            0x6335_23f8_bf94_a53f
        ]
    );
}
