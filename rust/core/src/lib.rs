//! Game rules with no engine dependency: track generation, car physics,
//! damage, and procedural meshes and textures.
//!
//! Axes match Godot: Y is up, forward is -Z, right is +X. Units are metres,
//! seconds, kilograms and radians.

pub mod blueprint;
mod cabin;
pub mod car_model;
pub mod car_shape;
pub mod career;
pub mod circuit;
pub mod city;
pub mod city_model;
pub mod code;
mod details;
pub mod drag;
pub mod driver;
pub mod feel;
pub mod field;
pub mod figures;
pub mod garage;
pub mod ghost;
pub mod glass;
pub mod ground;
pub mod interior;
pub mod lamplight;
pub mod livery;
pub mod markings;
pub mod mesh;
pub mod music;
pub mod neon;
pub mod noise;
pub mod parts;
pub mod rng;
pub mod rock;
pub mod roster;
pub mod scenery;
pub mod shade;
mod single_seater;
pub mod sound;
pub mod stars;
pub mod stock;
pub mod texture;
pub mod tombstone;
pub mod track;
pub mod tree;
pub mod vehicle;
pub mod wheel;

pub use glam;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Works through `items` on every processor core, keeping their order.
pub fn side_by_side<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let share = items.len().div_ceil(cores).max(1);
    std::thread::scope(|scope| {
        let threads: Vec<_> = items
            .chunks(share)
            .map(|some| scope.spawn(|| some.iter().map(&work).collect::<Vec<_>>()))
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("the work can always be done"))
            .collect()
    })
}
