mod car_view;
mod controls;
mod convert;
mod hud;
mod race;
mod records;
mod world;

use godot::prelude::*;

struct MiniRacer;

#[gdextension]
unsafe impl ExtensionLibrary for MiniRacer {}
