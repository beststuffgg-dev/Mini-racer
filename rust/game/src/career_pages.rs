//! The pages of the career and the garage: what they say and what is picked on
//! them.

use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{Button, ColorRect, Control, Label};
use godot::prelude::*;
use racer_core::career::{Career, EVENTS, Entry, SEASONS, rival_rating};
use racer_core::figures::Figures;
use racer_core::garage::{Model, PAINTS};
use racer_core::parts::{Fitted, Slot};
use racer_core::roster::Class;
use racer_core::stars::MOST;
use racer_core::track::Course;

use crate::bars::{self, Bars};
use crate::cards::{Card, cards, on_show, picture_of, typical};
use crate::menu::{self, Choice, mark, row};
use crate::records::format_time;
use crate::results::ordinal;
use crate::settings::{conditions, course_name, rules, season_name, setting, thousands};
use crate::stars::{Row, Stars};

/// The most parts there are for one slot.
const OPTIONS: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];

/// Where to look at cars.
#[derive(Clone, Copy, PartialEq)]
pub enum Lot {
    /// Those the player has.
    Garage,
    /// All there are.
    Shop,
}

impl Lot {
    const ALL: [Lot; 2] = [Lot::Garage, Lot::Shop];
}

pub struct CareerPages {
    root: Gd<Control>,
    kinds: Vec<(Course, Card)>,
    steps: Vec<(usize, Card)>,
    lots: Vec<(Lot, Card)>,
    times: menu::Row<bool>,
    classes: menu::Row<Class>,
    paints: menu::Row<usize>,
    slots: menu::Row<Slot>,
    options: menu::Row<usize>,
    /// The event looked at.
    pub entry: Entry,
    pub lot: Lot,
    /// The part looked at.
    pub slot: Slot,
    pub option: usize,
}

impl CareerPages {
    pub fn new(root: &Gd<Control>, connect: impl Fn(&Gd<Button>, Choice) + Copy) -> CareerPages {
        let paint_numbers: [usize; PAINTS.len()] = std::array::from_fn(|i| i);
        let pages = CareerPages {
            kinds: cards(&row(
                root,
                "%CareerKinds",
                &Course::ALL,
                Choice::EntryKind,
                connect,
            )),
            steps: cards(&row(
                root,
                "%CareerSeasons",
                &[0, 1, 2, 3],
                Choice::EntryStep,
                connect,
            )),
            lots: cards(&row(
                root,
                "%CarsPlaces",
                &Lot::ALL,
                Choice::OpenLot,
                connect,
            )),
            times: row(
                root,
                "%CareerTimes",
                &[false, true],
                Choice::EntryNight,
                connect,
            ),
            lot: Lot::Garage,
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

    /// Goes to the seasons of a kind, with the next event to win picked.
    pub fn pick_kind(&mut self, course: Course, career: &Career) {
        self.entry = career.next_up(course);
    }

    pub fn pick_step(&mut self, step: usize) {
        self.entry = Entry::of(self.entry.event().course, step, self.entry.is_second());
    }

    pub fn pick_time(&mut self, night: bool) {
        let event = self.entry.event();
        self.entry = Entry::of(
            event.course,
            self.entry.step(),
            night != event.course.is_nocturnal(),
        );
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
            "%EventsPurse",
            "%CarsPurse",
            "%CarPurse",
            "%PartsPurse",
            "%SlotPurse",
        ] {
            self.write(label, &purse);
        }
        self.show_kinds(career);
        self.show_events(career, career.ready_car(car));
        self.show_lots(career);
        self.show_garage(career, car);
        self.show_parts(career, car);
    }

    /// Puts pictures on the cards of the page that is open.
    pub fn hang_pictures(&mut self) {
        if on_show(&self.root, "Career") {
            for (course, card) in &mut self.kinds {
                card.put_on(typical(*course));
            }
        }
        if on_show(&self.root, "Events") {
            let picked = self.entry.event();
            for (step, card) in &mut self.steps {
                let entry = Entry::of(picked.course, *step, self.entry.is_second());
                card.put_on(&picture_of(entry.event()));
            }
        }
        if on_show(&self.root, "Cars") {
            for (lot, card) in &mut self.lots {
                card.put_on(match lot {
                    Lot::Garage => "garage",
                    Lot::Shop => "shop",
                });
            }
        }
    }

    fn show_kinds(&mut self, career: &Career) {
        let title = format!("Career, {} of {} stars", career.all_stars(), EVENTS * MOST);
        self.write("%CareerTitle", &title);
        for (course, card) in &mut self.kinds {
            let (stars, all) = (career.stars_in(*course), EVENTS * MOST / Course::ALL.len());
            card.write(course_name(*course), &format!("{stars} of {all} stars"));
        }
    }

    fn show_lots(&mut self, career: &Career) {
        let mine = career.garage().len();
        for (lot, card) in &mut self.lots {
            match lot {
                Lot::Garage => {
                    let cars = if mine == 1 { "car" } else { "cars" };
                    card.write("Garage", &format!("Your {mine} {cars}, upgrades and paint"));
                }
                Lot::Shop => {
                    let left = Model::COUNT - mine;
                    card.write("Shop", &format!("{left} more cars to buy"));
                }
            }
        }
    }

    fn show_events(&mut self, career: &Career, car: Model) {
        let entry = self.entry;
        let event = entry.event();
        let open = career.is_open(entry);
        self.write("%EventsTitle", course_name(event.course));
        let state = |entry: Entry| match career.place(entry) {
            Some(place) => ordinal(place),
            None if career.is_open(entry) => "New".into(),
            None => "Locked".into(),
        };
        for (step, card) in &mut self.steps {
            let other = Entry::of(event.course, *step, entry.is_second());
            card.write(&capital(season_name(SEASONS[*step])), &state(other));
            card.rate(career.stars(other));
            card.mark(*step == entry.step(), !career.is_open(other));
        }
        mark(&mut self.times, &event.night);
        self.hang_pictures();

        let about = conditions(event);
        self.write("%CareerRules", &format!("{} {about}", rules(event.course)));
        let needed = match entry.place_needed() {
            1 => ordinal(1).to_string(),
            place => format!("{} or better", ordinal(place)),
        };
        let prize = if open {
            let closed = entry.opens().filter(|next| !career.is_open(*next));
            let closed: Vec<String> = closed.map(|next| setting(next.event())).collect();
            let opens = if closed.is_empty() {
                String::new()
            } else {
                format!(" {needed} opens {}.", closed.join(" and "))
            };
            let worth = entry.prize(1);
            let won = career.place(entry) == Some(1);
            let pays = match (won, career.stars(entry)) {
                (true, MOST) => format!("{} a star", thousands(worth / 2)),
                (true, _) => format!("{} a star, half without a new one", thousands(worth)),
                (false, _) => format!("{} a star", thousands(worth)),
            };
            format!("1st pays {pays}.{opens}")
        } else {
            let before = entry.before().map_or(String::new(), |e| setting(e.event()));
            format!("Finish {before} {needed} to open this.")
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
        let targets = entry.targets();
        let took = [
            "to finish".into(),
            format_time(targets.two),
            format_time(targets.three),
        ];
        let rows = took.into_iter().zip(1..).map(|(says, stars)| Row {
            earned: stars,
            of: stars,
            says,
        });
        let mut stars = self.root.get_node_as::<Stars>("%StarTimes");
        stars.bind_mut().show_rows(rows.collect());
        self.write("%CareerPrize", &format!("{against} {prize}"));
        self.set_button("%CareerGo", if open { "Race" } else { "Locked" }, open);
    }

    fn show_garage(&mut self, career: &Career, car: Model) {
        let spec = career.spec(car);
        let figures = Figures::of(&spec);
        self.write("%CarName", car.name());
        mark(&mut self.classes, &car.class());
        let shopping = self.lot == Lot::Shop;
        let (place, count) = if shopping {
            (car.place(), Model::of_class(car.class()).count())
        } else {
            let mine = career.garage();
            let place = mine.iter().position(|other| *other == car);
            (place.unwrap_or(0), mine.len())
        };
        let of = if shopping { "Shop" } else { "Your garage" };
        self.write("%CarPlace", &format!("{of}, car {} of {count}", place + 1));
        self.root
            .get_node_as::<Control>("%ClassesGroove")
            .set_visible(shopping);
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
            .set_visible(!shopping);
        match owned {
            Some(_) if shopping => self.set_button("%OpenParts", "See it in your garage", true),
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
