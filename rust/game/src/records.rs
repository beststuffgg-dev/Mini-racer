//! Best times and the drives that set them, kept in the player's own folder.

use godot::classes::file_access::ModeFlags;
use godot::classes::{ConfigFile, DirAccess, FileAccess};
use godot::prelude::*;
use racer_core::garage::Model;
use racer_core::ghost::Ghost;
use racer_core::track::{Course, Event, GENERATOR_VERSION};

use crate::settings::{course_id, season_name};

const FILE: &str = "user://times.cfg";
const GHOSTS: &str = "user://ghosts";

/// Time at each split, with the finish last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Times(pub Vec<f32>);

impl Times {
    pub fn total(&self) -> Option<f32> {
        self.0.last().copied()
    }

    /// How long each part took by itself.
    pub fn parts(&self) -> Vec<f32> {
        let starts = std::iter::once(&0.0).chain(&self.0);
        self.0
            .iter()
            .zip(starts)
            .map(|(end, start)| end - start)
            .collect()
    }
}

/// Times only count for the generator that made the track.
fn section(event: Event, car: Model) -> String {
    let season = season_name(event.season);
    let mut stage = format!("v{GENERATOR_VERSION}-{season}-{}", event.seed);
    // There were once only stages, and one car. Their times have no names.
    if event.course != Course::Stage {
        stage = format!("{}-{stage}", course_id(event.course));
    }
    if !event.at_usual_time() {
        stage += if event.night { "-night" } else { "-day" };
    }
    if car == Model::RALLY_HATCH {
        return stage;
    }
    format!("{stage}-{}", car.id())
}

pub fn best(event: Event, car: Model) -> Times {
    let mut file = ConfigFile::new_gd();
    // A missing file just means there are no times yet.
    let _ = file.load(FILE);
    let saved = file
        .get_value_ex(&section(event, car), "splits")
        .default(&PackedFloat32Array::new().to_variant())
        .done();
    Times(
        saved
            .try_to::<PackedFloat32Array>()
            .map(|times| times.to_vec())
            .unwrap_or_default(),
    )
}

pub fn save(event: Event, car: Model, times: &Times, drive: &Ghost) {
    let mut file = ConfigFile::new_gd();
    let _ = file.load(FILE);
    let splits = PackedFloat32Array::from(times.0.as_slice());
    file.set_value(&section(event, car), "splits", &splits.to_variant());
    let result = file.save(FILE);
    if result != godot::global::Error::OK {
        godot_error!("Could not save best times: {result:?}");
    }

    let _ = DirAccess::make_dir_absolute(GHOSTS);
    let path = ghost_file(event, car);
    let bytes = PackedByteArray::from(drive.to_bytes());
    let saved =
        FileAccess::open(&path, ModeFlags::WRITE).is_some_and(|mut file| file.store_buffer(&bytes));
    if !saved {
        godot_error!("Could not save the ghost {path}");
    }
}

fn ghost_file(event: Event, car: Model) -> String {
    format!("{GHOSTS}/{}.ghost", section(event, car))
}

/// The drive that set the best time, if there is one.
pub fn ghost(event: Event, car: Model) -> Option<Ghost> {
    let path = ghost_file(event, car);
    if !FileAccess::file_exists(&path) {
        return None;
    }
    let ghost = Ghost::from_bytes(FileAccess::get_file_as_bytes(&path).as_slice());
    ghost.filter(|ghost| !ghost.is_empty())
}

pub fn format_time(seconds: f32) -> String {
    // The little more keeps whole tenths whole.
    let tenths = (seconds.max(0.0) * 10.0 + 0.001).floor() as u32;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}
