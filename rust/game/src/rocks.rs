//! Shows the rocks beside the road.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{ArrayMesh, Material};
use godot::prelude::*;
use racer_core::rock::{Rock, VARIANTS, rock};
use racer_core::scenery::{Plant, Scenery};
use racer_core::stock;
use racer_core::track::Season;
use racer_core::tree::Detail;

use crate::convert::{self, add_surface};
use crate::plants::Spread;
use crate::settings::Quality;

const CHUNK: f32 = 48.0;

pub fn add_rocks(root: &mut Gd<Node3D>, scenery: &Scenery, season: Season, quality: Quality) {
    // What grows or lies on them, how much of it, and how wet they are.
    let (growth, grown, wet) = match season {
        Season::Spring => (Color::from_rgb(0.085, 0.13, 0.025), 0.75, 0.8),
        Season::Summer => (Color::from_rgb(0.075, 0.105, 0.03), 0.5, 0.0),
        Season::Autumn => (Color::from_rgb(0.12, 0.1, 0.03), 0.6, 0.35),
        Season::Winter => (Color::from_rgb(0.8, 0.84, 0.9), 1.0, 0.0),
    };
    let noise = convert::texture(stock::noise_map());
    for kind in Rock::ALL {
        // How far they are drawn in full, and how far at all.
        let (near, far, shadows) = match kind {
            Rock::Boulder | Rock::Slab => (45.0, 340.0, ShadowCastingSetting::ON),
            Rock::Stones => (45.0, 45.0, ShadowCastingSetting::OFF),
        };
        let (near, far) = (near * quality.detail_reach(), far * quality.detail_reach());
        let mut material = convert::shader_material("res://shaders/rock.gdshader");
        for (name, value) in [
            ("noise_map", noise.to_variant()),
            ("reach", far.to_variant()),
            ("growth", growth.to_variant()),
            ("grown", (grown as f32).to_variant()),
            ("wet", (wet as f32).to_variant()),
        ] {
            material.set_shader_parameter(name, &value);
        }
        let material: Gd<Material> = material.upcast();
        let mut levels = vec![(Detail::Near, 0.0, near + CHUNK * 0.71)];
        if far > near {
            levels.push((Detail::Middle, near + CHUNK * 0.71, far + CHUNK * 0.71));
        }
        for variant in 0..VARIANTS {
            let places: Vec<Plant> = scenery
                .rocks
                .iter()
                .filter(|(k, v, _)| (*k, *v) == (kind, variant))
                .map(|(_, _, place)| *place)
                .collect();
            for (detail, from, to) in &levels {
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &rock(kind, variant, *detail), &material);
                Spread {
                    mesh: &mesh,
                    from: *from,
                    to: *to,
                    height: 2.5,
                    chunk: CHUNK,
                    shadows,
                }
                .scatter(root, &places);
            }
        }
    }
}
