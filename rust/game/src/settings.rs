//! What the player has chosen, kept in their own folder.

use godot::classes::{ConfigFile, RenderingServer};
use godot::prelude::*;
use racer_core::track::Season;

const FILE: &str = "user://settings.cfg";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];

    /// Phones use Godot's lighter renderer, which cannot do everything.
    pub fn desktop_renderer() -> bool {
        RenderingServer::singleton().get_current_rendering_method() == "forward_plus"
    }

    fn suited_to_device() -> Self {
        if Self::desktop_renderer() {
            Quality::High
        } else {
            Quality::Medium
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Quality::Low => "low",
            Quality::Medium => "medium",
            Quality::High => "high",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    /// Share of the screen's resolution that the scene is drawn at.
    pub fn render_scale(self) -> f32 {
        [0.65, 0.85, 1.0][self as usize]
    }

    /// Size of the reflection as a share of the screen, if there is one.
    pub fn mirror_scale(self) -> Option<f32> {
        [None, Some(0.3), Some(0.5)][self as usize]
    }

    pub fn shadow_distance(self) -> f32 {
        [45.0, 75.0, 110.0][self as usize]
    }

    pub fn snowflakes(self) -> i32 {
        [0, 260, 700][self as usize]
    }
}

pub fn season_name(season: Season) -> &'static str {
    match season {
        Season::Summer => "summer",
        Season::Winter => "winter",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub season: Season,
    pub quality: Quality,
    pub motion_blur: bool,
}

impl Settings {
    pub fn load() -> Self {
        let mut file = ConfigFile::new_gd();
        // A missing file just means nothing has been changed yet.
        let _ = file.load(FILE);
        let text = |key: &str| {
            file.get_value_ex("settings", key)
                .default(&"".to_variant())
                .done()
                .to_string()
        };
        let quality = text("quality");
        Self {
            season: match text("season").as_str() {
                "summer" => Season::Summer,
                _ => Season::Winter,
            },
            quality: Quality::ALL
                .into_iter()
                .find(|q| q.name() == quality)
                .unwrap_or_else(Quality::suited_to_device),
            motion_blur: text("motion_blur") != "off",
        }
    }

    pub fn save(&self) {
        let mut file = ConfigFile::new_gd();
        let blur = if self.motion_blur { "on" } else { "off" };
        for (key, value) in [
            ("season", season_name(self.season)),
            ("quality", self.quality.name()),
            ("motion_blur", blur),
        ] {
            file.set_value("settings", key, &value.to_variant());
        }
        let result = file.save(FILE);
        if result != godot::global::Error::OK {
            godot_error!("Could not save settings: {result:?}");
        }
    }
}
