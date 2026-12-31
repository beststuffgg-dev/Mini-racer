//! Best times, kept in the player's own folder.

use godot::classes::ConfigFile;
use godot::prelude::*;
use racer_core::track::{GENERATOR_VERSION, Season};

use crate::settings::season_name;

const FILE: &str = "user://times.cfg";

/// Time at each split, with the finish last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Times(pub Vec<f32>);

impl Times {
    pub fn total(&self) -> Option<f32> {
        self.0.last().copied()
    }
}

/// Times only count for the generator that made the track.
fn section(seed: u32, season: Season) -> String {
    let season = season_name(season);
    format!("v{GENERATOR_VERSION}-{season}-{seed}")
}

pub fn best(seed: u32, season: Season) -> Times {
    let mut file = ConfigFile::new_gd();
    // A missing file just means there are no times yet.
    let _ = file.load(FILE);
    let saved = file
        .get_value_ex(&section(seed, season), "splits")
        .default(&PackedFloat32Array::new().to_variant())
        .done();
    Times(
        saved
            .try_to::<PackedFloat32Array>()
            .map(|times| times.to_vec())
            .unwrap_or_default(),
    )
}

pub fn save(seed: u32, season: Season, times: &Times) {
    let mut file = ConfigFile::new_gd();
    let _ = file.load(FILE);
    let splits = PackedFloat32Array::from(times.0.as_slice());
    file.set_value(&section(seed, season), "splits", &splits.to_variant());
    let result = file.save(FILE);
    if result != godot::global::Error::OK {
        godot_error!("Could not save best times: {result:?}");
    }
}

pub fn format_time(seconds: f32) -> String {
    let tenths = (seconds.max(0.0) * 10.0).floor() as u32;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}
