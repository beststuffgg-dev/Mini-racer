//! Game rules with no engine dependency: track generation, car physics,
//! damage, and procedural meshes and textures.
//!
//! Axes match Godot: Y is up, forward is -Z, right is +X. Units are metres,
//! seconds, kilograms and radians.

pub mod car_model;
pub mod circuit;
pub mod city;
pub mod city_model;
pub mod code;
pub mod drag;
pub mod driver;
pub mod field;
pub mod garage;
pub mod ghost;
pub mod glass;
pub mod ground;
pub mod lamplight;
pub mod markings;
pub mod mesh;
pub mod neon;
pub mod noise;
pub mod rng;
pub mod scenery;
pub mod shade;
pub mod sound;
pub mod texture;
pub mod tombstone;
pub mod track;
pub mod tree;
pub mod vehicle;

pub use glam;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
