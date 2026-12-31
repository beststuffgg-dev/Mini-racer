//! Turns engine-free meshes, images and sounds into Godot resources.

use godot::classes::base_material_3d::{Flags, TextureFilter, TextureParam};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{
    ArrayMesh, AudioStreamWav, GeometryInstance3D, Image, ImageTexture, ResourceLoader, Shader,
    ShaderMaterial, StandardMaterial3D, audio_stream_wav,
};
use godot::prelude::*;
use racer_core::glam::{Quat, Vec3};
use racer_core::mesh::Mesh;
use racer_core::{sound, texture};

pub fn vector(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

pub fn quaternion(q: Quat) -> Quaternion {
    Quaternion::new(q.x, q.y, q.z, q.w)
}

pub fn surface_arrays(mesh: &Mesh) -> VarArray {
    let positions: PackedVector3Array = mesh.positions.iter().map(|p| vector(*p)).collect();
    let normals: PackedVector3Array = mesh.normals.iter().map(|n| vector(*n)).collect();
    let uvs: PackedVector2Array = mesh.uvs.iter().map(|u| Vector2::new(u.x, u.y)).collect();
    let colours: PackedColorArray = mesh
        .colours
        .iter()
        .map(|[r, g, b, a]| Color::from_rgba(*r, *g, *b, *a))
        .collect();
    let indices: PackedInt32Array = mesh.indices.iter().map(|i| *i as i32).collect();

    let mut arrays = VarArray::new();
    arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    arrays.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
    arrays.set(ArrayType::NORMAL.ord() as usize, &normals.to_variant());
    arrays.set(ArrayType::TEX_UV.ord() as usize, &uvs.to_variant());
    arrays.set(ArrayType::COLOR.ord() as usize, &colours.to_variant());
    arrays.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
    arrays
}

/// Adds `mesh` as one more surface, drawn with `material`.
pub fn add_surface(
    target: &mut Gd<ArrayMesh>,
    mesh: &Mesh,
    material: &Gd<godot::classes::Material>,
) {
    if mesh.is_empty() {
        return;
    }
    target.add_surface_from_arrays(PrimitiveType::TRIANGLES, &surface_arrays(mesh));
    let last = target.get_surface_count() - 1;
    target.surface_set_material(last, material);
}

pub fn image(image: &texture::Image) -> Gd<Image> {
    let data = PackedByteArray::from(image.rgba.as_slice());
    Image::create_from_data(
        image.width as i32,
        image.height as i32,
        false,
        Format::RGBA8,
        &data,
    )
    .expect("image size matches its data")
}

pub fn texture(picture: &texture::Image) -> Gd<ImageTexture> {
    let mut picture = image(picture);
    picture.generate_mipmaps();
    ImageTexture::create_from_image(&picture).expect("image is valid")
}

/// A picture with one byte per pixel, `width` pixels wide.
pub fn grey_texture(bytes: &[u8], width: usize) -> Gd<ImageTexture> {
    let mut picture = Image::create_from_data(
        width as i32,
        (bytes.len() / width) as i32,
        false,
        Format::R8,
        &PackedByteArray::from(bytes),
    )
    .expect("image size matches its data");
    picture.generate_mipmaps();
    ImageTexture::create_from_image(&picture).expect("image is valid")
}

/// A picture from three bytes for each point. It holds numbers, not colours
/// for the eye.
pub fn colour_texture(bytes: &PackedByteArray, width: usize) -> Gd<ImageTexture> {
    let height = bytes.len() / 3 / width;
    let picture = Image::create_from_data(width as i32, height as i32, false, Format::RGB8, bytes)
        .expect("there are enough bytes");
    ImageTexture::create_from_image(&picture).expect("image is valid")
}

/// Puts everything solid below `node` in one more draw layer.
pub fn join_layer(node: &Gd<Node3D>, layer: u32) {
    for child in node.get_children().iter_shared() {
        if let Ok(child) = child.try_cast::<Node3D>() {
            if let Ok(mut seen) = child.clone().try_cast::<GeometryInstance3D>() {
                let layers = seen.get_layer_mask();
                if layers & 1 != 0 {
                    seen.set_layer_mask(layers | layer);
                }
            }
            join_layer(&child, layer);
        }
    }
}

pub fn shader_material(path: &str) -> Gd<ShaderMaterial> {
    let shader = ResourceLoader::singleton()
        .load(path)
        .and_then(|r| r.try_cast::<Shader>().ok())
        .unwrap_or_else(|| panic!("missing shader {path}"));
    let mut material = ShaderMaterial::new_gd();
    material.set_shader(&shader);
    material
}

/// Plain material that takes its colour from the mesh's vertex colours,
/// multiplied by `image` if there is one.
pub fn material(
    image: Option<&texture::Image>,
    roughness: f32,
    metallic: f32,
) -> Gd<StandardMaterial3D> {
    let mut material = StandardMaterial3D::new_gd();
    material.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    material.set_flag(Flags::SRGB_VERTEX_COLOR, true);
    material.set_roughness(roughness);
    material.set_metallic(metallic);
    if let Some(image) = image {
        material.set_texture(TextureParam::ALBEDO, &texture(image));
        material.set_texture_filter(TextureFilter::LINEAR_WITH_MIPMAPS_ANISOTROPIC);
    }
    material
}

pub fn sound(samples: &[i16], repeat: bool) -> Gd<AudioStreamWav> {
    // Godot also plays the sample that the loop ends on, and does not check
    // that there is one. Without the first sample again it reads past the end,
    // which crashes on phones.
    let again = samples.first().filter(|_| repeat);
    let bytes: Vec<u8> = samples
        .iter()
        .chain(again)
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut stream = AudioStreamWav::new_gd();
    stream.set_format(audio_stream_wav::Format::FORMAT_16_BITS);
    stream.set_mix_rate(sound::SAMPLE_RATE as i32);
    stream.set_data(&PackedByteArray::from(bytes));
    if repeat {
        stream.set_loop_mode(audio_stream_wav::LoopMode::FORWARD);
        stream.set_loop_end(samples.len() as i32);
    }
    stream
}
