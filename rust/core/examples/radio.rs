//! Saves songs of every radio station as WAV files, to listen to:
//! `cargo run --release -p racer_core --example radio -- folder [songs]`

use std::fs;
use std::path::Path;
use std::time::Instant;

use racer_core::music::{Frame, RATE, Song, Station};

fn wav(frames: &[Frame]) -> Vec<u8> {
    let long = frames.len() as u32 * 4;
    let rate = RATE as u32;
    let mut file = Vec::with_capacity(long as usize + 44);
    file.extend(b"RIFF");
    file.extend((long + 36).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend([1, 0, 2, 0]);
    file.extend(rate.to_le_bytes());
    file.extend((rate * 4).to_le_bytes());
    file.extend([4, 0, 16, 0]);
    file.extend(b"data");
    file.extend(long.to_le_bytes());
    for value in frames.iter().flatten() {
        file.extend(((value * 32_767.0) as i16).to_le_bytes());
    }
    file
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let folder = arguments.next().unwrap_or_else(|| "radio".into());
    let songs = arguments.next().and_then(|n| n.parse().ok()).unwrap_or(1);
    fs::create_dir_all(&folder).expect("the folder can be made");
    for station in Station::ALL {
        for number in 1..=songs {
            let began = Instant::now();
            let mut song = Song::new(station, number);
            let frames: Vec<Frame> = std::iter::from_fn(|| song.next_bar()).flatten().collect();
            let took = began.elapsed().as_secs_f32();
            let seconds = frames.len() as f32 / RATE as f32;
            let file = format!("{} {number}.wav", station.name());
            fs::write(Path::new(&folder).join(file), wav(&frames)).expect("the file can be saved");
            println!(
                "{:10} {:22} {seconds:5.1} s, made {:.0} times faster than it plays",
                station.name(),
                song.name,
                seconds / took
            );
        }
    }
}
