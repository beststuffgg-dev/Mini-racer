//! The pages shown while nobody drives: the main menu, its settings, and what
//! covers a paused or finished race.

use godot::classes::control::SizeFlags;
use godot::classes::{Button, Control, DisplayServer, GridContainer, Label, LineEdit};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use racer_core::field::RIVALS;
use racer_core::garage::Model;
use racer_core::track::{Course, LAPS, Season};

use crate::crash::Report;
use crate::look;
use crate::race::Race;
use crate::results::{Line, Results};
use crate::settings::{Quality, Settings, course_name, season_name};

/// Something picked from the menu.
#[derive(Clone, Copy)]
pub enum Choice {
    /// Start driving, or carry on.
    Go,
    Restart,
    NewStage,
    Course(Course),
    Car(Model),
    Season(Season),
    /// Open the pages of the race, the car and the settings.
    PickRace,
    PickCar,
    Settings,
    Quality(Quality),
    MotionBlur(bool),
    /// Leave one of those pages.
    Back,
    CopyReport,
    MainMenu,
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Race,
    Car,
    Settings,
    Paused,
    Results,
}

impl Page {
    const ALL: [Page; 6] = [
        Page::Home,
        Page::Race,
        Page::Car,
        Page::Settings,
        Page::Paused,
        Page::Results,
    ];

    /// Its node, and the button to start on.
    fn nodes(self) -> (&'static str, &'static str) {
        match self {
            Page::Home => ("Home", "%Go"),
            Page::Race => ("Race", "%RaceDone"),
            Page::Car => ("Car", "%CarDone"),
            Page::Settings => ("Settings", "%SettingsDone"),
            Page::Paused => ("Paused", "%Resume"),
            Page::Results => ("Results", "%Again"),
        }
    }
}

/// Buttons side by side, of which one is chosen.
type Row<T> = Vec<(T, Gd<Button>)>;

fn mark<T: PartialEq>(row: &mut Row<T>, chosen: &T) {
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
    cars: Row<Model>,
    seasons: Row<Season>,
    qualities: Row<Quality>,
    blur: Row<bool>,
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
            ("%Go", Choice::Go),
            ("%NewStage", Choice::NewStage),
            ("%PickRace", Choice::PickRace),
            ("%PickCar", Choice::PickCar),
            ("%RaceDone", Choice::Back),
            ("%CarDone", Choice::Back),
            ("%OpenSettings", Choice::Settings),
            ("%Quit", Choice::Quit),
            ("%Report", Choice::CopyReport),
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
            cars: row(root, "%Cars", &Model::ALL, Choice::Car, connect),
            seasons: row(root, "%Seasons", &Season::ALL, Choice::Season, connect),
            qualities: row(root, "%Qualities", &Quality::ALL, Choice::Quality, connect),
            blur: row(root, "%Blur", &[false, true], Choice::MotionBlur, connect),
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

    pub fn close(&mut self) {
        self.left_at = self
            .root
            .get_viewport()
            .and_then(|screen| screen.gui_get_focus_owner());
        self.root.set_visible(false);
    }

    fn open(&mut self, page: Page) {
        self.page = page;
        for other in Page::ALL {
            self.root
                .get_node_as::<Control>(other.nodes().0)
                .set_visible(other == page);
        }
        self.root.set_visible(true);
        self.root
            .get_node_as::<Control>(page.nodes().1)
            .grab_focus();
    }

    /// Whether the page was opened from another.
    fn is_on_top(&self) -> bool {
        matches!(self.page, Page::Race | Page::Car | Page::Settings)
    }

    /// `best` is the best time on this road, if there is one.
    pub fn open_home(&mut self, name: &str, best: Option<String>) {
        self.write("%Name", name);
        self.root
            .get_node_as::<Control>("%Crash")
            .set_visible(false);
        let best = best.map_or("No time set yet".into(), |time| format!("Best {time}"));
        self.write("%Best", &best);
        // Most changes build the road again, and end up here.
        let changing = self.is_on_top() && self.under == Page::Home;
        let left_at = self.left_at.take();
        self.open(if changing { self.page } else { Page::Home });
        if let Some(mut button) = left_at.filter(|button| button.is_visible_in_tree()) {
            button.grab_focus();
        }
    }

    pub fn open_paused(&mut self, name: &str) {
        self.write("%PausedName", name);
        self.open(Page::Paused);
    }

    pub fn open_results(&mut self, results: &Results) {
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
        let mut page = self.root.get_node_as::<Control>("Settings");
        page.set_h_size_flags(across);
        page.set_v_size_flags(down);
        self.open(Page::Settings);
    }

    pub fn open_race(&mut self) {
        self.under = Page::Home;
        self.open(Page::Race);
    }

    pub fn open_car(&mut self) {
        self.under = Page::Home;
        self.open(Page::Car);
    }

    /// Leaves a page opened from another. Tells whether there was one.
    pub fn back(&mut self) -> bool {
        let there = self.is_on_top();
        if there {
            self.open(self.under);
        }
        there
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

    pub fn show_code(&mut self, code: &str) {
        self.code.set_text(code);
    }

    pub fn refuse_code(&mut self) {
        self.write("%Best", "No race has that code");
        self.code.select_all();
    }

    pub fn show_settings(&mut self, settings: &Settings) {
        mark(&mut self.courses, &settings.course);
        mark(&mut self.cars, &settings.car);
        mark(&mut self.seasons, &settings.season);
        mark(&mut self.qualities, &settings.quality);
        mark(&mut self.blur, &settings.motion_blur);

        let race = course_name(settings.course);
        let season = season_name(settings.season);
        self.set_text("%PickRace", &format!("{race}, {season}"));
        let rules = match settings.course {
            Course::Stage => "Alone against the clock and your best drive".into(),
            Course::Drag => "A quarter mile against one rival. You change gear".into(),
            Course::Circuit | Course::Offroad | Course::Street => {
                format!("{LAPS} laps against {RIVALS} rivals")
            }
        };
        self.write("%Rules", &rules);

        let car = match settings.car {
            Model::RallyHatch => "Rally hatch",
            Model::MuscleCoupe => "Muscle car",
        };
        self.set_text("%PickCar", car);
        self.write("%CarName", car);
        let spec = settings.car.spec();
        let drive = if spec.front_drive > 0.0 {
            "Four-wheel drive"
        } else {
            "Rear-wheel drive"
        };
        self.write(
            "%CarFacts",
            &format!("{drive}, {:.0} hp, {:.0} kg", spec.horsepower(), spec.mass),
        );
    }
}

/// Finds the buttons of a row, which stand in the same order as `values`.
fn row<T: Copy>(
    root: &Gd<Control>,
    name: &str,
    values: &[T],
    choice: impl Fn(T) -> Choice,
    connect: impl Fn(&Gd<Button>, Choice),
) -> Row<T> {
    let nodes = root.get_node_as::<Control>(name).get_children();
    assert_eq!(nodes.len(), values.len(), "buttons in {name}");
    values
        .iter()
        .zip(nodes.iter_shared())
        .map(|(value, node)| {
            let button = node.cast::<Button>();
            connect(&button, choice(*value));
            (*value, button)
        })
        .collect()
}
