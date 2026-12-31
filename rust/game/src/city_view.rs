//! What makes a city: walls and windows, wet streets, lamps and neon signs.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param as LightParam;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, Material, MeshInstance3D, MultiMesh, MultiMeshInstance3D, OmniLight3D,
    ShaderMaterial,
};
use godot::prelude::*;
use racer_core::city_model::{self, Front, Piece};
use racer_core::ground::Season;
use racer_core::lamplight::{BRIGHTEST, COOL, WARM};
use racer_core::mesh::Mesh;
use racer_core::rng::Rng;
use racer_core::scenery::{Lamp, Scenery};
use racer_core::track::Track;
use racer_core::{glam::Vec3, smoothstep, stock};

use crate::convert::{self, add_surface, vector};
use crate::effects::UNREFLECTED;
use crate::plans::CityPlans;
use crate::plants::bounds;
use crate::settings::Quality;

/// Draw layer that the moving lamp lights fall on. Everything else has its
/// lamp light worked out beforehand.
pub const LAMPLIT: u32 = 1 << 2;
/// How far window frames and lamps are drawn in full, and how far at all, at
/// the highest quality.
const FRAMES: (f32, f32) = (50.0, 280.0);
const LAMPS: (f32, f32) = (90.0, 700.0);
const BEAMS: f32 = 130.0;
/// Lamps further from the car than this do not light it.
const LIGHT_REACH: f32 = 30.0;
const LIGHTS: usize = 4;

/// A few lights that move along with the car, from lamp to lamp.
pub struct LampLights {
    lamps: Vec<(Vec3, Color)>,
    lights: Vec<Gd<OmniLight3D>>,
}

impl LampLights {
    fn new(root: &mut Gd<Node3D>, lamps: &[Lamp]) -> LampLights {
        let lights = (0..LIGHTS)
            .map(|_| {
                let mut light = OmniLight3D::new_alloc();
                light.set_param(LightParam::RANGE, 20.0);
                light.set_param(LightParam::ATTENUATION, 0.8);
                light.set_param(LightParam::SPECULAR, 1.0);
                light.set_cull_mask(LAMPLIT);
                root.add_child(&light);
                light
            })
            .collect();
        let lamps = lamps
            .iter()
            .map(|lamp| (lamp.head() - Vec3::Y * 0.3, colour(lamp.colour())))
            .collect();
        LampLights { lamps, lights }
    }

    /// Lights the lamps nearest to the car.
    pub fn follow(&mut self, car: Vec3) {
        let mut near: Vec<_> = self
            .lamps
            .iter()
            .map(|(at, colour)| (at.distance(car), *at, *colour))
            .filter(|(away, ..)| *away < LIGHT_REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, light) in self.lights.iter_mut().enumerate() {
            let energy = near.get(i).map_or(0.0, |(away, at, colour)| {
                light.set_position(vector(*at));
                light.set_color(*colour);
                5.0 * smoothstep(LIGHT_REACH, 12.0, *away)
            });
            light.set_param(LightParam::ENERGY, energy);
        }
    }
}

/// What the ground and the paint on it are drawn with.
pub struct Surfaces {
    pub street: Gd<ShaderMaterial>,
    pub paint: Gd<ShaderMaterial>,
}

/// Builds everything but the ground. By day the lamps are out.
pub fn build(
    root: &mut Gd<Node3D>,
    track: &Track,
    CityPlans { fronts, light }: &CityPlans,
    scenery: &Scenery,
    night: bool,
    quality: Quality,
) -> (LampLights, Surfaces) {
    let lamplight = if night { BRIGHTEST } else { 0.0 };
    let bytes = PackedByteArray::from(light.light.as_slice());
    let map = convert::colour_texture(&bytes, light.width).to_variant();
    let area = Vector4::new(
        light.corner.x,
        light.corner.y,
        1.0 / light.size.x,
        1.0 / light.size.y,
    );
    let lit = |path: &str| {
        let mut material = convert::shader_material(path);
        material.set_shader_parameter("lamp_map", &map);
        material.set_shader_parameter("lamp_area", &area.to_variant());
        material.set_shader_parameter("lamp_scale", &lamplight.to_variant());
        material.set_shader_parameter(
            "noise_map",
            &convert::texture(stock::noise_map()).to_variant(),
        );
        material
    };
    add_walls(
        root,
        track,
        fronts,
        lit("res://shaders/facade.gdshader"),
        night,
    );
    add_frames(root, fronts, lit("res://shaders/frame.gdshader"), quality);
    add_lamps(root, &scenery.lamps, night, quality);
    let burning = if night { &scenery.lamps[..] } else { &[] };
    let lights = LampLights::new(root, burning);

    let mut street = lit("res://shaders/street.gdshader");
    let (tarmac, paving) = (stock::tarmac(), stock::paving());
    for (name, image) in [
        ("tarmac_colour", &tarmac.colour),
        ("tarmac_normal", &tarmac.normal),
        ("paving_colour", &paving.colour),
        ("paving_normal", &paving.normal),
    ] {
        street.set_shader_parameter(name, &convert::texture(image).to_variant());
    }
    if track.season == Season::Autumn {
        let leaves = convert::texture(stock::fallen_leaves());
        street.set_shader_parameter("fallen", &leaves.to_variant());
    }
    let (rain, snow, leafy) = match track.season {
        Season::Spring => (1.0f32, 0.0f32, 0.0f32),
        Season::Summer => (0.0, 0.0, 0.0),
        Season::Autumn => (0.0, 0.0, 1.0),
        Season::Winter => (0.0, 1.0, 0.0),
    };
    street.set_shader_parameter("rain", &rain.to_variant());
    street.set_shader_parameter("snow", &snow.to_variant());
    street.set_shader_parameter("leafy", &leafy.to_variant());
    let mut paint = lit("res://shaders/frame.gdshader");
    paint.set_shader_parameter("ahead", &0.0f32.to_variant());
    (lights, Surfaces { street, paint })
}

fn colour(c: Vec3) -> Color {
    Color::from_rgb(c.x, c.y, c.z)
}

fn add_mesh(root: &mut Gd<Node3D>, mesh: &Mesh, material: &Gd<Material>) -> Gd<MeshInstance3D> {
    let mut shape = ArrayMesh::new_gd();
    add_surface(&mut shape, mesh, material);
    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(&shape);
    // Lamps cast none, and the moon is too weak.
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    root.add_child(&node);
    node
}

fn add_walls(
    root: &mut Gd<Node3D>,
    track: &Track,
    fronts: &[Vec<Front>],
    mut wall: Gd<ShaderMaterial>,
    night: bool,
) {
    let (indoors, tubes) = if night { (1.0f32, 1.0f32) } else { (0.12, 0.4) };
    wall.set_shader_parameter("indoors", &indoors.to_variant());
    let bricks = stock::bricks();
    for (name, image) in [
        ("brick_colour", &bricks.colour),
        ("brick_normal", &bricks.normal),
    ] {
        wall.set_shader_parameter(name, &convert::texture(image).to_variant());
    }
    let mut neon = convert::shader_material("res://shaders/neon.gdshader");
    neon.set_shader_parameter("strength", &tubes.to_variant());
    neon.set_shader_parameter(
        "lettering",
        &convert::texture(stock::lettering()).to_variant(),
    );
    let (wall, neon) = (wall.upcast(), neon.upcast());
    let mut rng = Rng::stream(track.seed, 0x4E04);
    for block in fronts {
        let mut walls = add_mesh(root, &city_model::walls(block), &wall);
        if !night {
            walls.set_cast_shadows_setting(ShadowCastingSetting::DOUBLE_SIDED);
        }
        let signs = city_model::signs(block, &mut rng);
        if !signs.is_empty() {
            add_mesh(root, &signs, &neon);
        }
    }
}

/// Copies of one mesh, drawn together and only between two distances.
fn scatter(
    root: &mut Gd<Node3D>,
    mesh: &Gd<ArrayMesh>,
    pieces: &[Piece],
    (from, to): (f32, f32),
    layers: u32,
) {
    if pieces.is_empty() {
        return;
    }
    let mut copies = MultiMesh::new_gd();
    copies.set_transform_format(TransformFormat::TRANSFORM_3D);
    copies.set_mesh(mesh);
    copies.set_instance_count(pieces.len() as i32);
    for (i, piece) in pieces.iter().enumerate() {
        let turn = Basis::from_axis_angle(Vector3::UP, piece.turn);
        copies.set_instance_transform(i as i32, Transform3D::new(turn, vector(piece.pos)));
    }
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&copies);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    // The same box for every detail level, so they swap at the same time.
    node.set_custom_aabb(bounds(pieces.iter().map(|piece| piece.pos), 8.0));
    node.set_visibility_range_begin(from);
    node.set_visibility_range_end(to);
    node.set_layer_mask(layers);
    root.add_child(&node);
}

fn add_frames(
    root: &mut Gd<Node3D>,
    fronts: &[Vec<Front>],
    stone: Gd<ShaderMaterial>,
    quality: Quality,
) {
    let stone = stone.upcast();
    let (full, reach) = FRAMES;
    let (full, reach) = (
        full * quality.detail_reach(),
        reach * quality.detail_reach(),
    );
    let levels = [
        (city_model::window_frame(), (0.0, full)),
        (city_model::far_window_frame(), (full, reach)),
    ]
    .map(|(mesh, range)| {
        let mut frame = ArrayMesh::new_gd();
        add_surface(&mut frame, &mesh, &stone);
        (frame, range)
    });
    for block in fronts {
        // Each side of the block by itself.
        for side in block.chunks(5) {
            // The wall draws the window itself; nobody misses its frame in the
            // reflection.
            let windows = city_model::windows(side);
            for (frame, range) in &levels {
                scatter(root, frame, &windows, *range, UNREFLECTED);
            }
        }
    }
}

fn add_lamps(root: &mut Gd<Node3D>, lamps: &[Lamp], night: bool, quality: Quality) {
    let glare = if night { 9.0 } else { 0.7 };
    let iron: Gd<Material> = convert::material(None, 0.6, 0.3).upcast();
    for (warm, tone) in [(true, WARM), (false, COOL)] {
        let mut glass = convert::shader_material("res://shaders/glow.gdshader");
        glass.set_shader_parameter("colour", &vector(tone * glare).to_variant());
        let glass = glass.upcast();
        let (full, reach) = LAMPS;
        let poles = [
            (city_model::lamp(), (0.0, full)),
            (city_model::far_lamp(), (full, reach)),
        ]
        .map(|(mesh, range)| {
            let mut pole = ArrayMesh::new_gd();
            add_surface(&mut pole, &mesh, &iron);
            add_surface(&mut pole, &city_model::lamp_glass(), &glass);
            (pole, range)
        });
        let mut beam = convert::shader_material("res://shaders/beam.gdshader");
        beam.set_shader_parameter("colour", &colour(tone).to_variant());
        beam.set_shader_parameter("strength", &0.075f32.to_variant());
        let mut cone = ArrayMesh::new_gd();
        add_surface(&mut cone, &city_model::lamp_beam(), &beam.upcast());

        let pieces: Vec<Piece> = lamps
            .iter()
            .filter(|lamp| lamp.warm == warm)
            .map(|lamp| Piece {
                pos: Vec3::new(lamp.foot.x, 0.0, lamp.foot.y),
                turn: lamp.out.x.atan2(lamp.out.y),
            })
            .collect();
        for some in pieces.chunks(12) {
            for (pole, range) in &poles {
                scatter(root, pole, some, *range, 1);
            }
            if night && quality != Quality::Low {
                scatter(root, &cone, some, (0.0, BEAMS), UNREFLECTED);
            }
        }
    }
}
