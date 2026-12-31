//! What the player has chosen, kept in their own folder.

use godot::classes::{ConfigFile, RenderingServer};
use godot::prelude::*;
use racer_core::field::RIVALS;
use racer_core::garage::Model;
use racer_core::music::Station;
use racer_core::track::{Course, Event, LAPS, Season};

use crate::ui_scale::UiScale;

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
        [50.0, 80.0, 140.0][self as usize]
    }

    pub fn snowflakes(self) -> i32 {
        [0, 260, 700][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loudness {
    Off,
    Quiet,
    Medium,
    Loud,
}

impl Loudness {
    pub const ALL: [Loudness; 4] = [
        Loudness::Off,
        Loudness::Quiet,
        Loudness::Medium,
        Loudness::Loud,
    ];

    fn name(self) -> &'static str {
        ["off", "quiet", "medium", "loud"][self as usize]
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }

    /// Compared to how sounds are made.
    pub fn decibels(self) -> f32 {
        [-80.0, -13.0, -7.0, -2.0][self as usize]
    }
}

/// How sharp the scene is drawn; the menus and dials always are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Whatever suits the graphics level, and less if the device is too slow.
    Auto,
    Half,
    Most,
    Full,
}

impl Resolution {
    pub const ALL: [Resolution; 4] = [
        Resolution::Auto,
        Resolution::Half,
        Resolution::Most,
        Resolution::Full,
    ];

    fn name(self) -> &'static str {
        ["auto", "half", "most", "full"][self as usize]
    }

    /// Share of the screen's own resolution, if it is a fixed one.
    pub fn scale(self) -> Option<f32> {
        [None, Some(0.5), Some(0.75), Some(1.0)][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vibration {
    Off,
    Light,
    Strong,
}

impl Vibration {
    pub const ALL: [Vibration; 3] = [Vibration::Off, Vibration::Light, Vibration::Strong];

    fn name(self) -> &'static str {
        ["off", "light", "strong"][self as usize]
    }

    pub fn strength(self) -> f32 {
        [0.0, 0.5, 1.0][self as usize]
    }
}

/// What to steer with on a touch screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Steering {
    /// Pucks to slide, for steering and for the pedals.
    #[default]
    Sliders,
    /// Two arrows and two pedals to press.
    Arrows,
    /// A wheel to turn and two pedals to press.
    Wheel,
}

impl Steering {
    pub const ALL: [Steering; 3] = [Steering::Sliders, Steering::Arrows, Steering::Wheel];

    fn name(self) -> &'static str {
        ["sliders", "arrows", "wheel"][self as usize]
    }
}

/// The station after this one, or before it; between the last and the first
/// the radio is off.
pub fn next_station(station: Option<Station>, by: isize) -> Option<Station> {
    let count = Station::ALL.len() as isize + 1;
    let now = station.map_or(count - 1, |station| station as isize);
    Station::ALL
        .get((now + by).rem_euclid(count) as usize)
        .copied()
}

/// Name in settings of the radio being off.
const SILENCE: &str = "none";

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

/// The time of day, as the player reads it.
pub fn time_name(event: Event) -> &'static str {
    match event.night {
        true => "at night",
        // Country races in winter start late in the day.
        false if event.dark() => "at dusk",
        false => "by day",
    }
}

/// Season and time of day.
pub fn setting(event: Event) -> String {
    format!("{} {}", season_name(event.season), time_name(event))
}

/// What to expect of the road.
pub fn conditions(event: Event) -> String {
    let ground = match (event.course, event.season) {
        (Course::Stage, Season::Spring) => "Damp gravel, mud and deep puddles",
        (Course::Stage, Season::Summer) => "Dry gravel and dirt, with stretches of tarmac",
        (Course::Stage, Season::Autumn) => "Gravel and mud under wet leaves",
        (Course::Stage, Season::Winter) => "Packed snow and ice",
        (Course::Circuit, Season::Spring) => "Wet tarmac with standing water",
        (Course::Circuit, Season::Summer) => "Dry tarmac with kerbs to ride",
        (Course::Circuit, Season::Autumn) => "Dry tarmac with slippery leaves",
        (Course::Circuit, Season::Winter) => "Ice, polished smooth",
        (Course::Offroad, Season::Spring) => "Deep mud, puddles and jumps",
        (Course::Offroad, Season::Summer) => "Sand, dirt and jumps",
        (Course::Offroad, Season::Autumn) => "Mud, leaves and jumps",
        (Course::Offroad, Season::Winter) => "Deep snow and jumps",
        (Course::Street, Season::Winter) => "City streets, salted but slippery",
        (Course::Street, Season::Autumn) => "Wet city streets with fallen leaves",
        (Course::Street, _) => "Wet city streets",
        (Course::Drag, Season::Summer) => "Dry tarmac",
        (Course::Drag, Season::Autumn) => "Dry tarmac with fallen leaves",
        (Course::Drag, Season::Spring) => "Wet tarmac",
        (Course::Drag, Season::Winter) => "Ice, so go easy on the throttle",
    };
    format!("{ground}, {}.", time_name(event))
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
    /// Whether to race at night.
    pub night: bool,
    pub quality: Quality,
    pub resolution: Resolution,
    pub motion_blur: bool,
    pub ui_scale: UiScale,
    /// What the radio is tuned to, if it is on.
    pub station: Option<Station>,
    pub music: Loudness,
    /// The engine, tyres and everything else.
    pub effects: Loudness,
    pub vibration: Vibration,
    pub steering: Steering,
    /// Steering on the right and pedals on the left.
    pub swapped: bool,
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
        let (resolution, vibration) = (text("resolution"), text("vibration"));
        let steering = text("steering");
        let ui_scale = text("ui_scale");
        let season = text("season");
        let car = text("car");
        let course = text("course");
        let station = text("station");
        Self {
            course: Course::ALL
                .into_iter()
                .find(|c| course_id(*c) == course)
                .unwrap_or_default(),
            car: Model::from_id(&car).unwrap_or_default(),
            season: Season::ALL
                .into_iter()
                .find(|s| season_name(*s) == season)
                .unwrap_or_default(),
            quality: Quality::ALL
                .into_iter()
                .find(|q| q.name() == quality)
                .unwrap_or_else(Quality::suited_to_device),
            night: match text("night").as_str() {
                // Not chosen yet.
                "" => course == course_id(Course::Street),
                night => night == "on",
            },
            resolution: Resolution::ALL
                .into_iter()
                .find(|r| r.name() == resolution)
                .unwrap_or(Resolution::Auto),
            motion_blur: text("motion_blur") != "off",
            ui_scale: UiScale::ALL
                .into_iter()
                .find(|s| s.name() == ui_scale)
                .unwrap_or_default(),
            station: if station == SILENCE {
                None
            } else {
                let known = Station::ALL.into_iter().find(|s| s.name() == station);
                Some(known.unwrap_or_default())
            },
            music: Loudness::from_name(&text("music")).unwrap_or(Loudness::Medium),
            effects: Loudness::from_name(&text("effects")).unwrap_or(Loudness::Medium),
            vibration: Vibration::ALL
                .into_iter()
                .find(|v| v.name() == vibration)
                .unwrap_or(Vibration::Strong),
            steering: Steering::ALL
                .into_iter()
                .find(|s| s.name() == steering)
                .unwrap_or_default(),
            swapped: text("swapped") == "on",
        }
    }

    pub fn save(&self) {
        let mut file = ConfigFile::new_gd();
        let switch = |on| if on { "on" } else { "off" };
        for (key, value) in [
            ("course", course_id(self.course)),
            ("car", self.car.id()),
            ("season", season_name(self.season)),
            ("quality", self.quality.name()),
            ("night", switch(self.night)),
            ("resolution", self.resolution.name()),
            ("motion_blur", switch(self.motion_blur)),
            ("ui_scale", self.ui_scale.name()),
            ("station", self.station.map_or(SILENCE, Station::name)),
            ("music", self.music.name()),
            ("effects", self.effects.name()),
            ("vibration", self.vibration.name()),
            ("steering", self.steering.name()),
            ("swapped", switch(self.swapped)),
        ] {
            file.set_value("settings", key, &value.to_variant());
        }
        let result = file.save(FILE);
        if result != godot::global::Error::OK {
            godot_error!("Could not save settings: {result:?}");
        }
    }
}
