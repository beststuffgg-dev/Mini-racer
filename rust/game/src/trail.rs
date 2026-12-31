//! Tyre tracks: strips laid on the ground behind each wheel.

use std::collections::VecDeque;

use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, ShaderMaterial, geometry_instance_3d};
use godot::prelude::*;
use racer_core::glam::Vec3;
use racer_core::track::{Season, Track};
use racer_core::vehicle::Car;

use crate::convert::{self, vector};
use crate::effects::UNREFLECTED;
use crate::settings::Quality;

const SPACING: f32 = 0.5;
const HALF_WIDTH: f32 = 0.13;
/// Points per wheel in one mesh. Only the newest mesh is ever rebuilt.
const PIECE: usize = 36;

#[derive(Clone, Copy)]
struct Print {
    middle: Vec3,
    up: Vec3,
    along: Vec3,
    distance: f32,
    depth: f32,
    /// Whether it joins on to the print before it.
    joined: bool,
}

pub struct Trails {
    pub root: Gd<Node3D>,
    material: Gd<ShaderMaterial>,
    mesh: Gd<ArrayMesh>,
    prints: [Vec<Print>; 4],
    down: [bool; 4],
    pieces: VecDeque<Gd<MeshInstance3D>>,
    most_pieces: usize,
}

impl Trails {
    pub fn new(season: Season, quality: Quality) -> Trails {
        let mut material = convert::shader_material("res://shaders/trail.gdshader");
        let (pressed, strength, roughness) = match season {
            Season::Spring => (Color::from_rgb(0.2, 0.16, 0.12), 0.5f32, 0.6f32),
            Season::Autumn => (Color::from_rgb(0.25, 0.19, 0.14), 0.45, 0.8),
            Season::Summer => (Color::from_rgb(0.33, 0.27, 0.21), 0.42f32, 0.95f32),
            Season::Winter => (Color::from_rgb(0.5, 0.54, 0.59), 0.7, 0.55),
        };
        material.set_shader_parameter("pressed", &pressed.to_variant());
        material.set_shader_parameter("strength", &strength.to_variant());
        material.set_shader_parameter("roughness", &roughness.to_variant());
        let mut root = Node3D::new_alloc();
        root.set_name("Trails");
        let mut trails = Trails {
            root,
            material,
            mesh: ArrayMesh::new_gd(),
            prints: Default::default(),
            down: [false; 4],
            pieces: VecDeque::new(),
            most_pieces: [6, 14, 40][quality as usize],
        };
        trails.start_piece();
        trails
    }

    /// Wipes all tracks.
    pub fn clear(&mut self) {
        for mut piece in self.pieces.drain(..) {
            piece.queue_free();
        }
        self.prints = Default::default();
        self.down = [false; 4];
        self.start_piece();
    }

    fn start_piece(&mut self) {
        self.mesh = ArrayMesh::new_gd();
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&self.mesh);
        node.set_layer_mask(UNREFLECTED);
        node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        self.root.add_child(&node);
        self.pieces.push_back(node);
        if self.pieces.len() > self.most_pieces
            && let Some(mut oldest) = self.pieces.pop_front()
        {
            oldest.queue_free();
        }
        // Carry on from where the last piece ended.
        for prints in &mut self.prints {
            let last = prints.pop();
            prints.clear();
            prints.extend(last);
        }
    }

    pub fn update(&mut self, car: &Car, track: &Track) {
        let mut changed = false;
        for (i, wheel) in car.wheels.iter().enumerate() {
            // Snow and loose stones take a print; tarmac and clear ice do not.
            let depth = wheel.surface.prints * (0.55 + 0.3 * wheel.slip.min(1.5));
            if !wheel.grounded || depth < 0.12 {
                self.down[i] = false;
                continue;
            }
            let ground = wheel.contact;
            let last = self.prints[i].last().copied().filter(|_| self.down[i]);
            let step = last.map_or(Vec3::ZERO, |l| ground - l.middle);
            if last.is_some() && step.length() < SPACING {
                continue;
            }
            // Further than a wheel rolls in a frame: the car was moved.
            let joined = last.is_some() && step.length() < 4.0;
            self.prints[i].push(Print {
                middle: ground.with_y(track.height(ground.x, ground.z) + 0.025),
                up: track.normal(ground.x, ground.z),
                along: if joined {
                    step.normalize()
                } else {
                    car.forward()
                },
                distance: last.map_or(0.0, |l| l.distance) + step.length().min(SPACING * 4.0),
                depth: depth.min(1.0),
                joined,
            });
            self.down[i] = true;
            changed = true;
        }
        if changed {
            self.rebuild();
        }
        if self.prints.iter().any(|p| p.len() >= PIECE) {
            self.start_piece();
        }
    }

    fn rebuild(&mut self) {
        let mut positions = PackedVector3Array::new();
        let mut normals = PackedVector3Array::new();
        let mut tangents = PackedFloat32Array::new();
        let mut uvs = PackedVector2Array::new();
        let mut colours = PackedColorArray::new();
        let mut indices = PackedInt32Array::new();
        for prints in &self.prints {
            for (k, print) in prints.iter().enumerate() {
                let across = print.along.cross(print.up).normalize_or(Vec3::X) * HALF_WIDTH;
                let starts = !print.joined;
                let ends = prints.get(k + 1).is_none_or(|next| !next.joined);
                let depth = if starts || ends { 0.0 } else { print.depth };
                if print.joined && k > 0 {
                    let a = positions.len() as i32 - 2;
                    for index in [a, a + 2, a + 1, a + 1, a + 2, a + 3] {
                        indices.push(index);
                    }
                }
                for (side, u) in [(-1.0, 0.0), (1.0, 1.0)] {
                    positions.push(vector(print.middle + across * side));
                    normals.push(vector(print.up));
                    for value in [print.along.x, print.along.y, print.along.z, 1.0] {
                        tangents.push(value);
                    }
                    uvs.push(Vector2::new(u, print.distance));
                    colours.push(Color::from_rgba(1.0, 1.0, 1.0, depth));
                }
            }
        }
        self.mesh.clear_surfaces();
        if indices.is_empty() {
            return;
        }
        let mut arrays = VarArray::new();
        arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        arrays.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
        arrays.set(ArrayType::NORMAL.ord() as usize, &normals.to_variant());
        arrays.set(ArrayType::TANGENT.ord() as usize, &tangents.to_variant());
        arrays.set(ArrayType::TEX_UV.ord() as usize, &uvs.to_variant());
        arrays.set(ArrayType::COLOR.ord() as usize, &colours.to_variant());
        arrays.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
        self.mesh
            .add_surface_from_arrays(PrimitiveType::TRIANGLES, &arrays);
        self.mesh.surface_set_material(0, &self.material);
    }
}
