//! Builds the visible stage: ground, forest, grass, signs, gates and light.

use std::collections::HashMap;

use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::image::Format;
use godot::classes::light_3d::Param as LightParam;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::rendering_server::ShadowQuality;
use godot::classes::{
    ArrayMesh, DirectionalLight3D, Environment, GpuParticles3D, Image, ImageTexture3D, Label3D,
    Material, MeshInstance3D, MultiMesh, MultiMeshInstance3D, RenderingServer, ShaderMaterial, Sky,
    WorldEnvironment, directional_light_3d, geometry_instance_3d,
};
use godot::prelude::*;
use racer_core::glam::{Affine3A, Quat, Vec2, Vec3};
use racer_core::mesh::{Mesh, UNIT_SQUARE, WHITE};
use racer_core::scenery::{Plant, Scenery, Species, TREE_VARIANTS};
use racer_core::smoothstep;
use racer_core::texture;
use racer_core::track::{Lake, Season, Track};
use racer_core::tree::{self, Detail, TreeMesh, grass_clump, picture_cards};

use crate::convert::{self, add_surface, vector};
use crate::effects::{self, Mirror, UNREFLECTED};
use crate::settings::Quality;

const GROUND_CHUNK: f32 = 64.0;
const GROUND_REACH: f32 = 190.0;
const TREE_CHUNK: f32 = 48.0;
const GRASS_CHUNK: f32 = 24.0;
/// Where near trees hand over to simpler ones, and those to flat pictures.
const TREE_NEAR: f32 = 62.0;
const TREE_MIDDLE: f32 = 125.0;
const GRASS_VISIBLE: f32 = 55.0;
const FROSTED_GLOW: Color = Color::from_rgb(0.05, 0.06, 0.09);

pub struct World {
    pub root: Gd<Node3D>,
    pub mirror: Option<Mirror>,
    pub snowfall: Option<Gd<GpuParticles3D>>,
    pub signs: Vec<Gd<MeshInstance3D>>,
}

impl World {
    pub fn build(track: &Track, scenery: &Scenery, quality: Quality) -> World {
        let season = track.season;
        let mut root = Node3D::new_alloc();
        root.set_name("World");
        let environment = add_light(&mut root, season, quality);
        add_ground(&mut root, track, scenery);
        add_trees(&mut root, scenery, season);
        add_grass(&mut root, scenery, season);
        add_gate(&mut root, track, track.start + 4.0, "START");
        add_gate(&mut root, track, track.finish, "FINISH");
        let signs = add_signs(&mut root, scenery);
        let mirror = track.lake.and_then(|lake| {
            let surface = add_lake(&mut root, &lake, season, quality);
            let centre = Vector3::new(lake.centre.x, lake.level + 0.02, lake.centre.y);
            Mirror::new(&surface, &environment, centre, quality)
        });
        if let Some(mirror) = &mirror {
            root.add_child(&mirror.root);
        }
        let snowfall = effects::snowfall(season, quality);
        if let Some(snowfall) = &snowfall {
            root.add_child(snowfall);
        }
        World {
            root,
            mirror,
            snowfall,
            signs,
        }
    }
}

/// Colours and strengths of the sky and sun.
struct Light {
    zenith: Color,
    horizon: Color,
    ground: Color,
    sun_glow: Color,
    dusk: f32,
    cloud_light: Color,
    cloud_dark: Color,
    sun: Color,
    sun_energy: f32,
    /// Degrees above the horizon, then around.
    sun_at: (f32, f32),
    bounce: Color,
    ambient: f32,
    exposure: f32,
    fog: Color,
    fog_density: f32,
}

impl Light {
    fn of(season: Season) -> Light {
        let rgb = Color::from_rgb;
        match season {
            Season::Summer => Light {
                zenith: rgb(0.16, 0.36, 0.72),
                horizon: rgb(0.68, 0.79, 0.88),
                ground: rgb(0.2, 0.23, 0.15),
                sun_glow: rgb(1.0, 0.78, 0.5),
                dusk: 0.0,
                cloud_light: rgb(1.0, 0.98, 0.95),
                cloud_dark: rgb(0.66, 0.71, 0.79),
                sun: rgb(1.0, 0.93, 0.8),
                sun_energy: 1.35,
                sun_at: (38.0, 132.0),
                bounce: rgb(0.62, 0.58, 0.46),
                ambient: 1.1,
                exposure: 1.05,
                fog: rgb(0.63, 0.72, 0.8),
                fog_density: 0.0026,
            },
            // A clear winter evening with the sun about to set.
            Season::Winter => Light {
                zenith: rgb(0.13, 0.24, 0.42),
                horizon: rgb(0.56, 0.58, 0.66),
                ground: rgb(0.44, 0.47, 0.52),
                sun_glow: rgb(1.0, 0.55, 0.24),
                dusk: 0.85,
                cloud_light: rgb(0.95, 0.72, 0.58),
                cloud_dark: rgb(0.38, 0.41, 0.52),
                sun: rgb(1.0, 0.7, 0.42),
                sun_energy: 1.9,
                sun_at: (11.0, 148.0),
                bounce: rgb(0.56, 0.62, 0.72),
                ambient: 0.95,
                exposure: 1.0,
                fog: rgb(0.54, 0.56, 0.64),
                fog_density: 0.0042,
            },
        }
    }
}

/// The season's colour grade as a table that Godot can look colours up in.
fn grade_table(season: Season) -> Gd<ImageTexture3D> {
    const N: i32 = 16;
    let level = |k: i32| k as f32 / (N - 1) as f32;
    let slices: Array<Gd<Image>> = (0..N)
        .map(|b| {
            let picture = texture::Image::paint(N as usize, N as usize, |r, g| {
                let colour = Vec3::new(level(r as i32), level(g as i32), level(b));
                let out = texture::grade(season, colour);
                [out.x, out.y, out.z, 1.0]
            });
            let mut image = convert::image(&picture);
            image.convert(Format::RGB8);
            image
        })
        .collect();
    let mut table = ImageTexture3D::new_gd();
    let result = table.create(Format::RGB8, N, N, N, false, &slices);
    if result != godot::global::Error::OK {
        godot_error!("Could not make the colour table: {result:?}");
    }
    table
}

fn add_light(root: &mut Gd<Node3D>, season: Season, quality: Quality) -> Gd<Environment> {
    let light = Light::of(season);
    let desktop = Quality::desktop_renderer();
    let mut sky_material = convert::shader_material("res://shaders/sky.gdshader");
    for (name, value) in [
        (
            "noise_map",
            convert::texture(&texture::noise_map()).to_variant(),
        ),
        ("zenith", light.zenith.to_variant()),
        ("horizon", light.horizon.to_variant()),
        ("ground", light.ground.to_variant()),
        ("sun_glow", light.sun_glow.to_variant()),
        ("dusk", light.dusk.to_variant()),
        ("cloud_light", light.cloud_light.to_variant()),
        ("cloud_dark", light.cloud_dark.to_variant()),
    ] {
        sky_material.set_shader_parameter(name, &value);
    }
    let mut sky = Sky::new_gd();
    sky.set_material(&sky_material);

    let mut environment = Environment::new_gd();
    environment.set_background(BgMode::SKY);
    environment.set_sky(&sky);
    environment.set_ambient_source(AmbientSource::SKY);
    environment.set_ambient_light_energy(light.ambient);
    // Bounced light from the ground evens out the colour of the shade.
    environment.set_ambient_light_color(light.bounce);
    environment.set_ambient_light_sky_contribution(0.62);
    environment.set_tonemapper(ToneMapper::ACES);
    environment.set_tonemap_exposure(light.exposure);
    // The phone renderer needs this at 2 or less.
    environment.set_tonemap_white(2.0);
    environment.set_fog_enabled(true);
    environment.set_fog_light_color(light.fog);
    environment.set_fog_density(light.fog_density);
    environment.set_fog_sun_scatter(0.15);
    environment.set_fog_sky_affect(0.0);
    environment.set_adjustment_enabled(true);
    environment.set_adjustment_color_correction(&grade_table(season));
    if season == Season::Winter && quality != Quality::Low {
        // Lamps spill a little light into the lens.
        environment.set_glow_enabled(true);
        environment.set_glow_intensity(0.5);
        environment.set_glow_bloom(0.02);
        environment.set_glow_hdr_bleed_threshold(1.1);
    }
    if desktop && quality != Quality::Low {
        environment.set_ssao_enabled(true);
        environment.set_ssao_radius(1.4);
        environment.set_ssao_intensity(1.6);
    }
    if desktop && quality == Quality::High && season == Season::Winter {
        environment.set_volumetric_fog_enabled(true);
        environment.set_volumetric_fog_density(0.011);
        environment.set_volumetric_fog_albedo(Color::from_rgb(0.85, 0.9, 1.0));
        environment.set_volumetric_fog_length(70.0);
        environment.set_volumetric_fog_ambient_inject(0.25);
        environment.set_volumetric_fog_sky_affect(0.0);
    }
    let mut holder = WorldEnvironment::new_alloc();
    holder.set_environment(&environment);
    root.add_child(&holder);

    let mut sun = DirectionalLight3D::new_alloc();
    let (above, around) = light.sun_at;
    sun.set_rotation_degrees(Vector3::new(-above, around, 0.0));
    sun.set_color(light.sun);
    sun.set_param(LightParam::ENERGY, light.sun_energy);
    sun.set_shadow(true);
    sun.set_shadow_mode(directional_light_3d::ShadowMode::PARALLEL_2_SPLITS);
    sun.set_param(LightParam::SHADOW_MAX_DISTANCE, quality.shadow_distance());
    sun.set_param(LightParam::SHADOW_SPLIT_1_OFFSET, 0.22);
    sun.set_param(LightParam::SHADOW_BLUR, 1.4);
    if season == Season::Winter {
        // Light this flat would speckle the ground with its own shadow.
        sun.set_param(LightParam::SHADOW_NORMAL_BIAS, 4.5);
        sun.set_param(LightParam::SHADOW_BIAS, 0.16);
    }
    if desktop && quality == Quality::High {
        // Wider and smoother. A sun with a real size would be softer still,
        // but loses the long shadows of a low sun.
        sun.set_param(LightParam::SHADOW_BLUR, 2.4);
        RenderingServer::singleton()
            .directional_soft_shadow_filter_set_quality(ShadowQuality::SOFT_HIGH);
    }
    root.add_child(&sun);
    environment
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
        Season::Summer => {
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
    node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
    root.add_child(&node);
    material
}

fn ground_material(season: Season) -> Gd<Material> {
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
        return material.upcast();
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
    material.upcast()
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
                Season::Summer => 0.0,
                Season::Winter => 0.5 * ground.lake,
            };
            mesh.vertex(
                Vec3::new(px, ground.height - drop - sunk, pz),
                normal.normalize(),
                Vec2::new(ground.distance, ground.half_width),
                [
                    ground.tarmac,
                    ground.dirt,
                    scenery.forest(px, pz),
                    openness(scenery, px, pz),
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

fn add_ground(root: &mut Gd<Node3D>, track: &Track, scenery: &Scenery) {
    let material = ground_material(track.season);
    let mut add = |mesh: &Mesh| {
        let mut shape = ArrayMesh::new_gd();
        add_surface(&mut shape, mesh, &material);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&shape);
        node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        root.add_child(&node);
    };

    let (low, high) = track.bounds();
    let from = ((low - GROUND_REACH) / GROUND_CHUNK).floor().as_ivec2();
    let to = ((high + GROUND_REACH) / GROUND_CHUNK).ceil().as_ivec2();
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
                add(&ground_mesh(track, scenery, corner, GROUND_CHUNK, 32, 0.0));
            } else if away < GROUND_REACH {
                // Slightly low, so its coarse edge tucks under finer ground.
                add(&ground_mesh(track, scenery, corner, GROUND_CHUNK, 8, 0.12));
            }
        }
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

fn placement(plant: &Plant) -> Transform3D {
    let basis = Basis::from_axis_angle(Vector3::UP, plant.turn).scaled(Vector3::splat(plant.scale));
    Transform3D::new(basis, vector(plant.pos))
}

/// Copies of one mesh, drawn together and only between two distances.
struct Batch<'a> {
    mesh: &'a Gd<ArrayMesh>,
    from: f32,
    to: f32,
    shadows: bool,
    layers: u32,
}

impl Batch<'_> {
    /// `pictures` picks each copy's image when they share a texture strip.
    fn add(&self, root: &mut Gd<Node3D>, plants: &[Plant], pictures: Option<&[f32]>, bounds: Aabb) {
        if plants.is_empty() {
            return;
        }
        let mut copies = MultiMesh::new_gd();
        copies.set_transform_format(TransformFormat::TRANSFORM_3D);
        copies.set_use_custom_data(pictures.is_some());
        copies.set_mesh(self.mesh);
        copies.set_instance_count(plants.len() as i32);
        for (i, plant) in plants.iter().enumerate() {
            copies.set_instance_transform(i as i32, placement(plant));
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
        if !self.shadows {
            node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        }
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

fn species_index(species: Species) -> usize {
    match species {
        Species::Spruce => 0,
        Species::Oak => 1,
    }
}

fn add_trees(root: &mut Gd<Node3D>, scenery: &Scenery, season: Season) {
    let winter = season == Season::Winter;
    let snow: f32 = if winter { 0.85 } else { 0.0 };
    let bark = texture::bark();
    let mut bark_material = convert::material(Some(&bark.colour.clone().opaque()), 0.95, 0.0);
    bark_material.set_feature(
        godot::classes::base_material_3d::Feature::NORMAL_MAPPING,
        false,
    );
    let bark_image = bark.colour.opaque();
    let bark_material: Gd<Material> = bark_material.upcast();

    let mut near = Vec::new();
    let mut middle = Vec::new();
    let mut pictures = Vec::new();
    let mut extents = Vec::new();
    for (species, glow, wind) in [
        (Species::Spruce, Color::from_rgb(0.05, 0.1, 0.03), 0.18),
        (Species::Oak, Color::from_rgb(0.26, 0.36, 0.05), 0.26),
    ] {
        let sprig = tree::sprig(species, season);
        let glow = if winter { FROSTED_GLOW } else { glow };
        let mut leaves = foliage_material(&sprig, glow, wind);
        if species == Species::Spruce {
            leaves.set_shader_parameter("snow", &snow.to_variant());
        }
        let leaves: Gd<Material> = leaves.upcast();
        for variant in 0..TREE_VARIANTS {
            for (detail, list) in [(Detail::Near, &mut near), (Detail::Middle, &mut middle)] {
                let tree = TreeMesh::grow(species, variant, detail, season);
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &tree.wood, &bark_material);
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
        if winter {
            FROSTED_GLOW
        } else {
            Color::from_rgb(0.08, 0.12, 0.03)
        },
        0.2,
    );
    far_material.set_shader_parameter("pictures", &(pictures.len() as f32).to_variant());
    let far_material: Gd<Material> = far_material.upcast();
    // One unit card, stretched per tree to its picture's proportions.
    let far: Vec<Gd<ArrayMesh>> = extents
        .iter()
        .map(|extent| {
            let mut mesh = ArrayMesh::new_gd();
            add_surface(&mut mesh, &picture_cards(*extent), &far_material);
            mesh
        })
        .collect();

    let mut chunks: HashMap<(i32, i32), Vec<(usize, Plant)>> = HashMap::new();
    for tree in &scenery.trees {
        let kind = species_index(tree.species) * TREE_VARIANTS + tree.variant;
        let pos = tree.plant.pos;
        let key = (
            (pos.x / TREE_CHUNK).floor() as i32,
            (pos.z / TREE_CHUNK).floor() as i32,
        );
        chunks.entry(key).or_default().push((kind, tree.plant));
    }
    for trees in chunks.values() {
        let bounds = chunk_bounds(trees.iter().map(|(_, p)| p.pos), 20.0);
        for kind in 0..near.len() {
            let plants: Vec<Plant> = trees
                .iter()
                .filter(|(k, _)| *k == kind)
                .map(|(_, plant)| *plant)
                .collect();
            let batch = |mesh, from, to, shadows| Batch {
                mesh,
                from,
                to,
                shadows,
                layers: 1,
            };
            batch(&near[kind], 0.0, TREE_NEAR, true).add(root, &plants, None, bounds);
            batch(&middle[kind], TREE_NEAR, TREE_MIDDLE, true).add(root, &plants, None, bounds);
            let picture = vec![kind as f32; plants.len()];
            batch(&far[kind], TREE_MIDDLE, 0.0, false).add(root, &plants, Some(&picture), bounds);
        }
    }
}

fn add_grass(root: &mut Gd<Node3D>, scenery: &Scenery, season: Season) {
    let mut material = foliage_material(
        &texture::grass_tuft(),
        Color::from_rgb(0.2, 0.26, 0.05),
        0.12,
    );
    material.set_shader_parameter("clear_view", &0.0.to_variant());
    if season == Season::Winter {
        // Dead stalks.
        material.set_shader_parameter("tone", &Color::from_rgb(1.9, 1.7, 1.45).to_variant());
        material.set_shader_parameter("faded", &0.75.to_variant());
        material.set_shader_parameter("glow", &Color::from_rgb(0.2, 0.18, 0.15).to_variant());
    }
    let mut mesh = ArrayMesh::new_gd();
    add_surface(&mut mesh, &grass_clump(), &material.upcast());

    let mut chunks: HashMap<(i32, i32), Vec<Plant>> = HashMap::new();
    for plant in &scenery.grass {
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
            to: GRASS_VISIBLE,
            shadows: false,
            layers: UNREFLECTED,
        }
        .add(
            root,
            plants,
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
