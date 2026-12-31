//! Command line switches for testing.

use godot::classes::Os;
use godot::prelude::*;
use racer_core::garage::Model;
use racer_core::track::Season;

use crate::settings::{Quality, season_name};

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
    /// Raises the eye while looking that way.
    pub above: f32,
    pub car: Option<Model>,
    pub season: Option<Season>,
    pub quality: Option<Quality>,
    pub seed: Option<u32>,
    pub start_at: Option<f32>,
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
                "--stats" => switches.stats = true,
                "--orbit" => switches.orbit = true,
                "--touch" => switches.touch = true,
                "--low" => switches.quality = Some(Quality::Low),
                "--medium" => switches.quality = Some(Quality::Medium),
                "--high" => switches.quality = Some(Quality::High),
                "--car" => {
                    switches.car = Model::ALL.into_iter().find(|m| m.id() == value);
                }
                "--seed" => switches.seed = value.parse().ok(),
                "--at" => switches.start_at = value.parse().ok(),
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
}
