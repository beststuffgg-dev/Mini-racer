mod car_view;
mod controls;
mod convert;
mod effects;
mod hud;
mod light;
mod look;
mod menu;
mod pace;
mod plants;
mod race;
mod records;
mod settings;
mod trail;
mod world;

use godot::prelude::*;

struct MiniRacer;

#[gdextension]
unsafe impl ExtensionLibrary for MiniRacer {}
