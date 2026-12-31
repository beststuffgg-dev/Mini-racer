//! The pages of the career and the garage: what they say and what is picked on
//! them.

use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{Button, ColorRect, Control, Label};
use godot::prelude::*;
use racer_core::career::{Career, Entry, SEASONS, rival_rating};
use racer_core::figures::Figures;
use racer_core::garage::{Model, PAINTS};
use racer_core::parts::{Fitted, Slot};
use racer_core::roster::Class;
use racer_core::track::Course;

use crate::bars::{self, Bars};
use crate::menu::{Choice, Row, mark, row};
use crate::records::format_time;
use crate::results::ordinal;
use crate::settings::{conditions, rules, season_name, thousands};

/// The most parts there are for one slot.
const OPTIONS: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];

pub struct CareerPages {
    root: Gd<Control>,
    kinds: Row<Course>,
    steps: Row<usize>,
    classes: Row<Class>,
    paints: Row<usize>,
    slots: Row<Slot>,
    options: Row<usize>,
    /// The event looked at.
    pub entry: Entry,
    /// The part looked at.
    pub slot: Slot,
    pub option: usize,
}

impl CareerPages {
    pub fn new(root: &Gd<Control>, connect: impl Fn(&Gd<Button>, Choice) + Copy) -> CareerPages {
        let paint_numbers: [usize; PAINTS.len()] = std::array::from_fn(|i| i);
        let pages = CareerPages {
            kinds: row(
                root,
                "%CareerKinds",
                &Course::ALL,
                Choice::EntryKind,
                connect,
            ),
            steps: row(
                root,
                "%CareerSeasons",
                &[0, 1, 2, 3],
                Choice::EntryStep,
                connect,
            ),
            classes: row(root, "%Classes", &Class::ALL, Choice::Class, connect),
            paints: row(root, "%Paints", &paint_numbers, Choice::Paint, connect),
            slots: row(root, "%Slots", &Slot::ALL, Choice::Slot, connect),
            options: row(root, "%Options", &OPTIONS, Choice::Part, connect),
            entry: Entry(0),
            slot: Slot::Engine,
            option: 0,
            root: root.clone(),
        };
        for (_, button) in &pages.paints {
            for part in ["Body", "Stripe"] {
                let mut patch = ColorRect::new_alloc();
                patch.set_name(part);
                patch.set_mouse_filter(MouseFilter::IGNORE);
                patch.set_anchors_preset(LayoutPreset::CENTER);
                button.clone().add_child(&patch);
                let (from, to) = if part == "Body" {
                    (-20.0, 8.0)
                } else {
                    (8.0, 20.0)
                };
                for (side, offset) in [
                    (Side::LEFT, -20.0),
                    (Side::RIGHT, 20.0),
                    (Side::TOP, from),
                    (Side::BOTTOM, to),
                ] {
                    patch.set_offset(side, offset);
                }
            }
        }
        pages
    }

    fn write(&self, label: &str, text: &str) {
        self.root.get_node_as::<Label>(label).set_text(text);
    }

    fn set_button(&self, name: &str, text: &str, works: bool) {
        let mut button = self.root.get_node_as::<Button>(name);
        button.set_text(text);
        button.set_disabled(!works);
    }

    pub fn pick_kind(&mut self, course: Course) {
        let step = self.entry.step();
        self.entry = Entry::of(course, step);
    }

    pub fn pick_step(&mut self, step: usize) {
        self.entry = Entry::of(self.entry.event().course, step);
    }

    /// Looks at one slot, starting with the part that is fitted.
    pub fn pick_slot(&mut self, slot: Slot, career: &Career, car: Model) {
        self.slot = slot;
        self.option = career.owned(car).map_or(0, |car| car.fitted.get(slot));
    }

    /// `car` stands in the garage.
    pub fn show(&mut self, career: &Career, car: Model) {
        let purse = format!("{} credits", thousands(career.credits));
        for label in [
            "%Purse",
            "%CareerPurse",
            "%CarPurse",
            "%PartsPurse",
            "%SlotPurse",
        ] {
            self.write(label, &purse);
        }
        self.show_events(career, career.ready_car(car));
        self.show_garage(career, car);
        self.show_parts(career, car);
    }

    fn show_events(&mut self, career: &Career, car: Model) {
        let entry = self.entry;
        let event = entry.event();
        let open = career.is_open(entry);
        self.write(
            "%CareerTitle",
            &format!("Career, {} of 20 won", career.wins()),
        );
        mark(&mut self.kinds, &event.course);
        mark(&mut self.steps, &entry.step());
        for (step, button) in &mut self.steps {
            let other = Entry::of(event.course, *step);
            let state = match career.place(other) {
                Some(place) => ordinal(place),
                None if career.is_open(other) => "New".into(),
                None => "Locked".into(),
            };
            button.set_text(&format!(
                "{}\n{state}",
                capital(season_name(SEASONS[*step]))
            ));
        }

        let about = conditions(event.course, event.season);
        self.write("%CareerRules", &format!("{}\n{about}", rules(event.course)));
        let needed = ordinal(entry.place_needed());
        let prize = if open {
            let next = entry.next().filter(|next| !career.is_open(*next));
            let opens = next.map_or(String::new(), |next| {
                let season = season_name(next.event().season);
                format!(" {needed} or better opens {season}.")
            });
            let half = if career.place(entry) == Some(1) { 2 } else { 1 };
            format!("1st pays {}.{opens}", thousands(entry.prize(1) / half))
        } else {
            let before = entry.before().map_or("", |e| season_name(e.event().season));
            format!("Finish {before} {needed} or better to open this.")
        };
        let mine = Figures::of(&career.spec(car)).rating();
        let name = car.name();
        let against = match entry.times() {
            Some(times) => format!(
                "Time to beat {}. {name}, rated {mine:.0}.",
                format_time(times[0])
            ),
            None => {
                let theirs = rival_rating(Some(entry), mine);
                format!("Rivals rated {theirs:.0}. {name}, rated {mine:.0}.")
            }
        };
        self.write("%CareerPrize", &format!("{prize}\n{against}"));
        self.set_button("%CareerGo", if open { "Race" } else { "Locked" }, open);
    }

    fn show_garage(&mut self, career: &Career, car: Model) {
        let spec = career.spec(car);
        let figures = Figures::of(&spec);
        self.write("%CarName", car.name());
        mark(&mut self.classes, &car.class());
        let count = Model::of_class(car.class()).count();
        self.write("%CarPlace", &format!("Car {} of {count}", car.place() + 1));
        let drive = match spec.front_drive {
            0.0 => "Rear-wheel drive",
            front if front >= 1.0 => "Front-wheel drive",
            _ => "Four-wheel drive",
        };
        self.write(
            "%CarFacts",
            &format!(
                "{drive}, {:.0} hp, {:.0} kg. Rated {:.0}",
                spec.horsepower(),
                spec.mass,
                figures.rating()
            ),
        );
        self.show_bars("%CarBars", bars::of_car(&figures, &figures));
        let owned = career.owned(car);
        mark(&mut self.paints, &owned.map_or(0, |car| car.paint));
        for (paint, button) in &mut self.paints {
            let shape = car.painted(*paint);
            for (part, [r, g, b]) in [("Body", shape.paint), ("Stripe", shape.accent)] {
                let mut patch = button.get_node_as::<ColorRect>(part);
                patch.set_color(Color::from_rgb(r, g, b));
            }
            button.set_disabled(owned.is_none());
        }
        self.root
            .get_node_as::<Control>("%PaintsGroove")
            .set_visible(owned.is_some());
        match owned {
            Some(_) => self.set_button("%OpenParts", "Upgrades", true),
            None => self.offer("%OpenParts", career.credits, car.price()),
        }
    }

    fn show_parts(&mut self, career: &Career, car: Model) {
        let owned = career.owned(car).copied().unwrap_or_default();
        self.write("%PartsTitle", car.name());
        for (slot, button) in &mut self.slots {
            let part = &slot.parts()[owned.fitted.get(*slot)];
            button.set_text(&format!("{}: {}", slot.name(), part.name));
        }

        let (slot, option) = (self.slot, self.option);
        self.write("%SlotName", slot.name());
        mark(&mut self.options, &option);
        for (i, button) in &mut self.options {
            let part = slot.parts().get(*i);
            button.set_visible(part.is_some());
            button.set_text(part.map_or("", |part| part.name));
        }
        let part = &slot.parts()[option];
        self.write("%OptionAbout", part.about);
        let figures = |fitted: Fitted| Figures::of(&fitted.apply(car.spec()));
        let (now, then) = (
            figures(owned.fitted),
            figures(owned.fitted.with(slot, option)),
        );
        let bars = match slot {
            Slot::Tyres => bars::of_tyres(&now, &then),
            _ => bars::of_car(&now, &then),
        };
        self.show_bars("%SlotBars", bars);
        if owned.fitted.get(slot) == option {
            self.set_button("%Fit", "Fitted", false);
        } else if owned.has(slot, option) {
            self.set_button("%Fit", "Fit", true);
        } else {
            self.offer("%Fit", career.credits, part.price);
        }
    }

    fn offer(&self, button: &str, credits: u32, price: u32) {
        let text = match price.checked_sub(credits) {
            None | Some(0) => format!("Buy for {}", thousands(price)),
            Some(short) => format!("{}, {} short", thousands(price), thousands(short)),
        };
        self.set_button(button, &text, price <= credits);
    }

    fn show_bars(&self, name: &str, bars: Vec<bars::Bar>) {
        let mut node = self.root.get_node_as::<Bars>(name);
        node.bind_mut().show_bars(bars);
    }
}

pub fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
