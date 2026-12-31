mod camera;
mod car_view;
mod city_view;
mod controls;
mod convert;
mod crash;
mod effects;
mod finish;
mod ghost_view;
mod hud;
mod light;
mod look;
mod menu;
mod pace;
mod plants;
mod race;
mod records;
mod results;
mod rivals;
mod settings;
mod stage;
mod switches;
mod trail;
mod world;

use godot::prelude::*;

struct MiniRacer;

#[gdextension]
unsafe impl ExtensionLibrary for MiniRacer {}
