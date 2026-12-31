//! Effects that depend on the camera: the lake's mirror image, motion blur
//! and falling snow.

use godot::classes::base_material_3d::{BillboardMode, ShadingMode, TextureParam, Transparency};
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::{
    Camera3D, Environment, GpuParticles3D, Material, MeshInstance3D, ParticleProcessMaterial,
    QuadMesh, ShaderMaterial, StandardMaterial3D, SubViewport, geometry_instance_3d, sub_viewport,
};
use godot::prelude::*;
use racer_core::texture;
use racer_core::track::Season;

use crate::convert;
use crate::settings::{Quality, Settings};

/// Draw layer for things that the lake does not reflect: itself, grass,
/// tyre tracks and screen effects.
pub const UNREFLECTED: u32 = 1 << 1;
/// Further from the lake than this, its reflection is not updated.
const MIRROR_REACH: f32 = 170.0;

/// Draws the scene as seen from below the lake's surface.
pub struct Mirror {
    pub root: Gd<Node3D>,
    view: Gd<SubViewport>,
    camera: Gd<Camera3D>,
    surface: Gd<ShaderMaterial>,
    centre: Vector3,
    scale: f32,
    every: u64,
    frame: u64,
}

impl Mirror {
    pub fn new(
        surface: &Gd<ShaderMaterial>,
        environment: &Gd<Environment>,
        centre: Vector3,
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
        camera.set_far(420.0);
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
            centre,
            scale,
            every: if quality == Quality::High { 1 } else { 2 },
            frame: 0,
        })
    }

    /// Call once per frame after the main camera has moved.
    pub fn follow(&mut self, eye: &Gd<Camera3D>, screen: Vector2) {
        let place = eye.get_global_transform();
        let away = (place.origin - self.centre) * Vector3::new(1.0, 0.0, 1.0);
        self.frame += 1;
        if away.length() > MIRROR_REACH || !self.frame.is_multiple_of(self.every) {
            return;
        }
        if self.frame <= self.every {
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
            2.0 * self.centre.y - place.origin.y,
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
    last: Option<(Projection, Transform3D)>,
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
            last: None,
        }
    }

    pub fn update(
        &mut self,
        settings: &Settings,
        camera: &Gd<Camera3D>,
        car: Transform3D,
        speed: f32,
        delta: f32,
    ) {
        let wanted = settings.motion_blur && settings.quality != Quality::Low && speed > 5.0;
        self.node.set_visible(wanted);
        if !self.detailed {
            let strength = ((speed - 8.0) / 32.0).clamp(0.0, 1.0) * 0.075;
            self.material
                .set_shader_parameter("strength", &strength.to_variant());
            return;
        }
        let view = camera.get_camera_projection()
            * as_projection(camera.get_global_transform().affine_inverse());
        let (view_before, car_before) = self.last.unwrap_or((view, car));
        // The same length of smear at any frame rate.
        let strength = (0.45 / 60.0 / delta.max(1e-3)).min(1.0);
        let back = as_projection(car_before * car.affine_inverse());
        // The box is centred on the body, not on the ground below it.
        let middle = Transform3D::new(Basis::IDENTITY, Vector3::new(0.0, 0.8, 0.0));
        let to_car = as_projection((car * middle).affine_inverse());
        for (name, value) in [
            ("view_now", view.to_variant()),
            ("view_before", view_before.to_variant()),
            ("to_car", to_car.to_variant()),
            ("car_before", back.to_variant()),
            ("strength", strength.to_variant()),
        ] {
            self.material.set_shader_parameter(name, &value);
        }
        self.last = Some((view, car));
    }

    /// Forgets the last frame, after the camera has jumped.
    pub fn cut(&mut self) {
        self.last = None;
    }
}

/// Snow falling around the camera.
pub fn snowfall(season: Season, quality: Quality) -> Option<Gd<GpuParticles3D>> {
    if season != Season::Winter || quality.snowflakes() == 0 {
        return None;
    }
    let mut look = StandardMaterial3D::new_gd();
    look.set_transparency(Transparency::ALPHA);
    look.set_shading_mode(ShadingMode::UNSHADED);
    look.set_billboard_mode(BillboardMode::ENABLED);
    look.set_albedo(Color::from_rgba(0.82, 0.86, 0.95, 0.75));
    look.set_texture(TextureParam::ALBEDO, &convert::texture(&texture::puff()));
    let mut flake = QuadMesh::new_gd();
    flake.set_size(Vector2::new(0.045, 0.045));
    flake.set_material(&look.upcast::<Material>());

    let mut motion = ParticleProcessMaterial::new_gd();
    motion.set_emission_shape(EmissionShape::BOX);
    motion.set_emission_box_extents(Vector3::new(16.0, 6.0, 20.0));
    motion.set_direction(Vector3::new(0.4, -1.0, 0.1));
    motion.set_spread(20.0);
    motion.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 0.7);
    motion.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 1.5);
    motion.set_gravity(Vector3::ZERO);
    motion.set_param_min(Parameter::SCALE, 0.5);
    motion.set_param_max(Parameter::SCALE, 1.3);

    let mut snow = GpuParticles3D::new_alloc();
    snow.set_amount(quality.snowflakes());
    snow.set_lifetime(4.0);
    snow.set_pre_process_time(4.0);
    snow.set_process_material(&motion);
    snow.set_draw_pass_mesh(0, &flake);
    snow.set_use_local_coordinates(false);
    snow.set_layer_mask(UNREFLECTED);
    snow.set_visibility_aabb(Aabb::new(
        Vector3::new(-60.0, -30.0, -60.0),
        Vector3::new(120.0, 60.0, 120.0),
    ));
    Some(snow)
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
