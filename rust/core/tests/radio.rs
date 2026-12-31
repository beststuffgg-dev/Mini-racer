//! The radio plays without faults, on every station.

use racer_core::music::{Broadcast, Frame, RATE, Song, Station};
use racer_core::side_by_side;

const SONGS: u32 = 6;

fn songs() -> Vec<(Station, u32)> {
    Station::ALL
        .into_iter()
        .flat_map(|station| (0..SONGS).map(move |number| (station, number)))
        .collect()
}

fn listen(station: Station, number: u32) -> Vec<Frame> {
    let mut song = Song::new(station, number);
    std::iter::from_fn(|| song.next_bar()).flatten().collect()
}

fn loudness(frames: &[Frame]) -> f32 {
    let sum: f64 = frames.iter().flatten().map(|v| f64::from(*v).powi(2)).sum();
    10.0 * (sum / (frames.len() * 2) as f64).log10() as f32
}

#[test]
fn songs_sound_right() {
    side_by_side(&songs(), |&(station, number)| {
        let name = format!("{} {number}", station.name());
        let song = listen(station, number);
        let seconds = song.len() as f32 / RATE as f32;
        assert!((70.0..180.0).contains(&seconds), "{name}: {seconds} s");
        assert!(
            song.iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() < 1.0),
            "{name} is too loud"
        );
        let loud = loudness(&song);
        assert!((-19.0..-14.0).contains(&loud), "{name}: {loud} dB");
        // No part may drop out.
        for (at, some) in song[..song.len() - RATE * 6].chunks(RATE * 2).enumerate() {
            let loud = loudness(some);
            assert!(loud > -34.0, "{name} at {} s: {loud} dB", at * 2);
        }
        // It fades instead of being cut off, and does not push the speaker
        // out to one side.
        assert!(loudness(&song[song.len() - RATE / 50..]) < -36.0, "{name}");
        for side in 0..2 {
            let middle = song.iter().map(|f| f[side]).sum::<f32>() / song.len() as f32;
            assert!(middle.abs() < 0.01, "{name}: {middle}");
        }
    });
}

#[test]
fn songs_differ_but_keep() {
    for station in Station::ALL {
        let start = |number| {
            let mut song = Song::new(station, number);
            let bars: Vec<Frame> = (0..6).filter_map(|_| song.next_bar()).flatten().collect();
            bars
        };
        assert!(start(3) == start(3), "{}", station.name());
        assert!(start(3) != start(4), "{}", station.name());
    }
}

#[test]
fn stations_never_stop() {
    let named: Vec<String> = Broadcast::new(Station::Breakneck, u32::MAX)
        .take(130)
        .inspect(|piece| assert!(!piece.frames.is_empty()))
        .filter_map(|piece| piece.song)
        .collect();
    assert_eq!(named.len(), 3, "{named:?}");
}
