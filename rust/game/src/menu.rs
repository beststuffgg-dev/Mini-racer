//! The main menu, and the menu over a paused or finished stage. They share one
//! panel and show different rows of it.

use godot::classes::control::SizeFlags;
use godot::classes::{
    Button, Control, DisplayServer, HBoxContainer, Label, LineEdit, PanelContainer,
};
use godot::prelude::*;
use racer_core::garage::Model;
use racer_core::track::{Course, Season};

use crate::crash::Report;
use crate::look;
use crate::race::Race;
use crate::settings::Settings;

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
    Quality,
    MotionBlur,
    CopyReport,
    MainMenu,
    Quit,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Occasion {
    Title,
    Paused,
    Over,
}

pub struct Menu {
    root: Gd<Control>,
    panel: Gd<PanelContainer>,
    logo: Gd<Control>,
    title: Gd<Label>,
    details: Gd<Label>,
    go: Gd<Button>,
    restart: Gd<Button>,
    code: Gd<LineEdit>,
    courses: Vec<(Course, Gd<Button>)>,
    cars: Vec<(Model, Gd<Button>)>,
    seasons: Vec<(Season, Gd<Button>)>,
    quality: Gd<Button>,
    blur: Gd<Button>,
    /// Copies what is known about a crash.
    report_button: Gd<Button>,
    report: String,
    main: Gd<Button>,
    quit: Gd<Button>,
    /// The button to go back to once a stage has been rebuilt.
    left_at: Option<Gd<Control>>,
}

impl Menu {
    pub fn new(root: &Gd<Control>, race: &Gd<Race>) -> Menu {
        let button = |name: &str, choice: Choice| {
            let button = root.get_node_as::<Button>(name);
            button
                .signals()
                .pressed()
                .connect_other(race, move |race: &mut Race| race.choose(choice));
            button
        };
        button("%NewStage", Choice::NewStage);
        // The buttons of a row stand in the same order as the choices.
        let row = |name: &str, choices: Vec<Choice>| -> Vec<Gd<Button>> {
            let nodes = root.get_node_as::<HBoxContainer>(name).get_children();
            choices
                .into_iter()
                .zip(nodes.iter_shared())
                .map(|(choice, node)| button(&root.get_path_to(&node).to_string(), choice))
                .collect()
        };
        let code = root.get_node_as::<LineEdit>("%Code");
        code.signals()
            .text_submitted()
            .connect_other(race, |race: &mut Race, text| {
                race.enter_code(&text.to_string());
            });
        let courses = row("%Courses", Course::ALL.map(Choice::Course).to_vec());
        let cars = row("%Cars", Model::ALL.map(Choice::Car).to_vec());
        let seasons = row("%Seasons", Season::ALL.map(Choice::Season).to_vec());
        if let Some(mut theme) = root.get_theme() {
            look::dress(&mut theme);
        }
        Menu {
            panel: root.get_node_as("Panel"),
            logo: root.get_node_as("%Logo"),
            title: root.get_node_as("%Title"),
            details: root.get_node_as("%Details"),
            go: button("%Go", Choice::Go),
            restart: button("%Restart", Choice::Restart),
            code,
            courses: Course::ALL.into_iter().zip(courses).collect(),
            cars: Model::ALL.into_iter().zip(cars).collect(),
            seasons: Season::ALL.into_iter().zip(seasons).collect(),
            quality: button("%Quality", Choice::Quality),
            blur: button("%Blur", Choice::MotionBlur),
            report_button: button("%Report", Choice::CopyReport),
            report: String::new(),
            main: button("%MainMenu", Choice::MainMenu),
            quit: button("%Quit", Choice::Quit),
            left_at: None,
            root: root.clone(),
        }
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

    pub fn open(&mut self, occasion: Occasion, title: &str, details: &str) {
        let at_title = occasion == Occasion::Title;
        self.title.set_text(title);
        self.details.set_text(details);
        self.go.set_text(if at_title { "Drive" } else { "Resume" });
        self.logo.set_visible(at_title);
        self.report_button.set_visible(false);
        self.title.set_visible(!at_title);
        self.go.set_visible(occasion != Occasion::Over);
        self.restart.set_visible(!at_title);
        self.main.set_visible(!at_title);
        self.quit.set_visible(at_title);
        // Beside the car in the main menu, in the middle otherwise.
        self.panel.set_h_size_flags(if at_title {
            SizeFlags::SHRINK_BEGIN
        } else {
            SizeFlags::SHRINK_CENTER
        });
        self.root.set_visible(true);

        let first = if occasion == Occasion::Over {
            &self.restart
        } else {
            &self.go
        };
        let first = first.clone().upcast::<Control>();
        self.left_at
            .take()
            .filter(|_| at_title)
            .unwrap_or(first)
            .grab_focus();
    }

    pub fn tell_of_crash(&mut self, crash: Report) {
        self.details.set_text(&crash.message);
        self.report_button.set_visible(crash.android.is_some());
        self.report = crash.android.unwrap_or_default();
        // There is no room for everything.
        self.logo.set_visible(false);
    }

    pub fn copy_report(&mut self) {
        DisplayServer::singleton().clipboard_set(&self.report);
        self.report_button.set_text("Copied, ready to paste");
    }

    pub fn show_code(&mut self, code: &str) {
        self.code.set_text(code);
    }

    pub fn refuse_code(&mut self) {
        self.details.set_text("No race has that code");
        self.code.select_all();
    }

    pub fn show_settings(&mut self, settings: &Settings) {
        for (course, button) in &mut self.courses {
            button.set_pressed_no_signal(*course == settings.course);
        }
        for (car, button) in &mut self.cars {
            button.set_pressed_no_signal(*car == settings.car);
        }
        for (season, button) in &mut self.seasons {
            button.set_pressed_no_signal(*season == settings.season);
        }
        self.quality
            .set_text(&format!("Graphics: {}", settings.quality.name()));
        let blur = if settings.motion_blur { "on" } else { "off" };
        self.blur.set_text(&format!("Motion blur: {blur}"));
    }
}
