//! Command line switches for testing.

use godot::classes::{Camera3D, Engine, Os};
use godot::prelude::*;
use racer_core::career::{EVENTS, Entry};
use racer_core::garage::Model;
use racer_core::glam::{Quat, Vec3};
use racer_core::track::{Course, Season};

use crate::camera::Shot;
use crate::convert::vector;
use crate::settings::{Quality, course_id, season_name};

/// They come after `--`.
#[derive(Default)]
pub struct Switches {
    pub demo: bool,
    /// Drive straight on, into whatever is there.
    pub crash: bool,
    pub touch: bool,
    /// Print what every tenth frame costs to draw.
    pub stats: bool,
    /// Circle the car with the camera, to look at its model.
    pub orbit: bool,
    pub look: f32,
    /// Start in the driver's seat.
    pub inside: bool,
    /// Start with the view over the bonnet.
    pub bonnet: bool,
    /// For the pictures on the cards in the menus: the car from the front, with
    /// nothing drawn over it.
    pub portrait: bool,
    /// Raises the eye while looking that way.
    pub above: f32,
    pub course: Option<Course>,
    pub car: Option<Model>,
    pub season: Option<Season>,
    pub quality: Option<Quality>,
    pub seed: Option<u32>,
    pub start_at: Option<f32>,
    /// An event of the career, by number.
    pub entry: Option<Entry>,
    /// At another time of day than usual.
    pub unusual: bool,
}

impl Switches {
    pub fn read() -> Self {
        let mut switches = Self::default();
        for argument in Os::singleton().get_cmdline_user_args().as_slice() {
            let argument = argument.to_string();
            let (name, value) = argument.split_once('=').unwrap_or((&argument, ""));
            match name {
                "--demo" => switches.demo = true,
                "--crash" => switches.crash = true,
                "--look" => {
                    switches.look = value.parse::<f32>().unwrap_or(0.0).to_radians();
                }
                "--above" => switches.above = value.parse().unwrap_or(0.0),
                "--inside" => switches.inside = true,
                "--bonnet" => switches.bonnet = true,
                "--portrait" => switches.portrait = true,
                "--stats" => switches.stats = true,
                "--orbit" => switches.orbit = true,
                "--unusual" => switches.unusual = true,
                "--touch" => switches.touch = true,
                "--low" => switches.quality = Some(Quality::Low),
                "--medium" => switches.quality = Some(Quality::Medium),
                "--high" => switches.quality = Some(Quality::High),
                "--car" => {
                    switches.car = Model::from_id(value);
                }
                "--seed" => switches.seed = value.parse().ok(),
                "--at" => switches.start_at = value.parse().ok(),
                "--entry" => {
                    let number: Option<usize> = value.parse().ok();
                    switches.entry = number.filter(|n| *n < EVENTS).map(Entry);
                }
                _ if let Some(course) = Course::ALL
                    .into_iter()
                    .find(|c| name == format!("--{}", course_id(*c))) =>
                {
                    switches.course = Some(course);
                }
                _ => {
                    let season = Season::ALL
                        .into_iter()
                        .find(|s| name == format!("--{}", season_name(*s)));
                    if season.is_none() {
                        godot_warn!("Unknown switch {argument}");
                    }
                    switches.season = season.or(switches.season);
                }
            }
        }
        switches
    }

    /// Takes the camera for a look around, if one was asked for.
    pub fn point_camera(&self, camera: &mut Gd<Camera3D>, shot: &Shot) -> bool {
        let (pos, rot) = shot.place();
        if self.portrait {
            let ahead = rot * Vec3::NEG_Z;
            let flat = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero();
            let aside = flat.cross(Vec3::Y);
            // Larger cars are seen from further away, so that all of them fit
            // on a card. The car is above the middle, clear of the words.
            let half = shot.car.spec.half_size;
            let away = (half.x + half.z) * 0.42;
            let eye = pos + (flat * 6.6 - aside * 3.1) * away + Vec3::Y * 0.9;
            camera.set_fov(29.0);
            camera.look_at_from_position(vector(eye), vector(pos + flat * 0.4));
            return true;
        }
        if self.orbit {
            // Looking one way as well holds the camera still, close to the car.
            let (angle, away, up) = if self.look == 0.0 {
                let frames = Engine::singleton().get_process_frames();
                (0.6 + frames as f32 * 0.7, 4.6, 1.1)
            } else {
                (self.look, 2.9, 0.5)
            };
            let way = Quat::from_rotation_y(angle) * Vec3::Z;
            let way = if self.look == 0.0 { way } else { rot * way };
            let eye = pos + way * away + Vec3::Y * up;
            camera.set_fov(50.0);
            camera.look_at_from_position(vector(eye), vector(pos));
            return true;
        }
        if self.inside && self.look != 0.0 {
            // The driver turns their head, and looks down a little.
            let eye = pos + rot * (shot.driver - Vec3::Y * shot.car.spec.com_height);
            let way = rot * Quat::from_rotation_y(self.look) * Vec3::new(0.0, -0.55, -1.0);
            camera.set_fov(75.0);
            camera.look_at_from_position(vector(eye), vector(eye + way));
            return true;
        }
        if self.look != 0.0 || self.above != 0.0 {
            // Towards one side of the road, from above the far side of the car.
            let turn = Quat::from_rotation_y(self.look);
            let way = turn * rot * Vec3::NEG_Z;
            let eye = pos - way * 6.0 + Vec3::Y * (2.4 + self.above);
            camera.look_at_from_position(vector(eye), vector(eye + way * 10.0 - Vec3::Y * 2.0));
            return true;
        }
        false
    }
}
