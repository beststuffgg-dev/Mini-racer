//! Sky, sun, fog and colour grade of each season.

use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::image::Format;
use godot::classes::light_3d::Param as LightParam;
use godot::classes::rendering_server::ShadowQuality;
use godot::classes::{
    DirectionalLight3D, Environment, Image, ImageTexture3D, RenderingServer, Sky, WorldEnvironment,
    directional_light_3d,
};
use godot::prelude::*;
use racer_core::glam::Vec3;
use racer_core::ground::Season;
use racer_core::track::{Course, Event};
use racer_core::{stock, texture};

use crate::convert;
use crate::settings::Quality;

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
    /// Thickness of the air that light beams show up in, on High.
    haze: f32,
    /// How far clouds have closed the sky; 0 is a fair day.
    clouds: f32,
    /// How bright the stars are.
    stars: f32,
}

impl Light {
    /// Points from the ground to the sun.
    fn to_sun(&self) -> Vec3 {
        let (above, around) = (self.sun_at.0.to_radians(), self.sun_at.1.to_radians());
        Vec3::new(
            above.cos() * around.sin(),
            above.sin(),
            above.cos() * around.cos(),
        )
    }

    /// Share of its light that level ground keeps in the shade.
    fn shade_tone(&self) -> Color {
        let sky = self.zenith.lerp(self.horizon, 0.5);
        let share = |sky: f32, bounce: f32, sun: f32| {
            let shade = self.ambient * (0.62 * sky + 0.38 * bounce);
            shade / (shade + self.sun_energy * self.to_sun().y * sun)
        };
        Color::from_rgb(
            share(sky.r, self.bounce.r, self.sun.r),
            share(sky.g, self.bounce.g, self.sun.g),
            share(sky.b, self.bounce.b, self.sun.b),
        )
    }

    /// A city under low cloud, which glows with the light of its lamps.
    fn night(season: Season) -> Light {
        let rgb = Color::from_rgb;
        let snowy = season == Season::Winter;
        Light {
            zenith: rgb(0.14, 0.17, 0.27),
            horizon: rgb(0.36, 0.3, 0.3),
            ground: rgb(0.2, 0.19, 0.2),
            sun_glow: rgb(0.12, 0.14, 0.2),
            dusk: 0.0,
            cloud_light: rgb(0.34, 0.29, 0.31),
            cloud_dark: rgb(0.19, 0.19, 0.25),
            sun: rgb(0.62, 0.74, 1.0),
            sun_energy: 0.22,
            sun_at: (58.0, 150.0),
            bounce: rgb(0.28, 0.29, 0.38),
            ambient: if snowy { 1.15 } else { 0.95 },
            exposure: 1.15,
            fog: rgb(0.27, 0.24, 0.26),
            fog_density: 0.0045,
            haze: 0.018,
            clouds: 0.12,
            stars: 0.0,
        }
    }

    /// The same city by day. The sun is high enough to reach into the streets.
    fn between_houses(season: Season) -> Light {
        let day = Light::of(season);
        let (above, around) = day.sun_at;
        Light {
            sun_at: (above.max(34.0), around),
            dusk: day.dusk * 0.3,
            haze: 0.0,
            ..day
        }
    }

    /// Open country under a full moon. The moon gives more light than a real
    /// one, so that the road can be read beyond the headlights.
    fn moonlit(season: Season) -> Light {
        let rgb = Color::from_rgb;
        let day = Light::of(season);
        let snowy = season == Season::Winter;
        Light {
            zenith: rgb(0.11, 0.15, 0.27),
            horizon: rgb(0.3, 0.36, 0.48),
            ground: rgb(0.13, 0.15, 0.2),
            sun_glow: rgb(0.2, 0.26, 0.38),
            dusk: 0.0,
            cloud_light: rgb(0.32, 0.37, 0.48),
            cloud_dark: rgb(0.13, 0.16, 0.26),
            sun: rgb(0.62, 0.76, 1.0),
            sun_energy: if snowy { 0.3 } else { 0.7 },
            sun_at: (33.0, 160.0),
            bounce: rgb(0.34, 0.4, 0.54),
            ambient: if snowy { 0.9 } else { 1.7 },
            exposure: 1.2,
            fog: rgb(0.17, 0.21, 0.31),
            fog_density: day.fog_density,
            haze: 0.01,
            clouds: day.clouds * 0.5,
            stars: 1.0,
        }
    }

    fn over(event: Event) -> Light {
        match (event.course, event.night) {
            (Course::Street, true) => Light::night(event.season),
            (Course::Street, false) => Light::between_houses(event.season),
            (_, true) => Light::moonlit(event.season),
            (_, false) => Light::of(event.season),
        }
    }

    fn of(season: Season) -> Light {
        let rgb = Color::from_rgb;
        match season {
            // The sun coming through after a shower.
            Season::Spring => Light {
                zenith: rgb(0.2, 0.4, 0.68),
                horizon: rgb(0.74, 0.82, 0.86),
                ground: rgb(0.24, 0.28, 0.17),
                sun_glow: rgb(1.0, 0.88, 0.66),
                dusk: 0.0,
                cloud_light: rgb(1.0, 1.0, 0.98),
                cloud_dark: rgb(0.48, 0.54, 0.62),
                sun: rgb(1.0, 0.95, 0.84),
                sun_energy: 1.3,
                sun_at: (31.0, 148.0),
                bounce: rgb(0.6, 0.64, 0.52),
                ambient: 1.15,
                exposure: 1.05,
                fog: rgb(0.7, 0.77, 0.8),
                fog_density: 0.0034,
                haze: 0.0,
                clouds: 0.1,
                stars: 0.0,
            },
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
                haze: 0.0,
                clouds: 0.0,
                stars: 0.0,
            },
            // Mist with the low sun behind it.
            Season::Autumn => Light {
                zenith: rgb(0.3, 0.45, 0.64),
                horizon: rgb(0.8, 0.77, 0.7),
                ground: rgb(0.34, 0.27, 0.18),
                sun_glow: rgb(1.0, 0.7, 0.36),
                dusk: 0.2,
                cloud_light: rgb(1.0, 0.92, 0.8),
                cloud_dark: rgb(0.6, 0.58, 0.58),
                sun: rgb(1.0, 0.81, 0.56),
                sun_energy: 1.75,
                sun_at: (17.0, 150.0),
                bounce: rgb(0.58, 0.57, 0.54),
                ambient: 1.0,
                exposure: 1.0,
                fog: rgb(0.66, 0.66, 0.65),
                fog_density: 0.0056,
                haze: 0.013,
                clouds: 0.04,
                stars: 0.0,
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
                haze: 0.011,
                clouds: 0.0,
                stars: 0.0,
            },
        }
    }
}

/// Which way the sun or the moon is, and how dark shadows are on the ground.
pub fn sunlight(event: Event) -> (Vec3, Color) {
    let light = Light::over(event);
    (light.to_sun(), light.shade_tone())
}

/// What the shine on cars shows of the world: settings of the shaders that use
/// `car.gdshaderinc`.
pub fn mirrored(event: Event) -> [(&'static str, Variant); 5] {
    let light = Light::over(event);
    let street = event.course == Course::Street;
    let linear = |colour: Color| {
        let linear = colour.srgb_to_linear() * light.ambient;
        Vector3::new(linear.r, linear.g, linear.b).to_variant()
    };
    let skyline = match event.season {
        _ if street && event.night => Color::from_rgb(0.16, 0.14, 0.15),
        _ if street => Color::from_rgb(0.36, 0.33, 0.31),
        _ if event.night => Color::from_rgb(0.08, 0.1, 0.14),
        Season::Spring | Season::Summer => Color::from_rgb(0.2, 0.27, 0.15),
        Season::Autumn => Color::from_rgb(0.36, 0.25, 0.14),
        Season::Winter => Color::from_rgb(0.3, 0.33, 0.4),
    };
    [
        ("sky_high", linear(light.zenith)),
        ("sky_low", linear(light.horizon)),
        ("below", linear(light.ground)),
        ("skyline", linear(skyline)),
        (
            "windows",
            f32::from(u8::from(street && event.night)).to_variant(),
        ),
    ]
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

/// Real shadows start to fade at this share of their distance.
pub const SHADOW_FADE: f32 = 0.7;

pub fn add_light(root: &mut Gd<Node3D>, event: Event, quality: Quality) -> Gd<Environment> {
    let season = event.season;
    let light = Light::over(event);
    let desktop = Quality::desktop_renderer();
    let mut sky_material = convert::shader_material("res://shaders/sky.gdshader");
    for (name, value) in [
        (
            "noise_map",
            convert::texture(stock::noise_map()).to_variant(),
        ),
        ("zenith", light.zenith.to_variant()),
        ("horizon", light.horizon.to_variant()),
        ("ground", light.ground.to_variant()),
        ("sun_glow", light.sun_glow.to_variant()),
        ("dusk", light.dusk.to_variant()),
        ("cloud_light", light.cloud_light.to_variant()),
        ("cloud_dark", light.cloud_dark.to_variant()),
        ("clouds", light.clouds.to_variant()),
        ("stars", light.stars.to_variant()),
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
    if event.dark() && quality != Quality::Low {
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
    if desktop && quality == Quality::High && light.haze > 0.0 {
        environment.set_volumetric_fog_enabled(true);
        environment.set_volumetric_fog_density(light.haze);
        environment.set_volumetric_fog_albedo(Color::from_rgb(0.92, 0.93, 0.95));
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
    sun.set_param(LightParam::SHADOW_FADE_START, SHADOW_FADE);
    sun.set_param(LightParam::SHADOW_SPLIT_1_OFFSET, 0.2);
    sun.set_param(LightParam::SHADOW_BLUR, 1.4);
    if above < 20.0 {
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
