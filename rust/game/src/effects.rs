//! Effects that depend on the camera: the lake's mirror image, motion blur
//! and falling snow.

use godot::classes::base_material_3d::{
    BillboardMode, Flags, ShadingMode, TextureParam, Transparency,
};
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::{
    Camera3D, Environment, GpuParticles3D, Gradient, GradientTexture1D, Material, MeshInstance3D,
    ParticleProcessMaterial, QuadMesh, ShaderMaterial, StandardMaterial3D, SubViewport,
    geometry_instance_3d, sub_viewport,
};
use godot::prelude::*;
use racer_core::track::Season;
use racer_core::{smoothstep, texture};

use crate::convert;
use crate::settings::{Quality, Settings};

/// Draw layer for things that the lake does not reflect: itself, grass,
/// tyre tracks and screen effects.
pub const UNREFLECTED: u32 = 1 << 1;
/// Further from the lake than this, its reflection is not updated.
const MIRROR_REACH: f32 = 170.0;

/// Draws the scene as seen from below the surface of a lake or a wet road.
pub struct Mirror {
    pub root: Gd<Node3D>,
    view: Gd<SubViewport>,
    camera: Gd<Camera3D>,
    surface: Gd<ShaderMaterial>,
    level: f32,
    /// Middle and radius of what mirrors, unless that is everywhere.
    extent: Option<(Vector3, f32)>,
    scale: f32,
    every: u64,
    frame: u64,
    shown: bool,
}

impl Mirror {
    pub fn new(
        surface: &Gd<ShaderMaterial>,
        environment: &Gd<Environment>,
        level: f32,
        extent: Option<(Vector3, f32)>,
        quality: Quality,
    ) -> Option<Mirror> {
        let scale = quality.mirror_scale()?;
        // The reflection is graded and tone mapped along with the lake, so it
        // has to stay untouched here.
        let mut plain: Gd<Environment> = environment.duplicate_resource();
        plain.set_tonemapper(godot::classes::environment::ToneMapper::LINEAR);
        plain.set_tonemap_exposure(1.0);
        plain.set_adjustment_enabled(false);
        plain.set_glow_enabled(false);
        plain.set_ssao_enabled(false);
        plain.set_volumetric_fog_enabled(false);

        let mut camera = Camera3D::new_alloc();
        camera.set_environment(&plain);
        camera.set_cull_mask(!UNREFLECTED);
        camera.set_near(0.3);
        // Houses hide what is further away in a city.
        camera.set_far(if extent.is_some() { 420.0 } else { 200.0 });
        let mut view = SubViewport::new_alloc();
        view.set_use_hdr_2d(true);
        view.set_update_mode(sub_viewport::UpdateMode::DISABLED);
        view.add_child(&camera);
        let mut root = Node3D::new_alloc();
        root.set_name("Mirror");
        root.add_child(&view);
        Some(Mirror {
            root,
            view,
            camera,
            surface: surface.clone(),
            level,
            extent,
            scale,
            every: if quality == Quality::High { 1 } else { 2 },
            frame: 0,
            shown: false,
        })
    }

    /// Call once per frame after the main camera has moved.
    pub fn follow(&mut self, eye: &Gd<Camera3D>, screen: Vector2) {
        let place = eye.get_global_transform();
        self.frame += 1;
        // Nothing to do while the lake is behind the camera or off to a side.
        let unseen = self.extent.is_some_and(|(centre, radius)| {
            let away = (place.origin - centre) * Vector3::new(1.0, 0.0, 1.0);
            let beside = |side: Plane| side.distance_to(centre) > radius;
            away.length() > MIRROR_REACH || eye.get_frustum().iter_shared().any(beside)
        });
        if unseen || !self.frame.is_multiple_of(self.every) {
            return;
        }
        if !self.shown {
            self.shown = true;
            self.surface.set_shader_parameter(
                "mirror",
                &self.view.get_texture().expect("has a texture").to_variant(),
            );
            self.surface
                .set_shader_parameter("mirrored", &1.0f32.to_variant());
        }
        let size = screen * self.scale;
        let size = Vector2i::new((size.x as i32).max(16), (size.y as i32).max(16));
        if self.view.get_size() != size {
            self.view.set_size(size);
        }

        // Mirroring flips left and right, which a camera cannot do. Turning
        // its sideways axis round again gives a proper camera; the lake shader
        // undoes that by using this camera's own projection.
        let flip = |v: Vector3| Vector3::new(v.x, -v.y, v.z);
        let basis = Basis::from_cols(
            -flip(place.basis.col_a()),
            flip(place.basis.col_b()),
            flip(place.basis.col_c()),
        );
        let origin = Vector3::new(
            place.origin.x,
            2.0 * self.level - place.origin.y,
            place.origin.z,
        );
        let mirrored = Transform3D::new(basis, origin);
        self.camera.set_global_transform(mirrored);
        self.camera.set_fov(eye.get_fov());
        let project =
            self.camera.get_camera_projection() * as_projection(mirrored.affine_inverse());
        self.surface
            .set_shader_parameter("mirror_view", &project.to_variant());
        self.view.set_update_mode(sub_viewport::UpdateMode::ONCE);
    }
}

/// A quad over the whole screen that smears what is moving.
pub struct MotionBlur {
    node: Gd<MeshInstance3D>,
    material: Gd<ShaderMaterial>,
    detailed: bool,
    /// Share of the full smear, which builds up with speed.
    amount: f32,
    last: Option<Projection>,
}

impl MotionBlur {
    pub fn new(camera: &mut Gd<Camera3D>) -> MotionBlur {
        let detailed = Quality::desktop_renderer();
        let path = if detailed {
            "res://shaders/motion_blur.gdshader"
        } else {
            "res://shaders/edge_blur.gdshader"
        };
        let mut material = convert::shader_material(path);
        // Before every other see-through thing, which would be lost otherwise.
        material.set_render_priority(-100);
        let mut quad = QuadMesh::new_gd();
        quad.set_size(Vector2::new(2.0, 2.0));
        quad.set_material(&material);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&quad);
        node.set_layer_mask(UNREFLECTED);
        node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        node.set_custom_aabb(Aabb::new(Vector3::splat(-500.0), Vector3::splat(1000.0)));
        node.set_visible(false);
        camera.add_child(&node);
        MotionBlur {
            node,
            material,
            detailed,
            amount: 0.0,
            last: None,
        }
    }

    /// `car` takes a cube from -1 to 1 to where the car is.
    pub fn update(
        &mut self,
        settings: &Settings,
        camera: &Gd<Camera3D>,
        car: Transform3D,
        speed: f32,
        inside: bool,
        delta: f32,
    ) {
        // The simple kind would smear the car around the driver as well.
        let blurs = self.detailed || !inside;
        let wanted = if blurs && settings.motion_blur && settings.quality != Quality::Low {
            // From nothing at 30 km/h to all of it at 150, slowly at first.
            smoothstep(8.0, 42.0, speed).powf(1.5)
        } else {
            0.0
        };
        // Follows changes of speed gently too, such as hitting a tree.
        self.amount += (wanted - self.amount) * (1.0 - (-2.5 * delta).exp());
        // Less than this cannot be seen, and is not worth its cost.
        self.node.set_visible(self.amount > 0.015);
        let to_eye = camera.get_global_transform().affine_inverse();
        let lens = camera.get_camera_projection();
        if !self.detailed {
            let strength = self.amount * 0.075;
            let middle = to_eye * car.origin;
            let ahead = (-middle.z).max(0.5);
            let (wide, high) = (lens.cols[0].x, lens.cols[1].y);
            let across = Vector2::new(middle.x * wide, -middle.y * high) / ahead;
            let reach = car.basis.col_a().length() * high / ahead / 2.0;
            for (name, value) in [
                ("strength", strength.to_variant()),
                ("car_at", (across / 2.0 + Vector2::splat(0.5)).to_variant()),
                ("car_reach", reach.to_variant()),
            ] {
                self.material.set_shader_parameter(name, &value);
            }
            return;
        }
        let view = lens * as_projection(to_eye);
        let view_before = self.last.unwrap_or(view);
        // The same length of smear at any frame rate.
        let strength = self.amount * (0.45 / 60.0 / delta.max(1e-3)).min(1.0);
        let to_car = as_projection(car.affine_inverse());
        for (name, value) in [
            ("view_now", view.to_variant()),
            ("view_before", view_before.to_variant()),
            ("to_car", to_car.to_variant()),
            ("strength", strength.to_variant()),
        ] {
            self.material.set_shader_parameter(name, &value);
        }
        self.last = Some(view);
    }

    /// Shows the effect whatever the speed, to get it ready before driving.
    pub fn rehearse(&mut self) {
        self.amount = 1.0;
        self.node.set_visible(true);
    }

    /// Forgets the last frame, after the camera has jumped.
    pub fn cut(&mut self) {
        self.amount = 0.0;
        self.last = None;
        self.node.set_visible(false);
    }
}

/// Down, with a light wind.
const BREEZE: Vector3 = Vector3::new(0.4, -1.0, 0.1);

/// What comes down from the sky.
struct Falling {
    amount: i32,
    size: Vector2,
    picture: texture::Image,
    /// Each piece takes a colour from somewhere along these.
    colours: Vec<Color>,
    direction: Vector3,
    speed: (f32, f32),
    /// Degrees that paths stray from straight down.
    spread: f32,
    lifetime: f64,
    /// Fastest turning, in degrees per second.
    tumble: f32,
    facing: BillboardMode,
}

/// Snow, rain or leaves around the camera.
pub fn falling(season: Season, quality: Quality) -> Option<Gd<GpuParticles3D>> {
    let snowflakes = quality.snowflakes();
    let kind = match season {
        _ if snowflakes == 0 => return None,
        Season::Summer => return None,
        // The last drops of a shower.
        Season::Spring => Falling {
            amount: snowflakes,
            size: Vector2::new(0.012, 0.42),
            picture: texture::raindrop(),
            colours: vec![Color::from_rgba(0.86, 0.92, 1.0, 0.34)],
            direction: Vector3::DOWN,
            speed: (9.0, 11.0),
            spread: 1.5,
            lifetime: 1.1,
            tumble: 0.0,
            // Streaks stay upright.
            facing: BillboardMode::FIXED_Y,
        },
        Season::Autumn => Falling {
            amount: snowflakes / 6,
            size: Vector2::new(0.1, 0.1),
            picture: texture::single_leaf(),
            colours: LEAF_COLOURS.to_vec(),
            direction: BREEZE,
            speed: (0.6, 1.3),
            spread: 45.0,
            lifetime: 5.0,
            tumble: 140.0,
            facing: BillboardMode::PARTICLES,
        },
        Season::Winter => Falling {
            amount: snowflakes,
            size: Vector2::new(0.045, 0.045),
            picture: texture::puff(),
            colours: vec![Color::from_rgba(0.82, 0.86, 0.95, 0.75)],
            direction: BREEZE,
            speed: (0.7, 1.5),
            spread: 20.0,
            lifetime: 4.0,
            tumble: 0.0,
            facing: BillboardMode::PARTICLES,
        },
    };

    let mut look = StandardMaterial3D::new_gd();
    look.set_transparency(Transparency::ALPHA);
    look.set_shading_mode(ShadingMode::UNSHADED);
    look.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    look.set_billboard_mode(kind.facing);
    look.set_texture(TextureParam::ALBEDO, &convert::texture(&kind.picture));
    let mut piece = QuadMesh::new_gd();
    piece.set_size(kind.size);
    piece.set_material(&look.upcast::<Material>());

    let mut motion = ParticleProcessMaterial::new_gd();
    motion.set_emission_shape(EmissionShape::BOX);
    motion.set_emission_box_extents(Vector3::new(16.0, 6.0, 20.0));
    motion.set_direction(kind.direction);
    motion.set_spread(kind.spread);
    motion.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, kind.speed.0);
    motion.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, kind.speed.1);
    motion.set_param_min(Parameter::ANGULAR_VELOCITY, -kind.tumble);
    motion.set_param_max(Parameter::ANGULAR_VELOCITY, kind.tumble);
    motion.set_gravity(Vector3::ZERO);
    motion.set_param_min(Parameter::SCALE, 0.5);
    motion.set_param_max(Parameter::SCALE, 1.3);
    motion.set_color_initial_ramp(&ramp(&kind.colours));

    let mut pieces = GpuParticles3D::new_alloc();
    pieces.set_amount(kind.amount);
    pieces.set_lifetime(kind.lifetime);
    pieces.set_pre_process_time(kind.lifetime);
    pieces.set_process_material(&motion);
    pieces.set_draw_pass_mesh(0, &piece);
    pieces.set_use_local_coordinates(false);
    pieces.set_layer_mask(UNREFLECTED);
    pieces.set_visibility_aabb(Aabb::new(
        Vector3::new(-60.0, -30.0, -60.0),
        Vector3::new(120.0, 60.0, 120.0),
    ));
    Some(pieces)
}

pub const LEAF_COLOURS: [Color; 4] = [
    Color::from_rgb(0.62, 0.3, 0.07),
    Color::from_rgb(0.9, 0.66, 0.14),
    Color::from_rgb(0.68, 0.18, 0.06),
    Color::from_rgb(0.4, 0.25, 0.12),
];

/// Colours in equal steps, for particles to pick from.
pub fn ramp(colours: &[Color]) -> Gd<GradientTexture1D> {
    let mut gradient = Gradient::new_gd();
    let last = (colours.len() - 1).max(1) as f32;
    let offsets: PackedFloat32Array = (0..colours.len()).map(|i| i as f32 / last).collect();
    gradient.set_offsets(&offsets);
    gradient.set_colors(&PackedColorArray::from(colours));
    let mut texture = GradientTexture1D::new_gd();
    texture.set_gradient(&gradient);
    texture
}

fn as_projection(t: Transform3D) -> Projection {
    let column = |v: Vector3, w: f32| Vector4::new(v.x, v.y, v.z, w);
    Projection::new([
        column(t.basis.col_a(), 0.0),
        column(t.basis.col_b(), 0.0),
        column(t.basis.col_c(), 0.0),
        column(t.origin, 1.0),
    ])
}
