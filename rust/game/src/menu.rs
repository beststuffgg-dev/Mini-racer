//! The main menu, and the menu over a paused or finished stage. They share one
//! panel and show different rows of it.

use godot::classes::control::SizeFlags;
use godot::classes::{Button, Control, HBoxContainer, Label, PanelContainer};
use godot::prelude::*;
use racer_core::ground::Season;

use crate::race::Race;
use crate::settings::Settings;

/// Something picked from the menu.
#[derive(Clone, Copy)]
pub enum Choice {
    /// Start driving, or carry on.
    Go,
    Restart,
    NewStage,
    Season(Season),
    Quality,
    MotionBlur,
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
    seasons: Vec<(Season, Gd<Button>)>,
    quality: Gd<Button>,
    blur: Gd<Button>,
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
        // They stand in the order of `Season::ALL`.
        let seasons = Season::ALL
            .into_iter()
            .zip(
                root.get_node_as::<HBoxContainer>("%Seasons")
                    .get_children()
                    .iter_shared(),
            )
            .map(|(season, node)| {
                let path = root.get_path_to(&node).to_string();
                (season, button(&path, Choice::Season(season)))
            })
            .collect();
        Menu {
            panel: root.get_node_as("Panel"),
            logo: root.get_node_as("%Logo"),
            title: root.get_node_as("%Title"),
            details: root.get_node_as("%Details"),
            go: button("%Go", Choice::Go),
            restart: button("%Restart", Choice::Restart),
            seasons,
            quality: button("%Quality", Choice::Quality),
            blur: button("%Blur", Choice::MotionBlur),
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

    pub fn show_settings(&mut self, settings: &Settings) {
        for (season, button) in &mut self.seasons {
            button.set_pressed_no_signal(*season == settings.season);
        }
        self.quality
            .set_text(&format!("Graphics: {}", settings.quality.name()));
        let blur = if settings.motion_blur { "on" } else { "off" };
        self.blur.set_text(&format!("Motion blur: {blur}"));
    }
}
