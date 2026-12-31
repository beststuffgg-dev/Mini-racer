//! What the player has chosen, kept in their own folder.

use godot::classes::{ConfigFile, RenderingServer};
use godot::prelude::*;
use racer_core::field::RIVALS;
use racer_core::garage::Model;
use racer_core::track::{Course, LAPS, Season};

const FILE: &str = "user://settings.cfg";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    pub const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];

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

    /// Share of the screen's resolution that the scene is drawn at.
    pub fn render_scale(self) -> f32 {
        [0.65, 0.85, 1.0][self as usize]
    }

    /// Size of the reflection as a share of the screen, if there is one.
    pub fn mirror_scale(self) -> Option<f32> {
        [None, Some(0.3), Some(0.5)][self as usize]
    }

    /// How far detailed trees and grass reach, compared to the highest level.
    pub fn detail_reach(self) -> f32 {
        [0.6, 0.8, 1.0][self as usize]
    }

    /// Beyond this, tree shadows come from a map made while loading.
    pub fn shadow_distance(self) -> f32 {
        [36.0, 52.0, 90.0][self as usize]
    }

    pub fn snowflakes(self) -> i32 {
        [0, 260, 700][self as usize]
    }
}

pub fn season_name(season: Season) -> &'static str {
    match season {
        Season::Spring => "spring",
        Season::Summer => "summer",
        Season::Autumn => "autumn",
        Season::Winter => "winter",
    }
}

/// A number with a comma between thousands.
pub fn thousands(number: u32) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// What to expect of the road.
pub fn conditions(course: Course, season: Season) -> &'static str {
    match (course, season) {
        (Course::Stage, Season::Spring) => "Damp gravel, mud and deep puddles.",
        (Course::Stage, Season::Summer) => "Dry gravel and dirt, with stretches of tarmac.",
        (Course::Stage, Season::Autumn) => "Gravel and mud under wet leaves.",
        (Course::Stage, Season::Winter) => "Packed snow and ice, at dusk.",
        (Course::Circuit, Season::Spring) => "Wet tarmac with standing water.",
        (Course::Circuit, Season::Summer) => "Dry tarmac with kerbs to ride.",
        (Course::Circuit, Season::Autumn) => "Dry tarmac with slippery leaves.",
        (Course::Circuit, Season::Winter) => "Ice, polished smooth.",
        (Course::Offroad, Season::Spring) => "Deep mud, puddles and jumps.",
        (Course::Offroad, Season::Summer) => "Sand, dirt and jumps.",
        (Course::Offroad, Season::Autumn) => "Mud, leaves and jumps.",
        (Course::Offroad, Season::Winter) => "Deep snow and jumps.",
        (Course::Street, Season::Winter) => "City streets at night, salted but slippery.",
        (Course::Street, Season::Autumn) => "Wet city streets at night, with fallen leaves.",
        (Course::Street, _) => "Wet city streets at night.",
        (Course::Drag, Season::Summer) => "Dry tarmac.",
        (Course::Drag, Season::Autumn) => "Dry tarmac with fallen leaves.",
        (Course::Drag, Season::Spring) => "Wet tarmac.",
        (Course::Drag, Season::Winter) => "Ice. Easy on the throttle.",
    }
}

/// What the race is about.
pub fn rules(course: Course) -> String {
    match course {
        Course::Stage => "Alone against the clock, from start to finish.".into(),
        Course::Drag => "A quarter mile against one rival. You change gear.".into(),
        Course::Circuit | Course::Offroad | Course::Street => {
            format!("{LAPS} laps against {RIVALS} rivals.")
        }
    }
}

/// As the player reads it.
pub fn course_name(course: Course) -> &'static str {
    match course {
        Course::Stage => "Rally",
        Course::Circuit => "Circuit",
        Course::Offroad => "Off-road",
        Course::Street => "Street",
        Course::Drag => "Drag",
    }
}

/// Name in settings and saved times. Never change one.
pub fn course_id(course: Course) -> &'static str {
    match course {
        Course::Stage => "stage",
        Course::Circuit => "circuit",
        Course::Offroad => "offroad",
        Course::Street => "street",
        Course::Drag => "drag",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub course: Course,
    pub car: Model,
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
        let season = text("season");
        let car = text("car");
        let course = text("course");
        Self {
            course: Course::ALL
                .into_iter()
                .find(|c| course_id(*c) == course)
                .unwrap_or_default(),
            car: Model::ALL
                .into_iter()
                .find(|m| m.id() == car)
                .unwrap_or_default(),
            season: Season::ALL
                .into_iter()
                .find(|s| season_name(*s) == season)
                .unwrap_or_default(),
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
            ("course", course_id(self.course)),
            ("car", self.car.id()),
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
