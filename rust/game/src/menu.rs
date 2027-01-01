//! The pages shown while nobody drives: the main menu, its settings, and what
//! covers a paused or finished race.

use godot::classes::base_button::ActionMode;
use godot::classes::control::SizeFlags;
use godot::classes::{Button, ButtonGroup, Control, DisplayServer, GridContainer, Label, LineEdit};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use racer_core::garage::Model;
use racer_core::parts::Slot;
use racer_core::roster::Class;
use racer_core::track::{Course, Event, Season};

use crate::career_pages::{CareerPages, Lot};
use crate::crash::Report;
use crate::look;
use crate::race::Race;
use crate::radio::Playing;
use crate::results::{Line, Results};
use crate::settings::{
    Loudness, Quality, Resolution, Settings, Steering, Vibration, conditions, rules,
};
use crate::stars::Stars;
use crate::ui_scale::UiScale;

/// Something picked from the menu.
#[derive(Clone, Copy)]
pub enum Choice {
    /// Carry on.
    Go,
    /// Start the race that was picked.
    StartQuick,
    StartEntry,
    Restart,
    NewStage,
    Course(Course),
    /// Look at the first car of a class that is for sale, or else its first.
    Class(Class),
    /// Look at another car, so many places on.
    StepCar(isize),
    Season(Season),
    Night(bool),
    /// Open the pages of the race, the car and the settings.
    PickRace,
    OpenCars,
    OpenLot(Lot),
    OpenCareer,
    /// To the career's page from the end of a race.
    ToCareer,
    EntryKind(Course),
    EntryStep(usize),
    EntryNight(bool),
    /// The upgrades of a car in the garage. In the shop it buys the car, or
    /// goes to see it in the garage.
    CarAction,
    Paint(usize),
    Slot(Slot),
    Part(usize),
    Fit,
    Settings,
    SettingsTab(Tab),
    Quality(Quality),
    Resolution(Resolution),
    MotionBlur(bool),
    UiScale(UiScale),
    /// Tune the radio to another station, so many places on.
    StepStation(isize),
    Music(Loudness),
    Effects(Loudness),
    Vibration(Vibration),
    Steering(Steering),
    /// Whether to steer with the right hand.
    Swapped(bool),
    /// Leave one of those pages.
    Back,
    CopyReport,
    HideReport,
    MainMenu,
    Quit,
}

/// Parts of the settings.
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Picture,
    Sound,
    Controls,
}

impl Tab {
    const ALL: [Tab; 3] = [Tab::Picture, Tab::Sound, Tab::Controls];

    /// What holds its rows.
    fn node(self) -> &'static str {
        ["%PictureRows", "%SoundRows", "%ControlsRows"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    /// The kinds of race.
    Career,
    /// The seasons of one kind.
    Events,
    Race,
    /// The way to the garage and the shop.
    Cars,
    Garage,
    Shop,
    Parts,
    Slot,
    Settings,
    Paused,
    Results,
}

impl Page {
    const ALL: [Page; 12] = [
        Page::Home,
        Page::Career,
        Page::Events,
        Page::Race,
        Page::Cars,
        Page::Garage,
        Page::Shop,
        Page::Parts,
        Page::Slot,
        Page::Settings,
        Page::Paused,
        Page::Results,
    ];

    /// Its node, and the button to start on.
    fn nodes(self) -> (&'static str, &'static str) {
        match self {
            Page::Home => ("Home", "%OpenCareer"),
            Page::Career => ("Career", "%CareerKinds/Upper/Stage"),
            Page::Events => ("Events", "%CareerGo"),
            Page::Race => ("Race", "%QuickGo"),
            Page::Cars => ("Cars", "%CarsPlaces/Garage"),
            Page::Garage | Page::Shop => ("Car", "%NextCar"),
            Page::Parts => ("Parts", "%PartsDone"),
            Page::Slot => ("Slot", "%SlotDone"),
            Page::Settings => ("Settings", "%SettingsDone"),
            Page::Paused => ("Paused", "%Resume"),
            Page::Results => ("Results", "%Again"),
        }
    }
}

/// Buttons side by side, of which one is chosen.
pub type Row<T> = Vec<(T, Gd<Button>)>;

pub fn mark<T: PartialEq>(row: &mut Row<T>, chosen: &T) {
    for (value, button) in row {
        button.set_pressed_no_signal(value == chosen);
    }
}

pub struct Menu {
    root: Gd<Control>,
    page: Page,
    /// The page to go back to from one opened on top of it.
    under: Page,
    code: Gd<LineEdit>,
    courses: Row<Course>,
    seasons: Row<Season>,
    times: Row<bool>,
    tabs: Row<Tab>,
    resolutions: Row<Resolution>,
    vibrations: Row<Vibration>,
    steerings: Row<Steering>,
    sides: Row<bool>,
    qualities: Row<Quality>,
    blur: Row<bool>,
    ui_scales: Row<UiScale>,
    music: Row<Loudness>,
    effects: Row<Loudness>,
    playing: Playing,
    pub career: CareerPages,
    report: String,
    /// The button to go back to once a road has been rebuilt.
    left_at: Option<Gd<Control>>,
}

impl Menu {
    pub fn new(root: &Gd<Control>, race: &Gd<Race>) -> Menu {
        let connect = |button: &Gd<Button>, choice: Choice| {
            button
                .signals()
                .pressed()
                .connect_other(race, move |race: &mut Race| race.choose(choice));
        };
        for (name, choice) in [
            ("%OpenCareer", Choice::OpenCareer),
            ("%QuickGo", Choice::StartQuick),
            ("%CareerGo", Choice::StartEntry),
            ("%CareerDone", Choice::Back),
            ("%EventsDone", Choice::Back),
            ("%CarsDone", Choice::Back),
            ("%OpenParts", Choice::CarAction),
            ("%PartsDone", Choice::Back),
            ("%Fit", Choice::Fit),
            ("%SlotDone", Choice::Back),
            ("%ToCareer", Choice::ToCareer),
            ("%NewStage", Choice::NewStage),
            ("%PickRace", Choice::PickRace),
            ("%PickCar", Choice::OpenCars),
            ("%RaceDone", Choice::Back),
            ("%CarDone", Choice::Back),
            ("%LastCar", Choice::StepCar(-1)),
            ("%NextCar", Choice::StepCar(1)),
            ("%OpenSettings", Choice::Settings),
            ("%Quit", Choice::Quit),
            ("%Report", Choice::CopyReport),
            ("%CrashDone", Choice::HideReport),
            ("%LastStation", Choice::StepStation(-1)),
            ("%NextStation", Choice::StepStation(1)),
            ("%SettingsDone", Choice::Back),
            ("%Resume", Choice::Go),
            ("%Restart", Choice::Restart),
            ("%PausedSettings", Choice::Settings),
            ("%Leave", Choice::MainMenu),
            ("%Again", Choice::Restart),
            ("%Another", Choice::NewStage),
            ("%ToMenu", Choice::MainMenu),
        ] {
            connect(&root.get_node_as(name), choice);
        }
        let code = root.get_node_as::<LineEdit>("%Code");
        code.signals()
            .text_submitted()
            .connect_other(race, |race: &mut Race, text| {
                race.enter_code(&text.to_string());
            });
        if let Some(mut theme) = root.get_theme() {
            look::dress(&mut theme);
        }
        Menu {
            page: Page::Home,
            under: Page::Home,
            code,
            courses: row(root, "%Courses", &Course::ALL, Choice::Course, connect),
            seasons: row(root, "%Seasons", &Season::ALL, Choice::Season, connect),
            times: row(root, "%Times", &[false, true], Choice::Night, connect),
            tabs: row(
                root,
                "%SettingsTabs",
                &Tab::ALL,
                Choice::SettingsTab,
                connect,
            ),
            resolutions: row(
                root,
                "%Resolutions",
                &Resolution::ALL,
                Choice::Resolution,
                connect,
            ),
            vibrations: row(
                root,
                "%Vibrations",
                &Vibration::ALL,
                Choice::Vibration,
                connect,
            ),
            steerings: row(
                root,
                "%Steerings",
                &Steering::ALL,
                Choice::Steering,
                connect,
            ),
            sides: row(root, "%Sides", &[false, true], Choice::Swapped, connect),
            qualities: row(root, "%Qualities", &Quality::ALL, Choice::Quality, connect),
            blur: row(root, "%Blur", &[false, true], Choice::MotionBlur, connect),
            ui_scales: row(root, "%UiScales", &UiScale::ALL, Choice::UiScale, connect),
            music: row(root, "%Music", &Loudness::ALL, Choice::Music, connect),
            effects: row(root, "%Effects", &Loudness::ALL, Choice::Effects, connect),
            playing: Playing::default(),
            career: CareerPages::new(root, connect),
            report: String::new(),
            left_at: None,
            root: root.clone(),
        }
    }

    fn set_text(&self, button: &str, text: &str) {
        self.root.get_node_as::<Button>(button).set_text(text);
    }

    fn write(&self, label: &str, text: &str) {
        self.root.get_node_as::<Label>(label).set_text(text);
    }

    pub fn is_open(&self) -> bool {
        self.root.is_visible()
    }

    pub fn showing(&self) -> Option<Page> {
        self.is_open().then_some(self.page)
    }

    /// How much of the open page a screen this big has room for; 1 or more if
    /// it fits.
    pub fn room(&self, screen: Vector2) -> f32 {
        let share = screen / self.root.get_combined_minimum_size();
        share.x.min(share.y)
    }

    pub fn close(&mut self) {
        self.left_at = self
            .root
            .get_viewport()
            .and_then(|screen| screen.gui_get_focus_owner());
        self.root.set_visible(false);
    }

    fn open(&mut self, page: Page) {
        self.page = page;
        let shown = page.nodes().0;
        for node in Page::ALL.map(|other| other.nodes().0) {
            self.root
                .get_node_as::<Control>(node)
                .set_visible(node == shown);
        }
        self.career.hang_pictures();
        self.root.set_visible(true);
        self.root
            .get_node_as::<Control>(page.nodes().1)
            .grab_focus();
    }

    /// The page to go back to from this one, if it was opened from another.
    fn below(&self) -> Option<Page> {
        match self.page {
            Page::Career | Page::Race | Page::Cars => Some(Page::Home),
            Page::Events => Some(Page::Career),
            Page::Garage | Page::Shop => Some(Page::Cars),
            Page::Parts => Some(Page::Garage),
            Page::Slot => Some(Page::Parts),
            Page::Settings => Some(self.under),
            Page::Home | Page::Paused | Page::Results => None,
        }
    }

    /// Opens the main menu, or the page of it that was left to load a race.
    pub fn open_home(&mut self) {
        self.root
            .get_node_as::<Control>("%Crash")
            .set_visible(false);
        let changing = match self.page {
            Page::Settings => self.under == Page::Home,
            page => page == Page::Events,
        };
        let left_at = self.left_at.take();
        self.open(if changing { self.page } else { Page::Home });
        if let Some(mut button) = left_at.filter(|button| button.is_visible_in_tree()) {
            button.grab_focus();
        }
    }

    /// Makes the career the page to open once the main menu is back.
    pub fn come_back_to_career(&mut self) {
        self.page = Page::Events;
    }

    pub fn open_paused(&mut self, name: &str) {
        self.write("%PausedName", name);
        self.open(Page::Paused);
    }

    pub fn open_results(&mut self, results: Results, in_career: bool) {
        for (button, shown) in [("%Another", !in_career), ("%ToCareer", in_career)] {
            let mut button = self.root.get_node_as::<Control>(button);
            button.set_visible(shown);
        }
        self.write("%Earned", &results.earned);
        self.root
            .get_node_as::<Control>("%Earned")
            .set_visible(!results.earned.is_empty());
        let mut stars = self.root.get_node_as::<Stars>("%Stars");
        stars.set_visible(results.stars.is_some());
        stars
            .bind_mut()
            .show_rows(results.stars.into_iter().collect());
        self.write("%ResultsTitle", &results.title);
        self.write("%Summary", &results.summary);
        self.fill("%Parts", &results.parts);
        self.fill("%Order", &results.order);
        self.open(Page::Results);
    }

    /// Writes lines into a table of three columns.
    fn fill(&self, name: &str, lines: &[Line]) {
        let mut table = self.root.get_node_as::<GridContainer>(name);
        for mut old in table.get_children().iter_shared() {
            table.remove_child(&old);
            old.queue_free();
        }
        for line in lines {
            for (column, cell) in line.cells.iter().enumerate() {
                let mut label = Label::new_alloc();
                label.set_text(cell);
                if column == 2 {
                    label.set_horizontal_alignment(HorizontalAlignment::RIGHT);
                }
                if line.stands_out {
                    label.add_theme_color_override("font_color", look::ACCENT);
                }
                table.add_child(&label);
            }
        }
        table.set_visible(!lines.is_empty());
    }

    pub fn open_settings(&mut self, note: &str) {
        self.under = self.page;
        self.write("%SettingsNote", note);
        self.root
            .get_node_as::<Control>("%SettingsNote")
            .set_visible(!note.is_empty());
        // Beside the car in the main menu, in the middle otherwise.
        let (across, down) = if self.under == Page::Home {
            (SizeFlags::SHRINK_BEGIN, SizeFlags::SHRINK_END)
        } else {
            (SizeFlags::SHRINK_CENTER, SizeFlags::SHRINK_CENTER)
        };
        self.show_tab(Tab::Picture);
        let mut page = self.root.get_node_as::<Control>("Settings");
        page.set_h_size_flags(across);
        page.set_v_size_flags(down);
        self.open(Page::Settings);
    }

    pub fn open_race(&mut self) {
        self.open(Page::Race);
    }

    pub fn open_cars(&mut self) {
        self.open(Page::Cars);
    }

    pub fn open_lot(&mut self) {
        self.open(match self.career.lot {
            Lot::Garage => Page::Garage,
            Lot::Shop => Page::Shop,
        });
    }

    pub fn open_career(&mut self) {
        self.open(Page::Career);
    }

    pub fn open_events(&mut self) {
        self.open(Page::Events);
    }

    pub fn show_tab(&mut self, tab: Tab) {
        mark(&mut self.tabs, &tab);
        for other in Tab::ALL {
            self.root
                .get_node_as::<Control>(other.node())
                .set_visible(other == tab);
        }
    }

    pub fn open_parts(&mut self) {
        self.open(Page::Parts);
    }

    pub fn open_slot(&mut self) {
        self.open(Page::Slot);
    }

    /// Leaves a page opened from another. Tells whether there was one.
    pub fn back(&mut self) -> bool {
        let below = self.below();
        if let Some(below) = below {
            self.open(below);
        }
        below.is_some()
    }

    pub fn tell_of_crash(&mut self, crash: Report) {
        self.write("%CrashText", &crash.message);
        self.root
            .get_node_as::<Control>("%Report")
            .set_visible(crash.android.is_some());
        self.report = crash.android.unwrap_or_default();
        self.root.get_node_as::<Control>("%Crash").set_visible(true);
    }

    pub fn copy_report(&mut self) {
        DisplayServer::singleton().clipboard_set(&self.report);
        self.set_text("%Report", "Copied, ready to paste");
    }

    pub fn hide_report(&mut self) {
        self.root
            .get_node_as::<Control>("%Crash")
            .set_visible(false);
        self.open(Page::Home);
    }

    pub fn show_code(&mut self, code: &str) {
        self.code.set_text(code);
    }

    pub fn refuse_code(&mut self) {
        self.write("%Best", "No race has that code");
        self.code.select_all();
    }

    /// `event` is the race that a quick start leads to.
    pub fn show_settings(&mut self, settings: &Settings, event: Event) {
        mark(&mut self.courses, &settings.course);
        mark(&mut self.seasons, &settings.season);
        mark(&mut self.times, &settings.night);
        mark(&mut self.resolutions, &settings.resolution);
        mark(&mut self.vibrations, &settings.vibration);
        mark(&mut self.steerings, &settings.steering);
        mark(&mut self.sides, &settings.swapped);
        mark(&mut self.qualities, &settings.quality);
        mark(&mut self.blur, &settings.motion_blur);
        mark(&mut self.ui_scales, &settings.ui_scale);
        mark(&mut self.music, &settings.music);
        mark(&mut self.effects, &settings.effects);

        let about = conditions(event);
        self.write("%Rules", &format!("{}\n{about}", rules(event.course)));
    }

    /// Shows what the radio plays.
    pub fn show_radio(&mut self, playing: Playing) {
        if playing != self.playing {
            self.write("%Station", &playing.station);
            self.write("%Song", &playing.song);
            self.playing = playing;
        }
    }

    /// `best` is the best time on this road, if there is one.
    pub fn show_race(&mut self, name: &str, car: Model, best: Option<String>) {
        self.write("%Name", name);
        let best = best.map_or("no time set yet".into(), |time| format!("best time {time}"));
        self.write("%Best", &format!("{}, {best}", car.name()));
    }
}

/// Finds the buttons of a row, which stand in the same order as `values`.
pub fn row<T: Copy>(
    root: &Gd<Control>,
    name: &str,
    values: &[T],
    choice: impl Fn(T) -> Choice,
    connect: impl Fn(&Gd<Button>, Choice),
) -> Row<T> {
    // They may be in several lines, one below the other.
    let nodes = root
        .get_node_as::<Control>(name)
        .find_children_ex("*")
        .type_("Button")
        .done();
    assert_eq!(nodes.len(), values.len(), "buttons in {name}");
    // Lighting one puts the others out.
    let group = ButtonGroup::new_gd();
    values
        .iter()
        .zip(nodes.iter_shared())
        .map(|(value, node)| {
            let mut button = node.cast::<Button>();
            if button.is_toggle_mode() {
                button.set_button_group(&group);
            }
            if button.get_theme_type_variation().to_string() == "Choice" {
                // Otherwise both the old and the new one are lit while held.
                button.set_action_mode(ActionMode::PRESS);
            }
            connect(&button, choice(*value));
            (*value, button)
        })
        .collect()
}
