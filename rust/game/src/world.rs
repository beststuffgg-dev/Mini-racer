//! Builds the visible stage: ground, forest, grass, signs, gates and light.

use std::collections::{BTreeMap, HashMap};

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, GpuParticles3D, Label3D, Material, MeshInstance3D, MultiMesh, MultiMeshInstance3D,
    ShaderMaterial,
};
use godot::prelude::*;
use racer_core::glam::{Affine3A, Quat, Vec2, Vec3};
use racer_core::mesh::{Mesh, UNIT_SQUARE, WHITE};
use racer_core::scenery::{Plant, Scenery, Species, TREE_VARIANTS, Tree};
use racer_core::shade::{Outline, ShadeMap};
use racer_core::smoothstep;
use racer_core::texture;
use racer_core::track::{Lake, Season, Track};
use racer_core::tree::{self, Detail, TreeMesh, grass_clump, picture_cards};

use crate::convert::{self, add_surface, vector};
use crate::effects::{self, Mirror, UNREFLECTED};
use crate::light;
use crate::settings::Quality;

const GROUND_CHUNK: f32 = 64.0;
/// Coarse chunks are drawn this many by this many at once.
const GROUND_GROUP: i32 = 3;
const GROUND_REACH: f32 = 330.0;
const TREE_CHUNK: f32 = 48.0;
const BACKDROP_CHUNK: f32 = 128.0;
const GRASS_CHUNK: f32 = 24.0;
/// Where near trees hand over to simpler ones, and those to flat pictures, at
/// the highest quality.
const TREE_NEAR: f32 = 62.0;
const TREE_MIDDLE: f32 = 105.0;
const GRASS_VISIBLE: f32 = 55.0;
const FROSTED_GLOW: Color = Color::from_rgb(0.05, 0.06, 0.09);

pub struct World {
    pub root: Gd<Node3D>,
    pub mirror: Option<Mirror>,
    pub falling: Option<Gd<GpuParticles3D>>,
    pub signs: Vec<Gd<MeshInstance3D>>,
}

impl World {
    pub fn build(track: &Track, scenery: &Scenery, quality: Quality) -> World {
        let season = track.season;
        let mut root = Node3D::new_alloc();
        root.set_name("World");
        let environment = light::add_light(&mut root, season, quality);
        let outlines = add_trees(&mut root, scenery, season, quality);
        let mut ground = ground_material(season);
        shade_ground(&mut ground, track, scenery, &outlines, quality);
        add_ground(&mut root, track, scenery, &ground.upcast());
        add_grass(&mut root, scenery, season, quality);
        add_gate(&mut root, track, track.start + 4.0, "START");
        add_gate(&mut root, track, track.finish, "FINISH");
        let signs = add_signs(&mut root, scenery);
        let mirror = track.lake.and_then(|lake| {
            let surface = add_lake(&mut root, &lake, season, quality);
            let centre = Vector3::new(lake.centre.x, lake.level + 0.02, lake.centre.y);
            Mirror::new(&surface, &environment, centre, lake.radius * 1.4, quality)
        });
        if let Some(mirror) = &mirror {
            root.add_child(&mirror.root);
        }
        let falling = effects::falling(season, quality);
        if let Some(falling) = &falling {
            root.add_child(falling);
        }
        World {
            root,
            mirror,
            falling,
            signs,
        }
    }
}

/// The lake's surface and its material.
fn add_lake(
    root: &mut Gd<Node3D>,
    lake: &Lake,
    season: Season,
    quality: Quality,
) -> Gd<ShaderMaterial> {
    let mut mesh = Mesh::default();
    const AROUND: usize = 72;
    const RINGS: usize = 6;
    let level = lake.level + 0.02;
    for ring in 0..=RINGS {
        let share = ring as f32 / RINGS as f32;
        for k in 0..=AROUND {
            let angle = k as f32 / AROUND as f32 * std::f32::consts::TAU;
            // A little past the shore, so the edge is under the bank.
            let out = Vec2::from_angle(angle) * (lake.shore(angle) + 0.8) * share;
            let at = lake.centre + out;
            mesh.vertex(
                Vec3::new(at.x, level, at.y),
                Vec3::Y,
                Vec2::new(share, 0.0),
                WHITE,
            );
        }
    }
    let row = AROUND as u32 + 1;
    for ring in 0..RINGS as u32 {
        for k in 0..AROUND as u32 {
            let a = ring * row + k;
            mesh.indices
                .extend([a, a + row, a + row + 1, a, a + row + 1, a + 1]);
        }
    }

    let mut material = match season {
        Season::Winter => {
            let mut ice = convert::shader_material("res://shaders/ice.gdshader");
            for (name, image) in [
                ("marks", texture::ice_marks()),
                ("snow_normal", texture::snow().normal),
            ] {
                ice.set_shader_parameter(name, &convert::texture(&image).to_variant());
            }
            ice
        }
        Season::Spring | Season::Summer | Season::Autumn => {
            let mut water = convert::shader_material("res://shaders/water.gdshader");
            let clear = f32::from(u8::from(quality != Quality::Low));
            water.set_shader_parameter("clear", &clear.to_variant());
            water
        }
    };
    material.set_shader_parameter(
        "noise_map",
        &convert::texture(&texture::noise_map()).to_variant(),
    );
    let mut shape = ArrayMesh::new_gd();
    add_surface(&mut shape, &mesh, &material.clone().upcast());
    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(&shape);
    node.set_layer_mask(UNREFLECTED);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    root.add_child(&node);
    material
}

/// Hands the ground a map of the trees' shadows, for where real ones end.
fn shade_ground(
    ground: &mut Gd<ShaderMaterial>,
    track: &Track,
    scenery: &Scenery,
    outlines: &[Outline],
    quality: Quality,
) {
    let (to_sun, tone) = light::sunlight(track.season);
    let map = ShadeMap::cast(track, &scenery.trees, outlines, to_sun);
    let area = Vector4::new(
        map.corner.x,
        map.corner.y,
        1.0 / map.width as f32,
        1.0 / map.height as f32,
    );
    let end = quality.shadow_distance();
    let fade = Vector2::new(end * light::SHADOW_FADE, end);
    for (name, value) in [
        (
            "shade_map",
            convert::grey_texture(&map.light, map.width).to_variant(),
        ),
        ("shade_area", area.to_variant()),
        ("shade_fade", fade.to_variant()),
        ("shade_tone", tone.to_variant()),
    ] {
        ground.set_shader_parameter(name, &value);
    }
}

fn ground_material(season: Season) -> Gd<ShaderMaterial> {
    if season == Season::Winter {
        let mut material = convert::shader_material("res://shaders/snow.gdshader");
        let snow = texture::snow();
        for (name, image) in [
            ("snow_colour", &snow.colour),
            ("snow_normal", &snow.normal),
            ("noise_map", &texture::noise_map()),
        ] {
            material.set_shader_parameter(name, &convert::texture(image).to_variant());
        }
        return material;
    }
    let mut material = convert::shader_material("res://shaders/ground.gdshader");
    let mut set = |name: &str, image: &texture::Image| {
        material.set_shader_parameter(name, &convert::texture(image).to_variant());
    };
    for (name, ground) in [
        ("gravel", texture::gravel()),
        ("tarmac", texture::tarmac()),
        ("meadow", texture::meadow()),
    ] {
        set(&format!("{name}_colour"), &ground.colour);
        set(&format!("{name}_normal"), &ground.normal);
    }
    set("noise_map", &texture::noise_map());
    if season == Season::Autumn {
        set("fallen", &texture::fallen_leaves());
    }
    let (grass, wet, leafy) = match season {
        Season::Spring => (Color::from_rgb(0.95, 1.22, 0.78), 1.0f32, 0.0f32),
        Season::Autumn => (Color::from_rgb(1.32, 0.98, 0.66), 0.35, 1.0),
        _ => (Color::WHITE, 0.0, 0.0),
    };
    material.set_shader_parameter("grass_tone", &grass.to_variant());
    material.set_shader_parameter("wet", &wet.to_variant());
    material.set_shader_parameter("leafy", &leafy.to_variant());
    let canopy = match season {
        Season::Spring => Color::from_rgb(0.1, 0.17, 0.045),
        Season::Autumn => Color::from_rgb(0.2, 0.11, 0.035),
        _ => Color::from_rgb(0.05, 0.095, 0.03),
    };
    material.set_shader_parameter("canopy", &canopy.to_variant());
    material
}

/// Light reaching the ground: darker beside a trunk.
fn openness(scenery: &Scenery, x: f32, z: f32) -> f32 {
    scenery
        .obstacles_near(x, z)
        .map(|o| smoothstep(0.2, 2.6, o.centre.distance(Vec2::new(x, z))))
        .fold(1.0, |light: f32, near| light * (0.55 + 0.45 * near))
        .max(0.4)
}

/// Square of ground made of `cells` by `cells` tiles.
fn ground_mesh(
    track: &Track,
    scenery: &Scenery,
    corner: Vec2,
    size: f32,
    cells: usize,
    drop: f32,
) -> Mesh {
    let step = size / cells as f32;
    let across = cells + 3;
    // One extra row all round, to work out slopes at the edges.
    let samples: Vec<_> = (0..across * across)
        .map(|i| {
            let x = corner.x + (i % across) as f32 * step - step;
            let z = corner.y + (i / across) as f32 * step - step;
            (x, z, track.ground(x, z))
        })
        .collect();
    let height = |x: usize, z: usize| samples[z * across + x].2.height;

    let mut mesh = Mesh::default();
    for z in 1..=cells + 1 {
        for x in 1..=cells + 1 {
            let (px, pz, ground) = samples[z * across + x];
            let normal = Vec3::new(
                height(x - 1, z) - height(x + 1, z),
                2.0 * step,
                height(x, z - 1) - height(x, z + 1),
            );
            // Out of sight below the ice or water.
            let sunk = match track.season {
                Season::Winter => 0.5 * ground.lake,
                _ => 0.0,
            };
            mesh.vertex(
                Vec3::new(px, ground.height - drop - sunk, pz),
                normal.normalize(),
                Vec2::new(ground.distance, ground.half_width),
                [
                    ground.tarmac,
                    ground.dirt,
                    scenery.forest(px, pz),
                    match track.season {
                        Season::Winter => openness(scenery, px, pz),
                        _ => ground.cover,
                    },
                ],
            );
        }
    }
    let row = cells as u32 + 1;
    for z in 0..cells as u32 {
        for x in 0..cells as u32 {
            let a = z * row + x;
            mesh.indices
                .extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
        }
    }
    mesh
}

/// A piece of ground to be made: its corner, how many tiles, and how low.
struct Piece {
    /// Pieces of one group are drawn together.
    group: (i32, i32, bool),
    corner: Vec2,
    cells: usize,
    drop: f32,
}

fn add_ground(root: &mut Gd<Node3D>, track: &Track, scenery: &Scenery, material: &Gd<Material>) {
    let mut add = |mesh: &Mesh| {
        let mut shape = ArrayMesh::new_gd();
        add_surface(&mut shape, mesh, material);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&shape);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        root.add_child(&node);
    };

    let (low, high) = track.bounds();
    let from = ((low - GROUND_REACH) / GROUND_CHUNK).floor().as_ivec2();
    let to = ((high + GROUND_REACH) / GROUND_CHUNK).ceil().as_ivec2();
    let mut pieces = Vec::new();
    for cx in from.x..to.x {
        for cz in from.y..to.y {
            let corner = Vec2::new(cx as f32, cz as f32) * GROUND_CHUNK;
            let middle = corner + GROUND_CHUNK / 2.0;
            let away = track
                .points
                .iter()
                .step_by(3)
                .map(|p| (Vec2::new(p.pos.x, p.pos.z) - middle).abs().max_element())
                .fold(f32::MAX, f32::min)
                - GROUND_CHUNK / 2.0;
            if away < 24.0 {
                pieces.push(Piece {
                    group: (cx, cz, true),
                    corner,
                    cells: 32,
                    drop: 0.0,
                });
            } else if away < GROUND_REACH {
                let distant = away > 110.0;
                pieces.push(Piece {
                    group: (
                        cx.div_euclid(GROUND_GROUP),
                        cz.div_euclid(GROUND_GROUP),
                        false,
                    ),
                    corner,
                    cells: if distant { 4 } else { 8 },
                    // So its coarse edge tucks under finer ground.
                    drop: if distant { 0.6 } else { 0.12 },
                });
            }
        }
    }
    let meshes = side_by_side(&pieces, |piece| {
        let Piece {
            corner,
            cells,
            drop,
            ..
        } = *piece;
        ground_mesh(track, scenery, corner, GROUND_CHUNK, cells, drop)
    });
    let mut groups: BTreeMap<_, Mesh> = BTreeMap::new();
    for (piece, mesh) in pieces.iter().zip(&meshes) {
        let group = groups.entry(piece.group).or_default();
        group.append(mesh, Affine3A::IDENTITY);
    }
    for mesh in groups.values() {
        add(mesh);
    }

    // Rough hills to the horizon, below everything else.
    let margin = 900.0;
    let size = (high - low).max_element() + margin * 2.0;
    let corner = (low + high) / 2.0 - size / 2.0;
    add(&ground_mesh(
        track,
        scenery,
        corner,
        size,
        (size / 60.0) as usize,
        5.0,
    ));
}

/// Works through `items` on every processor core, keeping their order.
fn side_by_side<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let share = items.len().div_ceil(cores).max(1);
    std::thread::scope(|scope| {
        let threads: Vec<_> = items
            .chunks(share)
            .map(|some| scope.spawn(|| some.iter().map(&work).collect::<Vec<_>>()))
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("ground can always be made"))
            .collect()
    })
}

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
    ) {
        if places.is_empty() {
            return;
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
        (Species::Spruce, _) => rgb(0.05, 0.1, 0.03),
        (Species::Cherry, Season::Spring) => rgb(0.42, 0.32, 0.34),
        (_, Season::Spring) => rgb(0.34, 0.46, 0.07),
        (Species::Oak, Season::Autumn) => rgb(0.5, 0.22, 0.03),
        (Species::Birch, Season::Autumn) => rgb(0.6, 0.42, 0.05),
        (Species::Cherry, Season::Autumn) => rgb(0.55, 0.12, 0.03),
        _ => rgb(0.26, 0.36, 0.05),
    }
}

/// Plants the woods. Returns every kind of tree's outline, for its shadow.
fn add_trees(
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
        let wind = if species == Species::Spruce {
            0.18
        } else {
            0.26
        };
        let mut leaves = foliage_material(&sprig, leaf_glow(species, season), wind);
        if species == Species::Spruce {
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

fn add_grass(root: &mut Gd<Node3D>, scenery: &Scenery, season: Season, quality: Quality) {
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

fn add_tufts(
    root: &mut Gd<Node3D>,
    plants: &[Plant],
    image: &texture::Image,
    season: Season,
    reach: f32,
) {
    let rgb = Color::from_rgb;
    // Tint, how much of the green is gone, and light through the blades.
    let (tone, faded, glow) = match season {
        Season::Spring => (rgb(1.0, 1.14, 0.84), 0.0f32, rgb(0.2, 0.3, 0.05)),
        Season::Summer => (Color::WHITE, 0.0, rgb(0.2, 0.26, 0.05)),
        Season::Autumn => (rgb(1.5, 1.14, 0.62), 0.55, rgb(0.3, 0.2, 0.06)),
        // Dead stalks.
        Season::Winter => (rgb(1.9, 1.7, 1.45), 0.75, rgb(0.2, 0.18, 0.15)),
    };
    let mut material = foliage_material(image, glow, 0.12);
    material.set_shader_parameter("clear_view", &0.0.to_variant());
    material.set_shader_parameter("tone", &tone.to_variant());
    material.set_shader_parameter("faded", &faded.to_variant());
    material.set_shader_parameter("reach", &reach.to_variant());
    let mut mesh = ArrayMesh::new_gd();
    add_surface(&mut mesh, &grass_clump(), &material.upcast());

    let mut chunks: HashMap<(i32, i32), Vec<Plant>> = HashMap::new();
    for plant in plants {
        let key = (
            (plant.pos.x / GRASS_CHUNK).floor() as i32,
            (plant.pos.z / GRASS_CHUNK).floor() as i32,
        );
        chunks.entry(key).or_default().push(*plant);
    }
    for plants in chunks.values() {
        Batch {
            mesh: &mesh,
            from: 0.0,
            // Measured to the middle of the chunk; the shader does the rest.
            to: reach + GRASS_CHUNK * 0.71,
            shadows: ShadowCastingSetting::OFF,
            layers: UNREFLECTED,
        }
        .add(
            root,
            &plants.iter().map(placement).collect::<Vec<_>>(),
            None,
            chunk_bounds(plants.iter().map(|p| p.pos), 1.0),
        );
    }
}

fn add_signs(root: &mut Gd<Node3D>, scenery: &Scenery) -> Vec<Gd<MeshInstance3D>> {
    let mut board_material = convert::material(Some(&texture::arrow_board()), 0.6, 0.0);
    board_material.set_texture_filter(
        godot::classes::base_material_3d::TextureFilter::NEAREST_WITH_MIPMAPS_ANISOTROPIC,
    );
    let board_material: Gd<Material> = board_material.upcast();
    let post_material: Gd<Material> = convert::material(None, 0.8, 0.0).upcast();

    let shapes = [false, true].map(|right| {
        let (mut board, mut posts) = (Mesh::default(), Mesh::default());
        let mut uv = UNIT_SQUARE;
        if !right {
            uv.iter_mut().for_each(|uv| uv.x = 1.0 - uv.x);
        }
        let corner = |x: f32, y: f32| Vec3::new(x * 0.7, 0.95 + y * 0.35, 0.03);
        let face = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        board.quad(face, uv, WHITE, Vec3::Z);
        posts.cuboid(
            Vec3::new(0.0, 0.95, 0.0),
            Vec3::new(1.4, 0.7, 0.04),
            Quat::IDENTITY,
            [0.5, 0.5, 0.48, 1.0],
        );
        for x in [-0.45, 0.45] {
            posts.cuboid(
                Vec3::new(x, 0.35, -0.03),
                Vec3::new(0.07, 1.0, 0.07),
                Quat::IDENTITY,
                [0.42, 0.33, 0.24, 1.0],
            );
        }
        let mut mesh = ArrayMesh::new_gd();
        add_surface(&mut mesh, &board, &board_material);
        add_surface(&mut mesh, &posts, &post_material);
        mesh
    });

    scenery
        .signs
        .iter()
        .map(|sign| {
            let mut node = MeshInstance3D::new_alloc();
            node.set_mesh(&shapes[usize::from(sign.points_right)]);
            node.set_position(vector(sign.pos));
            node.set_rotation(Vector3::new(0.0, sign.turn, 0.0));
            root.add_child(&node);
            node
        })
        .collect()
}

/// Banner across the road.
fn add_gate(root: &mut Gd<Node3D>, track: &Track, s: f32, text: &str) {
    let point = track.at(s);
    let half = point.half_width + 1.1;
    let red = [0.8, 0.13, 0.08, 1.0];
    let mut mesh = Mesh::default();
    for side in [-half, half] {
        let foot = point.pos + point.right() * side;
        let drop = track.height(foot.x, foot.z) - point.pos.y;
        mesh.cuboid(
            Vec3::new(side, 2.1 + drop / 2.0, 0.0),
            Vec3::new(0.35, 4.4 - drop, 0.35),
            Quat::IDENTITY,
            red,
        );
    }
    mesh.cuboid(
        Vec3::new(0.0, 4.6, 0.0),
        Vec3::new(half * 2.0 + 0.6, 0.95, 0.3),
        Quat::IDENTITY,
        red,
    );
    // Chequered edge.
    let squares = (half * 2.0 / 0.25) as i32;
    for k in 0..squares {
        for row in 0..2 {
            let shade = if (k + row) % 2 == 0 { 0.95 } else { 0.05 };
            mesh.cuboid(
                Vec3::new(
                    -half + 0.125 + k as f32 * 0.25,
                    4.02 - row as f32 * 0.12,
                    0.0,
                ),
                Vec3::new(0.25, 0.12, 0.26),
                Quat::IDENTITY,
                [shade, shade, shade, 1.0],
            );
        }
    }
    let mut placed = Mesh::default();
    placed.append(&mesh, Affine3A::IDENTITY);
    let mut shape = ArrayMesh::new_gd();
    add_surface(
        &mut shape,
        &placed,
        &convert::material(None, 0.7, 0.0).upcast(),
    );

    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(&shape);
    node.set_position(vector(point.pos));
    node.set_rotation(Vector3::new(0.0, -point.heading, 0.0));
    let mut label = Label3D::new_alloc();
    label.set_text(text);
    label.set_font_size(160);
    label.set_pixel_size(0.0048);
    label.set_position(Vector3::new(0.0, 4.6, 0.17));
    label.set_outline_size(0);
    if let Some(font) = crate::hud::font() {
        label.set_font(&font);
    }
    node.add_child(&label);
    root.add_child(&node);
}
