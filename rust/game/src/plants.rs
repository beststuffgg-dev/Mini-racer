//! Everything that grows: the woods, grass and low plants.

use std::collections::HashMap;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, Material, MultiMesh, MultiMeshInstance3D, ShaderMaterial};
use godot::prelude::*;
use racer_core::glam::{Vec2, Vec3};
use racer_core::scenery::{Plant, Scenery, Shrub, Species, TREE_VARIANTS, Tree};
use racer_core::shade::Outline;
use racer_core::texture;
use racer_core::track::Season;
use racer_core::tree::{self, Detail, TreeMesh, grass_clump, picture_cards};

use crate::convert::{self, add_surface, vector};
use crate::effects::UNREFLECTED;
use crate::settings::Quality;

const TREE_CHUNK: f32 = 48.0;
const BACKDROP_CHUNK: f32 = 128.0;
const GRASS_CHUNK: f32 = 24.0;
const SHRUB_CHUNK: f32 = 40.0;
/// Where near trees hand over to simpler ones, and those to flat pictures, at
/// the highest quality.
const TREE_NEAR: f32 = 62.0;
const TREE_MIDDLE: f32 = 105.0;
const GRASS_VISIBLE: f32 = 55.0;
const FROSTED_GLOW: Color = Color::from_rgb(0.05, 0.06, 0.09);

fn placement(plant: &Plant) -> Transform3D {
    stretched(plant, Vector3::ONE)
}

/// Where a plant stands, for a mesh that is one unit in size.
fn stretched(plant: &Plant, size: Vector3) -> Transform3D {
    let basis =
        Basis::from_axis_angle(Vector3::UP, plant.turn) * Basis::from_scale(size * plant.scale);
    Transform3D::new(basis, vector(plant.pos))
}

/// Copies of one mesh, drawn together and only between two distances.
struct Batch<'a> {
    mesh: &'a Gd<ArrayMesh>,
    from: f32,
    to: f32,
    shadows: ShadowCastingSetting,
    layers: u32,
}

impl Batch<'_> {
    /// `pictures` picks each copy's image when they share a texture strip.
    fn add(
        &self,
        root: &mut Gd<Node3D>,
        places: &[Transform3D],
        pictures: Option<&[f32]>,
        bounds: Aabb,
    ) -> Option<Gd<MultiMesh>> {
        if places.is_empty() {
            return None;
        }
        let mut copies = MultiMesh::new_gd();
        copies.set_transform_format(TransformFormat::TRANSFORM_3D);
        copies.set_use_custom_data(pictures.is_some());
        copies.set_mesh(self.mesh);
        copies.set_instance_count(places.len() as i32);
        for (i, place) in places.iter().enumerate() {
            copies.set_instance_transform(i as i32, *place);
            if let Some(pictures) = pictures {
                let data = Color::from_rgba(pictures[i], 0.0, 0.0, 0.0);
                copies.set_instance_custom_data(i as i32, data);
            }
        }
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&copies);
        // The same box for every detail level, so they swap at the same time.
        node.set_custom_aabb(bounds);
        node.set_visibility_range_begin(self.from);
        node.set_visibility_range_end(self.to);
        node.set_layer_mask(self.layers);
        node.set_cast_shadows_setting(self.shadows);
        root.add_child(&node);
        Some(copies)
    }
}

fn chunk_bounds(plants: impl Iterator<Item = Vec3>, height: f32) -> Aabb {
    let (low, high) = plants.fold((Vec3::MAX, Vec3::MIN), |(low, high), p| {
        (low.min(p), high.max(p))
    });
    let (low, high) = (low - 6.0, high + Vec3::new(6.0, height, 6.0));
    Aabb::new(vector(low), vector(high - low))
}

fn foliage_material(image: &texture::Image, glow: Color, wind: f32) -> Gd<ShaderMaterial> {
    let mut material = convert::shader_material("res://shaders/foliage.gdshader");
    material.set_shader_parameter("leaves", &convert::texture(image).to_variant());
    material.set_shader_parameter("glow", &glow.to_variant());
    material.set_shader_parameter("wind", &wind.to_variant());
    material
}

/// Light coming through the leaves from behind.
fn leaf_glow(species: Species, season: Season) -> Color {
    let rgb = Color::from_rgb;
    match (species, season) {
        (_, Season::Winter) => FROSTED_GLOW,
        (Species::Spruce | Species::Pine, _) => rgb(0.05, 0.1, 0.03),
        (Species::Cherry, Season::Spring) => rgb(0.42, 0.32, 0.34),
        (_, Season::Spring) => rgb(0.34, 0.46, 0.07),
        (Species::Oak, Season::Autumn) => rgb(0.5, 0.22, 0.03),
        (Species::Birch | Species::Poplar, Season::Autumn) => rgb(0.6, 0.42, 0.05),
        (Species::Cherry, Season::Autumn) => rgb(0.55, 0.12, 0.03),
        _ => rgb(0.26, 0.36, 0.05),
    }
}

/// Plants the woods. Returns every kind of tree's outline, for its shadow.
pub fn add_trees(
    root: &mut Gd<Node3D>,
    scenery: &Scenery,
    season: Season,
    quality: Quality,
) -> Vec<Outline> {
    let winter = season == Season::Winter;
    let snow: f32 = if winter { 0.85 } else { 0.0 };

    let mut near = Vec::new();
    let mut middle = Vec::new();
    let mut pictures = Vec::new();
    let mut extents = Vec::new();
    for species in Species::ALL {
        let bark_image = tree::bark(species);
        let bark: Gd<Material> = convert::material(Some(&bark_image), 0.95, 0.0).upcast();
        let sprig = tree::sprig(species, season);
        let wind = if species.evergreen() { 0.18 } else { 0.26 };
        let mut leaves = foliage_material(&sprig, leaf_glow(species, season), wind);
        if species.evergreen() {
            leaves.set_shader_parameter("snow", &snow.to_variant());
        }
        let leaves: Gd<Material> = leaves.upcast();
        for variant in 0..TREE_VARIANTS {
            for (detail, list) in [(Detail::Near, &mut near), (Detail::Middle, &mut middle)] {
                let tree = TreeMesh::grow(species, variant, detail, season);
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &tree.wood, &bark);
                add_surface(&mut mesh, &tree.leaves, &leaves);
                list.push(mesh);
                if detail == Detail::Near {
                    let parts = [(&tree.wood, &bark_image), (&tree.leaves, &sprig)];
                    pictures.push(texture::picture(&parts, tree.extent(), 96, 192));
                    extents.push(tree.extent());
                }
            }
        }
    }

    let mut far_material = foliage_material(
        &texture::Image::row(&pictures),
        match season {
            Season::Spring => Color::from_rgb(0.12, 0.15, 0.05),
            Season::Summer => Color::from_rgb(0.08, 0.12, 0.03),
            Season::Autumn => Color::from_rgb(0.2, 0.11, 0.03),
            Season::Winter => FROSTED_GLOW,
        },
        0.2,
    );
    far_material.set_shader_parameter("pictures", &(pictures.len() as f32).to_variant());
    let far_material: Gd<Material> = far_material.upcast();
    // One unit card, stretched per tree to its picture's proportions, so that
    // every kind of tree in a chunk is drawn together.
    let mut far = ArrayMesh::new_gd();
    add_surface(&mut far, &picture_cards(Vec2::ONE), &far_material);

    let add_pictures = |root: &mut Gd<Node3D>, trees: &[(usize, Plant)], from: f32, bounds| {
        let (places, picture): (Vec<_>, Vec<_>) = trees
            .iter()
            .map(|(kind, plant)| {
                let Vec2 { x: wide, y: tall } = extents[*kind];
                let place = stretched(plant, Vector3::new(wide, tall, wide));
                (place, *kind as f32)
            })
            .unzip();
        Batch {
            mesh: &far,
            from,
            to: 0.0,
            shadows: ShadowCastingSetting::OFF,
            layers: 1,
        }
        .add(root, &places, Some(&picture), bounds);
    };
    for trees in tree_chunks(&scenery.backdrop, BACKDROP_CHUNK).values() {
        let bounds = chunk_bounds(trees.iter().map(|(_, p)| p.pos), 20.0);
        add_pictures(root, trees, 0.0, bounds);
    }
    let chunks = tree_chunks(&scenery.trees, TREE_CHUNK);
    let near_to = TREE_NEAR * quality.detail_reach();
    let middle_to = TREE_MIDDLE * quality.detail_reach();
    for trees in chunks.values() {
        let bounds = chunk_bounds(trees.iter().map(|(_, p)| p.pos), 20.0);
        for kind in 0..near.len() {
            let places: Vec<Transform3D> = trees
                .iter()
                .filter(|(k, _)| *k == kind)
                .map(|(_, plant)| placement(plant))
                .collect();
            let batch = |mesh, from, to, shadows| Batch {
                mesh,
                from,
                to,
                shadows,
                layers: 1,
            };
            for batch in [
                batch(&near[kind], 0.0, near_to, ShadowCastingSetting::OFF),
                // A simpler tree's shadow looks the same.
                batch(
                    &middle[kind],
                    0.0,
                    near_to,
                    ShadowCastingSetting::SHADOWS_ONLY,
                ),
                batch(&middle[kind], near_to, middle_to, ShadowCastingSetting::ON),
            ] {
                batch.add(root, &places, None, bounds);
            }
        }
        add_pictures(root, trees, middle_to, bounds);
    }
    let kinds = pictures.iter().zip(&extents);
    kinds
        .map(|(picture, extent)| Outline::new(picture, *extent))
        .collect()
}

/// Trees by square of the map, each with its number in the picture strip.
fn tree_chunks(trees: &[Tree], size: f32) -> HashMap<(i32, i32), Vec<(usize, Plant)>> {
    let mut chunks: HashMap<_, Vec<_>> = HashMap::new();
    for tree in trees {
        let kind = (tree.species as usize) * TREE_VARIANTS + tree.variant;
        let pos = tree.plant.pos;
        let key = ((pos.x / size).floor() as i32, (pos.z / size).floor() as i32);
        chunks.entry(key).or_default().push((kind, tree.plant));
    }
    chunks
}

pub fn add_grass(root: &mut Gd<Node3D>, scenery: &Scenery, season: Season, quality: Quality) {
    for (plants, image) in [
        (
            &scenery.grass,
            texture::grass_tuft as fn() -> texture::Image,
        ),
        (&scenery.flowers, texture::flower_tuft),
    ] {
        if !plants.is_empty() {
            let reach = GRASS_VISIBLE * quality.detail_reach();
            add_tufts(root, plants, &image(), season, reach);
        }
    }
}

/// How dying back changes a low plant: its tint, how much of the green is
/// gone, and the light coming through it.
fn dieback(season: Season) -> (Color, f32, Color) {
    let rgb = Color::from_rgb;
    match season {
        Season::Spring => (rgb(1.0, 1.14, 0.84), 0.0, rgb(0.2, 0.3, 0.05)),
        Season::Summer => (Color::WHITE, 0.0, rgb(0.2, 0.26, 0.05)),
        Season::Autumn => (rgb(1.5, 1.14, 0.62), 0.55, rgb(0.3, 0.2, 0.06)),
        // Dead stalks.
        Season::Winter => (rgb(1.9, 1.7, 1.45), 0.75, rgb(0.2, 0.18, 0.15)),
    }
}

fn low_plant_material(
    image: &texture::Image,
    (tone, faded, glow): (Color, f32, Color),
    wind: f32,
    reach: f32,
) -> Gd<Material> {
    let mut material = foliage_material(image, glow, wind);
    material.set_shader_parameter("clear_view", &0.0.to_variant());
    material.set_shader_parameter("tone", &tone.to_variant());
    material.set_shader_parameter("faded", &faded.to_variant());
    material.set_shader_parameter("reach", &reach.to_variant());
    material.upcast()
}

fn add_tufts(
    root: &mut Gd<Node3D>,
    plants: &[Plant],
    image: &texture::Image,
    season: Season,
    reach: f32,
) {
    let material = low_plant_material(image, dieback(season), 0.12, reach);
    let mut mesh = ArrayMesh::new_gd();
    add_surface(&mut mesh, &grass_clump(), &material);
    scatter(root, &mesh, plants, reach, 1.0, GRASS_CHUNK);
}

/// Where one plant is drawn, so that it can be changed later.
struct Copy {
    batch: Gd<MultiMesh>,
    index: i32,
}

/// Puts copies of a low plant on the map in chunks. Gives back each plant's
/// copy, in the order of `plants`.
fn scatter(
    root: &mut Gd<Node3D>,
    mesh: &Gd<ArrayMesh>,
    plants: &[Plant],
    reach: f32,
    height: f32,
    size: f32,
) -> Vec<Copy> {
    let mut chunks: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, plant) in plants.iter().enumerate() {
        let key = (
            (plant.pos.x / size).floor() as i32,
            (plant.pos.z / size).floor() as i32,
        );
        chunks.entry(key).or_default().push(i);
    }
    let mut copies: Vec<Option<Copy>> = plants.iter().map(|_| None).collect();
    for members in chunks.values() {
        let places: Vec<_> = members.iter().map(|&i| placement(&plants[i])).collect();
        let batch = Batch {
            mesh,
            from: 0.0,
            // Measured to the middle of the chunk; the shader does the rest.
            to: reach + size * 0.71,
            shadows: ShadowCastingSetting::OFF,
            layers: UNREFLECTED,
        }
        .add(
            root,
            &places,
            None,
            chunk_bounds(members.iter().map(|&i| plants[i].pos), height),
        );
        for (index, &i) in members.iter().enumerate() {
            copies[i] = batch.clone().map(|batch| Copy {
                batch,
                index: index as i32,
            });
        }
    }
    copies.into_iter().flatten().collect()
}

/// The bushes on show, which a car can flatten.
pub struct Undergrowth {
    /// By number among the scenery's shrubs.
    bushes: HashMap<usize, Copy>,
}

impl Undergrowth {
    /// Presses a bush into the ground.
    pub fn flatten(&mut self, shrub: usize) {
        if let Some(Copy { batch, index }) = self.bushes.get_mut(&shrub) {
            let mut place = batch.get_instance_transform(*index);
            place.basis = place.basis * Basis::from_scale(Vector3::new(1.25, 0.16, 1.25));
            batch.set_instance_transform(*index, place);
        }
    }
}

pub fn add_shrubs(
    root: &mut Gd<Node3D>,
    scenery: &Scenery,
    season: Season,
    quality: Quality,
) -> Undergrowth {
    let rgb = Color::from_rgb;
    let mut bushes = HashMap::new();
    for kind in Shrub::ALL {
        let (numbers, plants): (Vec<usize>, Vec<Plant>) = scenery
            .shrubs
            .iter()
            .enumerate()
            .filter(|(_, (shrub, _))| *shrub == kind)
            .map(|(i, (_, plant))| (i, *plant))
            .unzip();
        if plants.is_empty() {
            continue;
        }
        let look = match (kind, season) {
            // Its picture already has the season's colours.
            (Shrub::Bush, Season::Winter) => (Color::WHITE, 0.0, FROSTED_GLOW),
            (Shrub::Bush, Season::Autumn) => (Color::WHITE, 0.0, rgb(0.45, 0.14, 0.03)),
            (Shrub::Bush, _) => (Color::WHITE, 0.0, rgb(0.24, 0.34, 0.05)),
            // It flowers in late summer and is brown for the rest of the year.
            (Shrub::Heather, Season::Spring) => (rgb(0.8, 0.86, 0.6), 0.7, rgb(0.1, 0.12, 0.04)),
            (Shrub::Heather, Season::Autumn) => (rgb(1.1, 0.8, 0.62), 0.45, rgb(0.2, 0.1, 0.06)),
            // Bracken turns the colour of rust.
            (Shrub::Fern, Season::Autumn) => (rgb(1.9, 1.05, 0.42), 0.8, rgb(0.4, 0.18, 0.04)),
            _ => dieback(season),
        };
        let (reach, wind) = match kind {
            Shrub::Bush => (95.0, 0.1),
            Shrub::Reed => (110.0, 0.2),
            Shrub::Fern | Shrub::Heather => (50.0, 0.08),
        };
        let reach = reach * quality.detail_reach();
        let picture = tree::shrub_picture(kind, season);
        let material = low_plant_material(&picture, look, wind, reach);
        let mut mesh = ArrayMesh::new_gd();
        add_surface(&mut mesh, &tree::shrub(kind, season), &material);
        let copies = scatter(root, &mesh, &plants, reach, 2.5, SHRUB_CHUNK);
        if kind == Shrub::Bush {
            bushes.extend(numbers.into_iter().zip(copies));
        }
    }
    Undergrowth { bushes }
}
