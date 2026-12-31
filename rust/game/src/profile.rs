//! Keeps the career in the player's own folder.

use godot::classes::file_access::ModeFlags;
use godot::classes::{DirAccess, FileAccess};
use godot::prelude::*;
use racer_core::career::Career;

const FILE: &str = "user://career.txt";
/// Written first, so that a crash meanwhile cannot spoil the real one.
const DRAFT: &str = "user://career.new";

pub fn load() -> Career {
    if !FileAccess::file_exists(FILE) {
        return Career::default();
    }
    Career::from_text(&FileAccess::get_file_as_string(FILE).to_string())
}

pub fn save(career: &Career) {
    let written = FileAccess::open(DRAFT, ModeFlags::WRITE)
        .is_some_and(|mut file| file.store_string(&career.to_text()));
    if !written || DirAccess::rename_absolute(DRAFT, FILE) != godot::global::Error::OK {
        godot_error!("Could not save the career");
    }
}
