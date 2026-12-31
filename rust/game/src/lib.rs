mod assembly;
mod bars;
mod camera;
mod car_view;
mod cards;
mod career_pages;
mod city_view;
mod cockpit_view;
mod controls;
mod convert;
mod crash;
mod effects;
mod finish;
mod ghost_view;
mod haptics;
mod hud;
mod light;
mod loading;
mod look;
mod menu;
mod pace;
mod plans;
mod plants;
mod profile;
mod race;
mod radio;
mod records;
mod results;
mod rivals;
mod rocks;
mod settings;
mod stage;
mod stars;
mod switches;
mod trail;
mod ui_scale;
mod world;

use godot::prelude::*;

struct MiniRacer;

#[gdextension]
unsafe impl ExtensionLibrary for MiniRacer {}
