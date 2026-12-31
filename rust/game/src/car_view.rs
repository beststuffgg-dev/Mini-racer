//! The visible, audible car: body panels, crumpling, loose parts and dust.

use godot::classes::base_material_3d::{
    BillboardMode, CullMode, Flags, ShadingMode, TextureParam, Transparency,
};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param as LightParam;
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::{
    ArrayMesh, AudioStreamPlayer, Curve, CurveTexture, GpuParticles3D, Material as GodotMaterial,
    MeshInstance3D, ParticleProcessMaterial, QuadMesh, ShaderMaterial, SpotLight3D,
    StandardMaterial3D,
};
use godot::prelude::*;
use racer_core::car_model::{self, Material, Part};
use racer_core::glam::{Vec2, Vec3};
use racer_core::interior;
use racer_core::livery;
use racer_core::mesh::{Mesh, WHITE};
use racer_core::scenery::ObstacleKind;
use racer_core::track::{Course, Season, Track};
use racer_core::vehicle::{Car, Impact};
use racer_core::wheel;
use racer_core::{lerp, smoothstep, sound, texture};

use crate::assembly::Setup;
use crate::city_view::LAMPLIT;
use crate::cockpit_view::CockpitView;
use crate::convert::{self, add_surface, quaternion, vector};
use crate::effects::{self, UNREFLECTED};
use crate::finish::{self, Finish};
use crate::radio;
use crate::settings::Quality;

const LOOSE_LIFETIME: f32 = 12.0;

struct PartSurface {
    original: Mesh,
    current: Mesh,
    material: Gd<GodotMaterial>,
    kind: Material,
}

struct PartView {
    part: Part,
    node: Gd<MeshInstance3D>,
    mesh: Gd<ArrayMesh>,
    surfaces: Vec<PartSurface>,
    centre: Vec3,
    wear: f32,
}

impl PartSurface {
    /// Of a mesh marked for its material.
    fn new(mesh: Mesh, material: Gd<GodotMaterial>, kind: Material) -> PartSurface {
        PartSurface {
            original: mesh.clone(),
            current: mesh,
            material,
            kind,
        }
    }
}

impl PartView {
    fn build(
        part: Part,
        centre: Vec3,
        surfaces: Vec<PartSurface>,
        root: &mut Gd<Node3D>,
    ) -> PartView {
        let mesh = ArrayMesh::new_gd();
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        root.add_child(&node);
        let mut view = PartView {
            part,
            node,
            mesh,
            surfaces,
            centre,
            wear: 0.0,
        };
        view.refresh();
        view
    }

    fn refresh(&mut self) {
        self.mesh.clear_surfaces();
        for surface in &self.surfaces {
            add_surface(&mut self.mesh, &surface.current, &surface.material);
        }
    }
}

/// Something tumbling free: a bumper, or a sign that was hit.
struct Loose {
    pivot: Gd<Node3D>,
    velocity: Vec3,
    spin: Vector3,
    age: f32,
}

struct Sounds {
    engine: Gd<AudioStreamPlayer>,
    gravel: Gd<AudioStreamPlayer>,
    setts: Gd<AudioStreamPlayer>,
    squeal: Gd<AudioStreamPlayer>,
    rustle: Gd<AudioStreamPlayer>,
    crash: Gd<AudioStreamPlayer>,
}

pub struct CarView {
    pub root: Gd<Node3D>,
    /// Holds parts that have come off.
    debris: Gd<Node3D>,
    parts: Vec<PartView>,
    /// Outer node steers and moves with the suspension, inner one spins.
    wheels: Vec<(Gd<Node3D>, Gd<Node3D>)>,
    dust: Vec<Gd<GpuParticles3D>>,
    /// Fallen leaves whirled up behind the car, in autumn.
    leaves: Option<Gd<GpuParticles3D>>,
    /// Left and right, each with its light and perhaps a visible beam.
    headlights: Vec<Gd<Node3D>>,
    /// How far it reaches each way.
    reach: Aabb,
    smoke: Gd<GpuParticles3D>,
    loose: Vec<Loose>,
    /// Everything but the paint.
    trim: Gd<ShaderMaterial>,
    glass: Gd<ShaderMaterial>,
    broken_lamp: Gd<ShaderMaterial>,
    cockpit: CockpitView,
    sounds: Sounds,
}

impl CarView {
    pub fn build(setup: &Setup, finish: &Finish) -> CarView {
        let (shape, event, quality) = (&setup.shape(), setup.event, setup.quality);
        let (season, evening) = (event.season, event.dark());
        let paint = finish.paint(&livery::livery(shape));
        let (trim, glass) = (finish.trim(), finish.glass());
        let mut broken_lamp = finish.trim();
        broken_lamp.set_shader_parameter("broken", &1.0f32.to_variant());
        let mut cabin = finish.trim();
        cabin.set_shader_parameter("indoors", &0.4f32.to_variant());
        let cabin: Gd<GodotMaterial> = cabin.upcast();
        let pick = |kind: Material| -> Gd<GodotMaterial> {
            let material = match kind {
                Material::Paint => &paint,
                Material::Glass => &glass,
                _ => &trim,
            };
            material.clone().upcast()
        };

        let mut root = Node3D::new_alloc();
        root.set_name("Car");
        let mut parts: Vec<PartView> = car_model::body(shape)
            .into_iter()
            .map(|part| {
                let centre = part.centre();
                let surfaces = part.surfaces.into_iter().map(|(kind, mut mesh)| {
                    finish::mark(kind, &mut mesh);
                    PartSurface::new(mesh, pick(kind), kind)
                });
                PartView::build(part.part, centre, surfaces.collect(), &mut root)
            })
            .collect();
        let inside = interior::interior(shape);
        let centre = inside.centre();
        let inside = finish::merged(inside.surfaces);
        let inside = vec![PartSurface::new(inside, cabin.clone(), Material::Plastic)];
        parts.push(PartView::build(Part::Interior, centre, inside, &mut root));

        let cockpit = CockpitView::build(shape, &mut root, &cabin);

        let mut wheel_mesh = ArrayMesh::new_gd();
        for (kind, mut mesh) in wheel::wheel(shape) {
            finish::mark(kind, &mut mesh);
            add_surface(&mut wheel_mesh, &mesh, &pick(kind));
        }
        let wheels = (0..4)
            .map(|i| {
                let mut holder = Node3D::new_alloc();
                let mut spinner = Node3D::new_alloc();
                let mut tyre = MeshInstance3D::new_alloc();
                tyre.set_mesh(&wheel_mesh);
                if i % 2 == 0 {
                    // The mesh's outer face points right; turn it for the left.
                    tyre.set_rotation(Vector3::new(0.0, std::f32::consts::PI, 0.0));
                }
                spinner.add_child(&tyre);
                holder.add_child(&spinner);
                root.add_child(&holder);
                (holder, spinner)
            })
            .collect();

        let dust = (0..2)
            .map(|_| {
                let node = dust_cloud(event.spray());
                root.add_child(&node);
                node
            })
            .collect();

        let headlights = if evening {
            // Dark ground gives back less light than snow.
            let energy = match (event.course, season) {
                (Course::Street, _) => 18.0,
                (_, Season::Winter) if event.night => 12.0,
                (_, Season::Winter) => 9.0,
                _ => 60.0,
            };
            add_headlights(&mut root, shape.lamps(), energy, quality)
        } else {
            Vec::new()
        };
        let leaves = (season == Season::Autumn).then(whirling_leaves);
        if let Some(leaves) = &leaves {
            root.add_child(leaves);
        }
        let smoke = engine_smoke();
        root.add_child(&smoke);

        let mut player = |samples: &[i16], repeat: bool| {
            let mut player = AudioStreamPlayer::new_alloc();
            player.set_stream(&convert::sound(samples, repeat));
            player.set_bus(radio::CAR);
            player.set_volume_db(-60.0);
            player.set_autoplay(repeat);
            root.add_child(&player);
            player
        };
        let sounds = Sounds {
            engine: player(&sound::engine(setup.model.voice()), true),
            gravel: player(&sound::gravel(), true),
            setts: player(&sound::setts(), true),
            squeal: player(&sound::squeal(), true),
            rustle: player(&sound::rustle(), false),
            crash: player(&sound::crash(), false),
        };

        convert::join_layer(&root, LAMPLIT);
        // With room for mirrors, wings and lamps on the roof.
        let side = shape.half_width + shape.flare + 0.2;
        let reach = Aabb::new(
            Vector3::new(-side, 0.0, shape.front - 0.2),
            Vector3::new(
                side * 2.0,
                shape.roof_height + 0.35,
                shape.rear - shape.front + 0.6,
            ),
        );
        CarView {
            root,
            reach,
            debris: Node3D::new_alloc(),
            parts,
            wheels,
            dust,
            leaves,
            headlights,
            smoke,
            loose: Vec::new(),
            trim,
            glass,
            broken_lamp,
            cockpit,
            sounds,
        }
    }

    /// Starts every kind of particle, to get them ready before driving, or
    /// clears them all away again.
    pub fn rehearse(&mut self, on: bool) {
        let clouds = self.dust.iter_mut().chain(&mut self.leaves);
        for cloud in clouds.chain([&mut self.smoke]) {
            if !on {
                cloud.restart();
            }
            cloud.set_emitting(on);
            cloud.set_amount_ratio(1.0);
        }
    }

    /// Node to add to the scene next to the car.
    pub fn debris(&self) -> &Gd<Node3D> {
        &self.debris
    }

    /// Dents the body around a hit and knocks off weakened parts.
    pub fn take_hit(&mut self, impact: &Impact, car: &Car) {
        if let ObstacleKind::Bush(_) = impact.struck {
            self.sounds.rustle.play();
            return;
        }
        let severity = impact.severity();
        self.sounds
            .crash
            .set_volume_db(lerp(-16.0, 2.0, severity.sqrt()));
        self.sounds
            .crash
            .set_pitch_scale(lerp(1.35, 0.85, severity));
        self.sounds.crash.play();
        if severity <= 0.0 {
            return;
        }

        let point = impact.local_point + Vec3::Y * car.spec.com_height;
        if severity > 0.3 {
            self.glass
                .set_shader_parameter("cracked", &1.0f32.to_variant());
        }

        for lamp in &mut self.headlights {
            let away = lamp.get_position() - vector(point);
            if severity * smoothstep(1.4, 0.3, away.length()) > 0.2 {
                lamp.set_visible(false);
            }
        }

        let mut i = 0;
        while i < self.parts.len() {
            let view = &mut self.parts[i];
            for surface in &mut view.surfaces {
                car_model::dent(
                    &mut surface.current,
                    &surface.original,
                    point,
                    impact.local_push,
                    severity,
                );
                if surface.kind == Material::Paint {
                    car_model::scrape(&mut surface.current, point, severity);
                }
            }
            let away = (view.centre - point) * Vec3::new(1.0, 0.5, 1.0);
            let share = smoothstep(1.7, 0.4, away.length());
            view.wear += severity * share;
            if share * severity > 0.12 {
                for surface in &mut view.surfaces {
                    if surface.kind == Material::HeadLamp {
                        surface.material = self.broken_lamp.clone().upcast();
                    }
                }
            }
            view.refresh();
            if view.wear > view.part.strength() {
                let view = self.parts.remove(i);
                let kick = car.rot * impact.local_push * impact.speed * 0.25;
                let velocity = car.vel * 0.75 + kick + Vec3::Y * (2.0 + severity * 3.0);
                self.throw(view.node.upcast(), view.centre, velocity);
            } else {
                i += 1;
            }
        }
    }

    /// Sends a node tumbling. `centre` is its middle in its own axes.
    pub fn throw(&mut self, mut node: Gd<Node3D>, centre: Vec3, velocity: Vec3) {
        let place = node.get_global_transform();
        if let Some(mut parent) = node.get_parent() {
            parent.remove_child(&node);
        }
        let mut pivot = Node3D::new_alloc();
        self.debris.add_child(&pivot);
        pivot.set_global_transform(Transform3D::new(place.basis, place * vector(centre)));
        node.set_transform(Transform3D::new(Basis::IDENTITY, -vector(centre)));
        pivot.add_child(&node);
        self.loose.push(Loose {
            pivot,
            velocity,
            spin: Vector3::new(velocity.z, 2.0, -velocity.x) * 0.45,
            age: 0.0,
        });
    }

    fn move_loose_parts(&mut self, track: &Track, delta: f32) {
        for part in &mut self.loose {
            part.age += delta;
            part.velocity.y -= 9.81 * delta;
            let mut place = part.pivot.get_global_transform();
            let turn = part.spin.length() * delta;
            if turn > 1e-4 {
                let turned = Basis::from_axis_angle(part.spin.normalized(), turn) * place.basis;
                place.basis = turned.orthonormalized();
            }
            place.origin += vector(part.velocity * delta);
            let floor = track.height(place.origin.x, place.origin.z) + 0.12;
            if place.origin.y < floor {
                place.origin.y = floor;
                part.velocity.y = part.velocity.y.abs() * 0.3;
                let grip = (1.0 - 4.0 * delta).max(0.0);
                part.velocity.x *= grip;
                part.velocity.z *= grip;
                part.spin *= grip;
            }
            part.pivot.set_global_transform(place);
        }
        self.loose.retain_mut(|part| {
            let keep = part.age < LOOSE_LIFETIME;
            if !keep {
                part.pivot.queue_free();
            }
            keep
        });
    }

    /// Moves everything to match the car. `blend` goes from the previous
    /// physics step (0) to the latest one (1).
    pub fn update(
        &mut self,
        last: &Car,
        car: &Car,
        blend: f32,
        track: &Track,
        throttle: f32,
        braking: bool,
        delta: f32,
    ) {
        let rot = last.rot.slerp(car.rot, blend);
        let pos = last.pos.lerp(car.pos, blend) - rot * Vec3::Y * car.spec.com_height;
        self.root.set_transform(Transform3D::new(
            Basis::from_quaternion(quaternion(rot)),
            vector(pos),
        ));

        for (i, (holder, spinner)) in self.wheels.iter_mut().enumerate() {
            let centre = last.wheel_centre(i).lerp(car.wheel_centre(i), blend);
            holder.set_position(vector(centre + Vec3::Y * car.spec.com_height));
            if i < 2 {
                let steer = lerp(last.steer_angle, car.steer_angle, blend);
                holder.set_rotation(Vector3::new(0.0, -steer, 0.0));
            }
            spinner.set_rotation(Vector3::new(-car.wheels[i].angle, 0.0, 0.0));
        }

        self.cockpit
            .show(lerp(last.steer_angle, car.steer_angle, blend), car);

        let speed = car.vel.length();
        for (side, cloud) in self.dust.iter_mut().enumerate() {
            let wheel = &car.wheels[2 + side];
            let effort =
                smoothstep(4.0, 26.0, speed) * 0.7 + smoothstep(0.8, 3.0, wheel.slip) * 0.6;
            let amount = wheel.surface.dust * effort.min(1.0) * f32::from(u8::from(wheel.grounded));
            cloud.set_emitting(amount > 0.04);
            cloud.set_amount_ratio(amount.clamp(0.05, 1.0));
            let centre = car.wheel_centre(2 + side);
            cloud.set_position(Vector3::new(centre.x, 0.12, centre.z + 0.25));
        }
        if let Some(leaves) = &mut self.leaves {
            let lying = car
                .wheels
                .iter()
                .filter(|wheel| wheel.grounded)
                .map(|wheel| wheel.surface.leaves)
                .fold(0.0, f32::max);
            let amount = lying * smoothstep(4.0, 24.0, speed);
            leaves.set_emitting(amount > 0.05);
            leaves.set_amount_ratio(amount.clamp(0.05, 1.0));
        }
        let glow: f32 = if braking { 3.0 } else { 0.35 };
        self.trim
            .set_shader_parameter("tail_glow", &glow.to_variant());
        let hurt = car.damage.engine;
        self.smoke.set_emitting(hurt > 0.35);
        self.smoke
            .set_amount_ratio(smoothstep(0.3, 1.0, hurt).max(0.1));

        self.play(car, throttle, speed);
        self.move_loose_parts(track, delta);
    }

    fn play(&mut self, car: &Car, throttle: f32, speed: f32) {
        let volume = |level: f32| 20.0 * level.max(0.001).log10();
        let grounded = car.wheels.iter().filter(|w| w.grounded).count() as f32 / 4.0;
        let slip = car.wheels.iter().map(|w| w.slip).sum::<f32>() / 4.0;
        let loose = car
            .wheels
            .iter()
            .map(|w| w.surface.dust.min(1.0))
            .sum::<f32>()
            / 4.0;
        self.sounds
            .engine
            .set_pitch_scale((car.rpm / sound::ENGINE_RPM).clamp(0.3, 3.0));
        self.sounds
            .engine
            .set_volume_db(volume(if car.engine_firing() {
                0.28 + 0.3 * throttle
            } else {
                0.02
            }));
        let rattle = smoothstep(1.0, 28.0, speed) * (0.4 + 0.6 * smoothstep(0.6, 2.5, slip));
        self.sounds
            .gravel
            .set_volume_db(volume(rattle * grounded * loose.max(0.12) * 0.75));
        self.sounds
            .gravel
            .set_pitch_scale(0.75 + 0.5 * smoothstep(0.0, 40.0, speed));
        let rumble = car.wheels.iter().map(|w| w.surface.rumble).sum::<f32>() / 4.0;
        self.sounds.setts.set_volume_db(volume(
            rumble * grounded * smoothstep(1.0, 14.0, speed) * 0.55,
        ));
        self.sounds
            .setts
            .set_pitch_scale(lerp(0.5, 1.7, smoothstep(2.0, 40.0, speed)));
        let squeal = smoothstep(1.3, 3.0, slip) * smoothstep(3.0, 9.0, speed);
        self.sounds.squeal.set_volume_db(volume(
            squeal * grounded * (1.0 - loose * 1.4).max(0.0) * 0.35,
        ));
    }

    /// Turns the looping sounds off while the game is paused.
    /// A box round the car, as what takes a cube from -1 to 1 there.
    pub fn bounds(&self) -> Transform3D {
        let scale = Basis::from_scale(self.reach.size / 2.0);
        self.root.get_global_transform() * Transform3D::new(scale, self.reach.center())
    }

    pub fn mute(&mut self) {
        for player in [
            &mut self.sounds.engine,
            &mut self.sounds.gravel,
            &mut self.sounds.setts,
            &mut self.sounds.squeal,
        ] {
            player.set_volume_db(-60.0);
        }
    }
}

/// Two lamps lighting the road, with visible beams in the cold air.
fn add_headlights(
    root: &mut Gd<Node3D>,
    at: [Vec3; 2],
    energy: f32,
    quality: Quality,
) -> Vec<Gd<Node3D>> {
    let fog = quality == Quality::High && Quality::desktop_renderer();
    at.into_iter()
        .map(|at| {
            let mut holder = Node3D::new_alloc();
            holder.set_position(vector(at));
            holder.set_rotation_degrees(Vector3::new(-3.5, -at.x * 5.0, 0.0));
            let mut lamp = SpotLight3D::new_alloc();
            lamp.set_color(Color::from_rgb(1.0, 0.9, 0.7));
            lamp.set_param(LightParam::ENERGY, energy);
            lamp.set_param(LightParam::RANGE, 60.0);
            lamp.set_param(LightParam::ATTENUATION, 0.9);
            lamp.set_param(LightParam::SPOT_ANGLE, 27.0);
            lamp.set_param(LightParam::SPOT_ATTENUATION, 1.3);
            // As bright in the air whatever the ground needs, and never so much
            // that it hides the road.
            lamp.set_param(LightParam::VOLUMETRIC_FOG_ENERGY, 10.0 / energy);
            lamp.set_shadow(quality == Quality::High);
            holder.add_child(&lamp);
            if !fog && quality != Quality::Low {
                holder.add_child(&beam());
            }
            root.add_child(&holder);
            holder
        })
        .collect()
}

/// A see-through cone standing in for light scattered by the air.
fn beam() -> Gd<MeshInstance3D> {
    const SIDES: u32 = 20;
    const LENGTH: f32 = 13.0;
    let mut cone = Mesh::default();
    for (t, radius) in [(0.0, 0.09), (0.35, 1.0), (1.0, 2.7)] {
        for k in 0..=SIDES {
            let angle = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            let out = Vec3::new(angle.cos(), angle.sin() * 0.6, 0.0);
            cone.vertex(
                out * radius - Vec3::Z * LENGTH * t,
                out.normalize(),
                Vec2::new(0.0, t),
                WHITE,
            );
        }
    }
    let row = SIDES + 1;
    for ring in 0..2 {
        for k in 0..SIDES {
            let a = ring * row + k;
            cone.indices
                .extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
        }
    }
    let mut material = convert::shader_material("res://shaders/beam.gdshader");
    material.set_shader_parameter("forwards", &1.0f32.to_variant());
    let mut shape = ArrayMesh::new_gd();
    add_surface(&mut shape, &cone, &material.upcast());
    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(&shape);
    node.set_layer_mask(UNREFLECTED);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    node
}

/// Dark smoke from under the bonnet of a hurt engine.
fn engine_smoke() -> Gd<GpuParticles3D> {
    let mut smoke = puffs(Puffs {
        colour: Color::from_rgb(0.2, 0.2, 0.21),
        amount: 40,
        lifetime: 1.8,
        direction: Vector3::new(0.0, 1.0, 0.3),
        gravity: Vector3::new(0.3, 1.2, 0.0),
        speed: (0.6, 1.6),
        size: 0.5,
    });
    smoke.set_position(Vector3::new(0.0, 0.9, -1.4));
    smoke
}

/// Leaves lifted off the road in the car's wake.
fn whirling_leaves() -> Gd<GpuParticles3D> {
    let mut look = StandardMaterial3D::new_gd();
    look.set_transparency(Transparency::ALPHA_SCISSOR);
    look.set_shading_mode(ShadingMode::PER_VERTEX);
    look.set_cull_mode(CullMode::DISABLED);
    look.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    look.set_billboard_mode(BillboardMode::PARTICLES);
    look.set_texture(
        TextureParam::ALBEDO,
        &convert::texture(&texture::single_leaf()),
    );
    let mut leaf = QuadMesh::new_gd();
    leaf.set_size(Vector2::new(0.15, 0.15));
    leaf.set_material(&look);

    let mut motion = ParticleProcessMaterial::new_gd();
    motion.set_emission_shape(EmissionShape::BOX);
    motion.set_emission_box_extents(Vector3::new(0.95, 0.05, 0.4));
    motion.set_direction(Vector3::new(0.0, 1.0, 0.5));
    motion.set_spread(42.0);
    motion.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 1.6);
    motion.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 5.0);
    motion.set_gravity(Vector3::new(0.3, -3.4, 0.0));
    motion.set_param_min(Parameter::DAMPING, 0.6);
    motion.set_param_max(Parameter::DAMPING, 1.6);
    motion.set_param_min(Parameter::ANGLE, 0.0);
    motion.set_param_max(Parameter::ANGLE, 360.0);
    motion.set_param_min(Parameter::ANGULAR_VELOCITY, -420.0);
    motion.set_param_max(Parameter::ANGULAR_VELOCITY, 420.0);
    motion.set_param_min(Parameter::SCALE, 0.6);
    motion.set_param_max(Parameter::SCALE, 1.2);
    motion.set_color_initial_ramp(&effects::ramp(&effects::LEAF_COLOURS));

    let mut leaves = GpuParticles3D::new_alloc();
    leaves.set_amount(90);
    leaves.set_lifetime(1.6);
    leaves.set_process_material(&motion);
    leaves.set_draw_pass_mesh(0, &leaf);
    leaves.set_use_local_coordinates(false);
    leaves.set_position(Vector3::new(0.0, 0.15, 1.7));
    leaves.set_layer_mask(UNREFLECTED);
    leaves.set_visibility_aabb(Aabb::new(
        Vector3::new(-20.0, -8.0, -20.0),
        Vector3::new(40.0, 24.0, 90.0),
    ));
    leaves.set_emitting(false);
    leaves
}

struct Puffs {
    colour: Color,
    amount: i32,
    lifetime: f64,
    direction: Vector3,
    gravity: Vector3,
    speed: (f32, f32),
    size: f32,
}

/// Dust, water or snow thrown up by the tyres.
fn dust_cloud(season: Season) -> Gd<GpuParticles3D> {
    puffs(match season {
        // Muddy water: heavy, and soon back on the road.
        Season::Spring => Puffs {
            colour: Color::from_rgb(0.66, 0.66, 0.63),
            amount: 64,
            lifetime: 0.8,
            direction: Vector3::new(0.0, 0.8, 1.0),
            gravity: Vector3::new(0.0, -5.0, 0.0),
            speed: (2.0, 5.5),
            size: 0.55,
        },
        // Damp ground gives up less dust than in summer.
        Season::Autumn => Puffs {
            colour: Color::from_rgb(0.5, 0.42, 0.32),
            amount: 36,
            lifetime: 1.2,
            direction: Vector3::new(0.0, 0.7, 1.0),
            gravity: Vector3::new(0.3, 0.1, 0.0),
            speed: (1.0, 3.0),
            size: 0.8,
        },
        Season::Summer => Puffs {
            colour: Color::from_rgb(0.66, 0.57, 0.45),
            amount: 48,
            lifetime: 1.5,
            direction: Vector3::new(0.0, 0.7, 1.0),
            gravity: Vector3::new(0.4, 0.25, 0.0),
            speed: (1.0, 3.2),
            size: 1.0,
        },
        // Heavier: thrown higher, then falls back.
        Season::Winter => Puffs {
            colour: Color::from_rgb(0.88, 0.92, 1.0),
            amount: 72,
            lifetime: 1.1,
            direction: Vector3::new(0.0, 0.9, 1.0),
            gravity: Vector3::new(0.3, -2.6, 0.0),
            speed: (1.6, 5.0),
            size: 0.7,
        },
    })
}

fn puffs(kind: Puffs) -> Gd<GpuParticles3D> {
    let mut look = StandardMaterial3D::new_gd();
    look.set_transparency(Transparency::ALPHA);
    look.set_shading_mode(ShadingMode::PER_VERTEX);
    look.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    look.set_billboard_mode(BillboardMode::PARTICLES);
    look.set_texture(TextureParam::ALBEDO, &convert::texture(&texture::puff()));
    let mut quad = QuadMesh::new_gd();
    quad.set_size(Vector2::new(1.0, 1.0));
    quad.set_material(&look);

    let curve = |points: &[(f32, f32)]| {
        let mut curve = Curve::new_gd();
        curve.set_max_value(4.0);
        for (x, y) in points {
            curve.add_point(Vector2::new(*x, *y));
        }
        let mut texture = CurveTexture::new_gd();
        texture.set_curve(&curve);
        texture
    };
    let mut motion = ParticleProcessMaterial::new_gd();
    motion.set_direction(kind.direction);
    motion.set_spread(28.0);
    motion.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, kind.speed.0);
    motion.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, kind.speed.1);
    motion.set_gravity(kind.gravity);
    motion.set_param_min(Parameter::DAMPING, 1.0);
    motion.set_param_max(Parameter::DAMPING, 2.0);
    motion.set_param_min(Parameter::ANGLE, 0.0);
    motion.set_param_max(Parameter::ANGLE, 360.0);
    motion.set_param_min(Parameter::SCALE, 0.55 * kind.size);
    motion.set_param_max(Parameter::SCALE, kind.size);
    motion.set_param_texture(
        Parameter::SCALE,
        &curve(&[(0.0, 0.5), (0.3, 1.7), (1.0, 3.6)]),
    );
    motion.set_alpha_curve(&curve(&[(0.0, 0.0), (0.06, 0.62), (0.4, 0.3), (1.0, 0.0)]));
    motion.set_color(kind.colour);

    let mut cloud = GpuParticles3D::new_alloc();
    cloud.set_amount(kind.amount);
    cloud.set_lifetime(kind.lifetime);
    cloud.set_process_material(&motion);
    cloud.set_draw_pass_mesh(0, &quad);
    cloud.set_use_local_coordinates(false);
    cloud.set_visibility_aabb(Aabb::new(
        Vector3::new(-20.0, -8.0, -20.0),
        Vector3::new(40.0, 24.0, 90.0),
    ));
    cloud.set_emitting(false);
    cloud
}
