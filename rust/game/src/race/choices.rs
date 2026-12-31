//! Carries out what is picked in the menus.

use godot::prelude::*;
use racer_core::code;
use racer_core::garage::Model;
use racer_core::rng::Rng;

use super::Race;
use crate::career_pages::Lot;
use crate::haptics;
use crate::menu::Choice;
use crate::pace::Pace;
use crate::profile;
use crate::settings::next_station;

impl Race {
    /// Carries out what was picked in the menu.
    pub fn choose(&mut self, choice: Choice) {
        match choice {
            Choice::Go => self.set_paused(false),
            Choice::StartQuick | Choice::StartEntry => self.start(),
            Choice::Restart => self.load(),
            Choice::NewStage => {
                let now = godot::classes::Time::singleton().get_ticks_usec();
                self.seed = 1 + Rng::new(now).below(code::LAST_SEED as usize) as u32;
                self.race_changed();
            }
            Choice::Course(course) => {
                self.settings.course = course;
                self.race_changed();
            }
            Choice::Season(season) => {
                self.settings.season = season;
                self.race_changed();
            }
            Choice::Night(night) => {
                self.settings.night = night;
                self.race_changed();
            }
            Choice::PickRace => {
                self.entry = None;
                self.refresh();
                self.menu().open_race();
            }
            Choice::OpenCars => {
                self.entry = None;
                self.menu().open_cars();
                self.refresh();
            }
            Choice::OpenLot(lot) => self.visit(lot),
            Choice::OpenCareer => {
                self.menu().open_career();
                self.refresh();
            }
            Choice::EntryKind(course) => {
                let career = self.career.clone();
                self.menu().career.pick_kind(course, &career);
                self.menu().open_events();
                self.entry_picked();
            }
            Choice::EntryStep(step) => {
                self.menu().career.pick_step(step);
                self.entry_picked();
            }
            Choice::EntryNight(night) => {
                self.menu().career.pick_time(night);
                self.entry_picked();
            }
            Choice::ToCareer => {
                self.at_title = true;
                self.load();
                self.menu().come_back_to_career();
            }
            Choice::Class(class) => self.look_at(self.career.first_of(class)),
            Choice::StepCar(by) => {
                let car = self.settings.car;
                let next = match self.menu().career.lot {
                    Lot::Garage => self.career.step(car, by),
                    Lot::Shop => car.step(by),
                };
                self.look_at(next);
            }
            Choice::CarAction if self.menu().career.lot == Lot::Garage => {
                self.menu().open_parts();
            }
            Choice::CarAction if self.career.owned(self.settings.car).is_some() => {
                self.visit(Lot::Garage);
            }
            Choice::CarAction => {
                self.career.buy_car(self.settings.car);
                self.career_changed();
            }
            Choice::Paint(paint) => {
                self.career.paint(self.settings.car, paint);
                self.career_changed();
            }
            Choice::Slot(slot) => {
                let car = self.settings.car;
                let career = self.career.clone();
                self.menu().career.pick_slot(slot, &career, car);
                self.refresh();
                self.menu().open_slot();
            }
            Choice::Part(part) => {
                self.menu().career.option = part;
                self.refresh();
            }
            Choice::Fit => {
                let pages = &self.menu().career;
                let (slot, part) = (pages.slot, pages.option);
                self.career.fit(self.settings.car, slot, part);
                self.career_changed();
            }
            Choice::Settings => {
                let note = if self.at_title {
                    String::new()
                } else {
                    format!(
                        "{:.0} fps at {:.0}% resolution. Changing graphics starts the race again.",
                        self.pace.fps,
                        self.render_scale() * 100.0
                    )
                };
                self.menu().open_settings(&note);
            }
            Choice::SettingsTab(tab) => self.menu().show_tab(tab),
            Choice::Resolution(resolution) => {
                self.settings.resolution = resolution;
                self.pace = Pace::new();
                self.apply_quality();
                self.settings_changed();
            }
            Choice::Vibration(vibration) => {
                self.settings.vibration = vibration;
                haptics::try_out(self.input.hands(), vibration);
                self.settings_changed();
            }
            Choice::Steering(steering) => {
                self.settings.steering = steering;
                self.settings_changed();
            }
            Choice::Swapped(swapped) => {
                self.settings.swapped = swapped;
                self.settings_changed();
            }
            Choice::Quality(quality) => {
                self.pace = Pace::new();
                if self.settings.quality != quality {
                    self.settings.quality = quality;
                    self.settings.save();
                    self.load();
                }
            }
            Choice::MotionBlur(on) => {
                self.settings.motion_blur = on;
                self.settings_changed();
            }
            Choice::UiScale(scale) => {
                self.settings.ui_scale = scale;
                self.settings_changed();
            }
            Choice::StepStation(by) => {
                self.settings.station = next_station(self.settings.station, by);
                self.sound_changed();
            }
            Choice::Music(loudness) => {
                self.settings.music = loudness;
                self.sound_changed();
            }
            Choice::Effects(loudness) => {
                self.settings.effects = loudness;
                self.sound_changed();
            }
            Choice::Back => {
                self.menu().back();
            }
            Choice::CopyReport => self.menu().copy_report(),
            Choice::HideReport => self.menu().hide_report(),
            Choice::MainMenu => {
                self.at_title = true;
                self.load();
            }
            Choice::Quit => {
                self.lookout.all_well();
                self.base().get_tree().quit();
            }
        }
    }

    fn settings_changed(&mut self) {
        self.settings.save();
        self.refresh();
    }

    /// Another event of the career was picked.
    fn entry_picked(&mut self) {
        self.entry = Some(self.menu().career.entry);
        self.refresh();
    }

    /// Opens the garage or the shop.
    fn visit(&mut self, lot: Lot) {
        self.menu().career.lot = lot;
        if lot == Lot::Garage {
            // The last car looked at in the shop may not be the player's.
            self.settings.car = self.career.ready_car(self.settings.car);
            self.settings.save();
        }
        self.refresh();
        self.menu().open_lot();
    }

    fn sound_changed(&mut self) {
        if let Some(radio) = &mut self.radio {
            radio.obey(&self.settings);
        }
        self.settings_changed();
    }

    /// Another road was picked, in the menu or after a race.
    fn race_changed(&mut self) {
        self.settings.save();
        self.refresh();
        if !self.at_title {
            self.load();
        }
    }

    /// Brings another car into the garage.
    fn look_at(&mut self, car: Model) {
        self.settings.car = car;
        self.settings.save();
        self.refresh();
    }

    fn career_changed(&mut self) {
        profile::save(&self.career);
        self.refresh();
    }

    /// Goes to the race whose code was typed in.
    pub fn enter_code(&mut self, text: &str) {
        if let Some(event) = code::decode(text) {
            self.settings.course = event.course;
            self.settings.season = event.season;
            self.settings.night = event.night;
            self.seed = event.seed;
            self.race_changed();
        } else {
            self.menu().refuse_code();
        }
    }
}
