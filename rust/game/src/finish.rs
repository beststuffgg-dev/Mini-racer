//! What cars are painted and trimmed with.

use godot::classes::ShaderMaterial;
use godot::prelude::*;
use racer_core::car_model::Material;
use racer_core::glam::Affine3A;
use racer_core::mesh::Mesh;
use racer_core::track::Event;
use racer_core::{stock, texture};

use crate::convert;
use crate::light;

/// Materials for the cars of one race. They mirror a rough picture of where it
/// is held.
pub struct Finish {
    paint: Gd<ShaderMaterial>,
    trim: Gd<ShaderMaterial>,
    glass: Gd<ShaderMaterial>,
}

impl Finish {
    pub fn of(event: Event) -> Finish {
        let noise = convert::texture(stock::noise_map()).to_variant();
        let made = |path: &str| {
            let mut material = convert::shader_material(path);
            material.set_shader_parameter("noise_map", &noise);
            for (name, value) in light::mirrored(event) {
                material.set_shader_parameter(name, &value);
            }
            material
        };
        let paint = made("res://shaders/paint.gdshader");
        let mut trim = made("res://shaders/trim.gdshader");
        let glow: f32 = if event.dark() { 5.0 } else { 0.2 };
        trim.set_shader_parameter("head_glow", &glow.to_variant());
        let mut glass = made("res://shaders/glass.gdshader");
        let cracks = convert::texture(&texture::cracks()).to_variant();
        for material in [&mut trim, &mut glass] {
            material.set_shader_parameter("cracks", &cracks);
        }
        Finish { paint, trim, glass }
    }

    pub fn paint(&self, livery: &texture::Image) -> Gd<ShaderMaterial> {
        let mut paint = copy(&self.paint);
        paint.set_shader_parameter("livery", &convert::texture(livery).to_variant());
        paint
    }

    /// For meshes marked by [`mark`].
    pub fn trim(&self) -> Gd<ShaderMaterial> {
        copy(&self.trim)
    }

    /// Windows to look through, which cost more than those of [`Finish::trim`].
    pub fn glass(&self) -> Gd<ShaderMaterial> {
        copy(&self.glass)
    }
}

fn copy(material: &Gd<ShaderMaterial>) -> Gd<ShaderMaterial> {
    material.duplicate_resource()
}

/// Writes in the colour's alpha what the mesh is made of, for the trim shader.
pub fn mark(kind: Material, mesh: &mut Mesh) {
    let number = match kind {
        // Its alpha tells how scratched it is.
        Material::Paint => return,
        Material::Plastic => 1.0,
        Material::Glass => 0.8,
        Material::Metal => 0.6,
        Material::HeadLamp => 0.4,
        Material::TailLamp => 0.2,
        Material::Dial => 0.0,
    };
    mesh.colours
        .iter_mut()
        .for_each(|colour| colour[3] = number);
}

/// Puts parts of several materials in one mesh.
pub fn merged(parts: Vec<(Material, Mesh)>) -> Mesh {
    let mut whole = Mesh::default();
    for (kind, mut mesh) in parts {
        mark(kind, &mut mesh);
        whole.append(&mesh, Affine3A::IDENTITY);
    }
    whole
}
