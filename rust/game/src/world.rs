//! Builds the visible stage: ground, forest, grass, signs, gates and light.

use std::collections::BTreeMap;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{
    ArrayMesh, Environment, GpuParticles3D, Label3D, Material, MeshInstance3D, ShaderMaterial,
};
use godot::prelude::*;
use racer_core::glam::{Affine3A, Quat, Vec2, Vec3};
use racer_core::mesh::{Mesh, UNIT_SQUARE, WHITE};
use racer_core::scenery::{Board, Scenery};
use racer_core::shade::ShadeMap;
use racer_core::stock;
use racer_core::texture;
use racer_core::track::{Course, Event, Lake, Season, Track};
use racer_core::{city_model, markings, side_by_side, smoothstep};

use crate::city_view::{self, LampLights};
use crate::convert::{self, add_surface, vector};
use crate::effects::{self, Mirror, UNREFLECTED};
use crate::light;
use crate::plans::Plans;
use crate::plants::{self, Undergrowth};
use crate::rocks;
use crate::settings::Quality;

const GROUND_CHUNK: f32 = 64.0;
/// Coarse chunks are drawn this many by this many at once.
const GROUND_GROUP: i32 = 3;
const GROUND_REACH: f32 = 330.0;
/// Signs and barriers are too small to see further away.
const SIGN_REACH: f32 = 220.0;

pub struct World {
    pub root: Gd<Node3D>,
    environment: Gd<Environment>,
    pub mirror: Option<Mirror>,
    pub falling: Option<Gd<GpuParticles3D>>,
    pub signs: Vec<Gd<MeshInstance3D>>,
    pub shrubs: Undergrowth,
    /// In a city.
    pub lamps: Option<LampLights>,
    event: Event,
    /// What lines on the road are painted with.
    paint: Gd<Material>,
}

/// It is built piece by piece, so that the loading screen can move meanwhile.
impl World {
    /// An empty world with only the sky.
    pub fn new(event: Event, quality: Quality) -> World {
        let mut root = Node3D::new_alloc();
        root.set_name("World");
        let environment = light::add_light(&mut root, event, quality);
        World {
            root,
            environment,
            mirror: None,
            falling: None,
            signs: Vec::new(),
            shrubs: Undergrowth::default(),
            lamps: None,
            event,
            paint: convert::material(None, 0.6, 0.0).upcast(),
        }
    }

    pub fn plant_trees(&mut self, plans: &Plans, quality: Quality) {
        let season = plans.track.season;
        plants::add_trees(
            &mut self.root,
            &plans.scenery,
            &plans.woods,
            season,
            quality,
        );
    }

    /// Lays the ground, and in a city puts up its buildings.
    pub fn lay_ground(&mut self, plans: &Plans, quality: Quality) {
        let track = &plans.track;
        let ground = if let Some(city) = &plans.city {
            let (lamps, surfaces) = city_view::build(
                &mut self.root,
                track,
                city,
                &plans.scenery,
                self.event.night,
                quality,
            );
            self.lamps = Some(lamps);
            self.paint = surfaces.paint.upcast();
            self.mirror = Mirror::new(&surfaces.street, &self.environment, 0.0, None, quality);
            surfaces.street
        } else {
            let mut ground = ground_material(track.season);
            if let Some(shade) = &plans.shade {
                shade_ground(&mut ground, shade, self.event, quality);
            }
            ground
        };
        let in_city = track.city.is_some();
        add_ground(&mut self.root, &plans.ground, in_city, &ground.upcast());
    }

    pub fn grow_low_plants(&mut self, plans: &Plans, quality: Quality) {
        let season = plans.track.season;
        plants::add_grass(&mut self.root, &plans.scenery, season, quality);
        rocks::add_rocks(&mut self.root, &plans.scenery, season, quality);
        self.shrubs = plants::add_shrubs(&mut self.root, &plans.scenery, season, quality);
    }

    /// Everything else: gates, painted lines, signs, the lake and falling snow.
    pub fn furnish(&mut self, plans: &Plans, quality: Quality) {
        let (track, root) = (&plans.track, &mut self.root);
        let season = track.season;
        add_gate(root, track, track.start + 4.0, "START");
        if !track.course.goes_round() {
            add_gate(root, track, track.finish, "FINISH");
        }
        match track.course {
            // Snow lies over the paint.
            Course::Circuit | Course::Drag if season != Season::Winter => {
                add_markings(root, track, &self.paint);
            }
            Course::Street => add_markings(root, track, &self.paint),
            _ => {}
        }
        self.signs = add_signs(root, &plans.scenery);
        if let Some(lake) = track.lake {
            let surface = add_lake(root, &lake, season, quality);
            let centre = Vector3::new(lake.centre.x, lake.level + 0.02, lake.centre.y);
            let extent = Some((centre, lake.radius * 1.4));
            self.mirror = Mirror::new(&surface, &self.environment, centre.y, extent, quality);
        }
        if let Some(mirror) = &self.mirror {
            root.add_child(&mirror.root);
        }
        self.falling = effects::falling(season, quality);
        if let Some(falling) = &self.falling {
            root.add_child(falling);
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
                ("marks", stock::ice_marks()),
                ("snow_normal", &stock::snow().normal),
            ] {
                ice.set_shader_parameter(name, &convert::texture(image).to_variant());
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
        &convert::texture(stock::noise_map()).to_variant(),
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
fn shade_ground(ground: &mut Gd<ShaderMaterial>, map: &ShadeMap, event: Event, quality: Quality) {
    let (_, tone) = light::sunlight(event);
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
        let snow = stock::snow();
        for (name, image) in [
            ("snow_colour", &snow.colour),
            ("snow_normal", &snow.normal),
            ("noise_map", stock::noise_map()),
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
        ("gravel", stock::gravel()),
        ("tarmac", stock::tarmac()),
        ("meadow", stock::meadow()),
    ] {
        set(&format!("{name}_colour"), &ground.colour);
        set(&format!("{name}_normal"), &ground.normal);
    }
    set("cobbles", stock::cobbles());
    set("noise_map", stock::noise_map());
    if season == Season::Autumn {
        set("fallen", stock::fallen_leaves());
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

/// Two shares that never meet in one number: from half to 1 for the first,
/// and from half to 0 for the second.
fn either(first: f32, second: f32) -> f32 {
    0.5 + 0.5 * (first - second)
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
                    either(ground.paving.tarmac, ground.paving.cobbles),
                    either(ground.paving.dirt, ground.paving.sand),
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

fn add_ground(root: &mut Gd<Node3D>, meshes: &[Mesh], in_city: bool, material: &Gd<Material>) {
    for mesh in meshes {
        let mut shape = ArrayMesh::new_gd();
        add_surface(&mut shape, mesh, material);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&shape);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        if in_city {
            // It is the mirror.
            node.set_layer_mask(UNREFLECTED);
        }
        root.add_child(&node);
    }
}

/// The ground of the whole world, in pieces that are drawn by themselves.
pub fn ground_meshes(track: &Track, scenery: &Scenery) -> Vec<Mesh> {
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
            } else if track.city.is_some() && away < GROUND_REACH {
                // Kerbs run everywhere.
                pieces.push(Piece {
                    group: (cx, cz, true),
                    corner,
                    cells: 16,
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
    let mut meshes: Vec<Mesh> = groups.into_values().collect();

    // Rough hills to the horizon, below everything else.
    let margin = 900.0;
    let size = (high - low).max_element() + margin * 2.0;
    let corner = (low + high) / 2.0 - size / 2.0;
    meshes.push(ground_mesh(
        track,
        scenery,
        corner,
        size,
        (size / 60.0) as usize,
        5.0,
    ));
    meshes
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
    let mut barrier = ArrayMesh::new_gd();
    let plastic = convert::material(None, 0.4, 0.0);
    add_surface(&mut barrier, &city_model::barrier(), &plastic.upcast());

    scenery
        .signs
        .iter()
        .map(|sign| {
            let mut node = MeshInstance3D::new_alloc();
            node.set_mesh(match sign.board {
                Board::Left => &shapes[0],
                Board::Right => &shapes[1],
                Board::Barrier => &barrier,
            });
            node.set_visibility_range_end(SIGN_REACH);
            node.set_position(vector(sign.pos));
            node.set_rotation(Vector3::new(0.0, sign.turn, 0.0));
            root.add_child(&node);
            node
        })
        .collect()
}

fn add_markings(root: &mut Gd<Node3D>, track: &Track, paint: &Gd<Material>) {
    let mut pieces = markings::lay(track);
    pieces.extend(track.city.as_ref().map(markings::crossings));
    for piece in pieces {
        let mut mesh = ArrayMesh::new_gd();
        add_surface(&mut mesh, &piece, paint);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        node.set_layer_mask(UNREFLECTED);
        root.add_child(&node);
    }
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
