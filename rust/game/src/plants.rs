//! Everything that grows: the woods, grass and low plants.

use std::collections::HashMap;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, Material, MultiMesh, MultiMeshInstance3D, ShaderMaterial};
use godot::prelude::*;
use racer_core::glam::{Vec2, Vec3};
use racer_core::scenery::{Plant, Scenery, Shrub, Species, TREE_VARIANTS, Tree};
use racer_core::stock::{self, Woods};
use racer_core::texture;
use racer_core::track::Season;
use racer_core::tree::{self, Detail, grass_clump, picture_cards};

use crate::convert::{self, add_surface, vector};
use crate::effects::UNREFLECTED;
use crate::settings::Quality;

const TREE_CHUNK: f32 = 48.0;
const BACKDROP_CHUNK: f32 = 128.0;
const GRASS_CHUNK: f32 = 24.0;
const SHRUB_CHUNK: f32 = 40.0;
/// How much larger the chunks of far low plants are.
const FAR_CHUNKS: f32 = 3.0;
/// Where near trees hand over to simpler ones, and those to flat pictures, at
/// the highest quality.
const TREE_NEAR: f32 = 62.0;
const TREE_MIDDLE: f32 = 105.0;
/// How far tufts are drawn one by one, and how far as fewer, wider ones.
const GRASS_REACH: (f32, f32) = (55.0, 135.0);
/// Of so many tufts, one is drawn far away, and this much wider.
const GRASS_FEWER: usize = 4;
const GRASS_WIDER: f32 = 2.2;
/// From here on, a tree's shadow is that of its picture.
const SHADOWS_NEAR: f32 = 36.0;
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

/// A box around plants up to this high.
pub fn bounds(plants: impl Iterator<Item = Vec3>, height: f32) -> Aabb {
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

/// Plants the woods.
pub fn add_trees(
    root: &mut Gd<Node3D>,
    scenery: &Scenery,
    woods: &Woods,
    season: Season,
    quality: Quality,
) {
    let winter = season == Season::Winter;
    let snow: f32 = if winter { 0.85 } else { 0.0 };

    let mut near = Vec::new();
    let mut middle = Vec::new();
    for (kind, shapes) in woods.kinds.iter().zip(woods.shapes.chunks(TREE_VARIANTS)) {
        let bark: Gd<Material> = convert::material(Some(&kind.bark), 0.95, 0.0).upcast();
        let evergreen = kind.species.evergreen();
        let wind = if evergreen { 0.18 } else { 0.26 };
        let mut leaves = foliage_material(&kind.sprig, leaf_glow(kind.species, season), wind);
        if evergreen {
            leaves.set_shader_parameter("snow", &snow.to_variant());
        }
        let leaves: Gd<Material> = leaves.upcast();
        for shape in shapes {
            for (tree, list) in [(&shape.near, &mut near), (&shape.middle, &mut middle)] {
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &tree.wood, &bark);
                add_surface(&mut mesh, &tree.leaves, &leaves);
                list.push(mesh);
            }
        }
    }

    let mut far_material = foliage_material(
        &woods.pictures,
        match season {
            Season::Spring => Color::from_rgb(0.12, 0.15, 0.05),
            Season::Summer => Color::from_rgb(0.08, 0.12, 0.03),
            Season::Autumn => Color::from_rgb(0.2, 0.11, 0.03),
            Season::Winter => FROSTED_GLOW,
        },
        0.2,
    );
    far_material.set_shader_parameter("pictures", &(woods.shapes.len() as f32).to_variant());
    let far_material: Gd<Material> = far_material.upcast();
    // One unit card, stretched per tree to its picture's proportions, so that
    // every kind of tree in a chunk is drawn together.
    let mut far = ArrayMesh::new_gd();
    add_surface(&mut far, &picture_cards(Vec2::ONE), &far_material);

    let add_pictures = |root: &mut Gd<Node3D>,
                        trees: &[(usize, Plant)],
                        (from, to): (f32, f32),
                        shadows,
                        bounds| {
        let (places, picture): (Vec<_>, Vec<_>) = trees
            .iter()
            .map(|(kind, plant)| {
                let Vec2 { x: wide, y: tall } = woods.shapes[*kind].extent;
                let place = stretched(plant, Vector3::new(wide, tall, wide));
                (place, *kind as f32)
            })
            .unzip();
        Batch {
            mesh: &far,
            from,
            to,
            shadows,
            layers: 1,
        }
        .add(root, &places, Some(&picture), bounds);
    };
    for trees in tree_chunks(&scenery.backdrop, BACKDROP_CHUNK).values() {
        let bounds = bounds(trees.iter().map(|(_, p)| p.pos), 20.0);
        add_pictures(root, trees, (0.0, 0.0), ShadowCastingSetting::OFF, bounds);
    }
    let chunks = tree_chunks(&scenery.trees, TREE_CHUNK);
    let near_to = TREE_NEAR * quality.detail_reach();
    let middle_to = TREE_MIDDLE * quality.detail_reach();
    for trees in chunks.values() {
        let bounds = bounds(trees.iter().map(|(_, p)| p.pos), 20.0);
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
                    SHADOWS_NEAR,
                    ShadowCastingSetting::SHADOWS_ONLY,
                ),
                batch(&middle[kind], near_to, middle_to, ShadowCastingSetting::OFF),
            ] {
                batch.add(root, &places, None, bounds);
            }
        }
        add_pictures(
            root,
            trees,
            (middle_to, 0.0),
            ShadowCastingSetting::OFF,
            bounds,
        );
        // Shadows end before a tree further away than this could cast one.
        add_pictures(
            root,
            trees,
            (SHADOWS_NEAR, quality.shadow_distance() + TREE_CHUNK),
            ShadowCastingSetting::SHADOWS_ONLY,
            bounds,
        );
    }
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
    let (near, far) = GRASS_REACH;
    let (near, far) = (near * quality.detail_reach(), far * quality.detail_reach());
    for (plants, image) in [
        (
            &scenery.grass,
            stock::grass_tuft as fn() -> &'static texture::Image,
        ),
        (&scenery.flowers, stock::flower_tuft),
    ] {
        let fewer: Vec<Plant> = plants
            .iter()
            .step_by(GRASS_FEWER)
            .map(|plant| Plant {
                scale: plant.scale * 1.15,
                ..*plant
            })
            .collect();
        let mut wide = grass_clump();
        for p in &mut wide.positions {
            *p *= Vec3::new(GRASS_WIDER, 1.0, GRASS_WIDER);
        }
        for (shape, plants, range) in [
            (grass_clump(), plants, (0.0, near)),
            (wide, &fewer, (near, far)),
        ] {
            let material = low_plant_material(image(), dieback(season), 0.12, range);
            let mut mesh = ArrayMesh::new_gd();
            add_surface(&mut mesh, &shape, &material);
            Spread::growing(&mesh, range, 1.0, GRASS_CHUNK).scatter(root, plants);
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
    (starts, reach): (f32, f32),
) -> Gd<Material> {
    let mut material = foliage_material(image, glow, wind);
    material.set_shader_parameter("clear_view", &0.0.to_variant());
    material.set_shader_parameter("tone", &tone.to_variant());
    material.set_shader_parameter("faded", &faded.to_variant());
    material.set_shader_parameter("starts", &starts.to_variant());
    material.set_shader_parameter("reach", &reach.to_variant());
    material.upcast()
}

/// Where one plant is drawn, so that it can be changed later.
pub struct Copy {
    batch: Gd<MultiMesh>,
    index: i32,
}

/// How copies of a low plant are drawn.
pub struct Spread<'a> {
    pub mesh: &'a Gd<ArrayMesh>,
    /// Between these distances from the camera to the middle of a chunk.
    pub from: f32,
    pub to: f32,
    pub height: f32,
    /// Size of a chunk.
    pub chunk: f32,
    pub shadows: ShadowCastingSetting,
}

impl Spread<'_> {
    /// For plants whose shader makes each one grow at the ends of a range.
    fn growing(
        mesh: &Gd<ArrayMesh>,
        (from, to): (f32, f32),
        height: f32,
        chunk: f32,
    ) -> Spread<'_> {
        // Those further away can be drawn more at a time.
        let chunk = if from > 0.0 {
            chunk * FAR_CHUNKS
        } else {
            chunk
        };
        let corner = chunk * 0.71;
        Spread {
            mesh,
            from: (from * 0.7 - corner).max(0.0),
            to: to + corner,
            height,
            chunk,
            shadows: ShadowCastingSetting::OFF,
        }
    }

    /// Puts copies on the map. Gives back each plant's copy, in the order of
    /// `plants`.
    pub fn scatter(&self, root: &mut Gd<Node3D>, plants: &[Plant]) -> Vec<Copy> {
        let mut chunks: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, plant) in plants.iter().enumerate() {
            let key = (
                (plant.pos.x / self.chunk).floor() as i32,
                (plant.pos.z / self.chunk).floor() as i32,
            );
            chunks.entry(key).or_default().push(i);
        }
        let mut copies: Vec<Option<Copy>> = plants.iter().map(|_| None).collect();
        for members in chunks.values() {
            let places: Vec<_> = members.iter().map(|&i| placement(&plants[i])).collect();
            let batch = Batch {
                mesh: self.mesh,
                from: self.from,
                to: self.to,
                shadows: self.shadows,
                layers: UNREFLECTED,
            }
            .add(
                root,
                &places,
                None,
                bounds(members.iter().map(|&i| plants[i].pos), self.height),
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
}

/// The bushes on show, which a car can flatten.
#[derive(Default)]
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
        // How far they are drawn in full, and how far at all.
        let (near, far, wind) = match kind {
            Shrub::Bush => (80.0, 230.0, 0.1),
            Shrub::Reed => (80.0, 230.0, 0.2),
            Shrub::Fern | Shrub::Heather => (50.0, 140.0, 0.08),
        };
        let (near, far) = (near * quality.detail_reach(), far * quality.detail_reach());
        let picture = tree::shrub_picture(kind, season);
        let [copies, _] =
            [(Detail::Near, (0.0, near)), (Detail::Middle, (near, far))].map(|(detail, range)| {
                let material = low_plant_material(&picture, look, wind, range);
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &tree::shrub(kind, season, detail), &material);
                Spread::growing(&mesh, range, 2.5, SHRUB_CHUNK).scatter(root, &plants)
            });
        if kind == Shrub::Bush {
            bushes.extend(numbers.into_iter().zip(copies));
        }
    }
    Undergrowth { bushes }
}
