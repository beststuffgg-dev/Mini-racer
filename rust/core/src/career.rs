//! The main game: twenty events, the credits they pay and the cars they buy.

use crate::figures::{Figures, matched};
use crate::garage::Model;
use crate::parts::{Fitted, Slot};
use crate::roster::Class;
use crate::track::{Course, Event, Season};
use crate::vehicle::{CarSpec, Damage};

/// Events of each kind, in the order that they open.
pub const SEASONS: [Season; 4] = [
    Season::Summer,
    Season::Spring,
    Season::Autumn,
    Season::Winter,
];
pub const EVENTS: usize = Course::ALL.len() * SEASONS.len();
const START_CREDITS: u32 = 500;
/// For first, second and third place, and for any other.
const PRIZES: [u32; 4] = [1000, 600, 450, 300];
/// The same in the second to fourth event of a kind, as a share.
const RAISES: [f32; 4] = [1.0, 1.3, 1.6, 2.0];
/// Rating of the opponents in the first to fourth event of a kind.
const RATINGS: [f32; 4] = [285.0, 305.0, 325.0, 350.0];
/// How close to the limit they dare to go, compared to a quick race.
const NERVES: [f32; 4] = [0.86, 0.88, 0.885, 0.88];
/// How far ahead of opponents the player's car can get.
const LEAD: f32 = 30.0;
/// The most that repairs take, as a share of the prize.
const DEAREST: f32 = 0.4;
/// Seeds of the roads, for each kind of race.
const SEEDS: [[u32; 4]; Course::ALL.len()] = [
    [4, 12, 21, 7],
    [4, 9, 15, 2],
    [2, 6, 11, 8],
    [4, 9, 3, 7],
    [4, 11, 7, 5],
];
/// What a good drive through each rally stage takes, in seconds.
pub const PARS: [f32; 4] = [118.0, 123.5, 119.0, 125.5];
/// Times of the others on a rally stage, compared to that.
const PACES: [f32; 5] = [1.0, 1.03, 1.06, 1.1, 1.15];
/// How much slower they all are in the first to fourth event.
const EASE: [f32; 4] = [1.12, 1.08, 1.04, 1.0];

/// One of the events, by its place in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry(pub usize);

impl Entry {
    pub fn all() -> impl Iterator<Item = Entry> {
        (0..EVENTS).map(Entry)
    }

    pub fn of(course: Course, step: usize) -> Entry {
        Entry(course as usize * SEASONS.len() + step)
    }

    /// The one that this one opens, unless it is the last of its kind.
    pub fn next(self) -> Option<Entry> {
        Some(Entry(self.0 + 1)).filter(|next| next.before() == Some(self))
    }

    /// How many of its kind come before it.
    pub fn step(self) -> usize {
        self.0 % SEASONS.len()
    }

    /// Kinds of race stand in the order of [`Course::ALL`].
    pub fn event(self) -> Event {
        let course = self.0 / SEASONS.len();
        Event {
            course: Course::ALL[course],
            seed: SEEDS[course][self.step()],
            season: SEASONS[self.step()],
        }
    }

    /// The one that has to be done well before this one opens.
    pub fn before(self) -> Option<Entry> {
        (self.step() > 0).then(|| Entry(self.0 - 1))
    }

    /// The place it takes to open the next one.
    pub fn place_needed(self) -> usize {
        if self.event().course == Course::Drag {
            1
        } else {
            3
        }
    }

    pub fn rating(self) -> f32 {
        RATINGS[self.step()]
    }

    pub fn nerve(self) -> f32 {
        NERVES[self.step()]
    }

    pub fn prize(self, place: usize) -> u32 {
        let prize = PRIZES[place.clamp(1, PRIZES.len()) - 1];
        (prize as f32 * RAISES[self.step()] / 10.0).round() as u32 * 10
    }

    /// The times to beat on a rally stage, quickest first.
    pub fn times(self) -> Option<[f32; 5]> {
        (self.event().course == Course::Stage)
            .then(|| PACES.map(|pace| pace * PARS[self.step()] * EASE[self.step()]))
    }
}

/// How good opponents are for a player with a car of this `rating`.
pub fn rival_rating(entry: Option<Entry>, rating: f32) -> f32 {
    entry.map_or(rating, |entry| entry.rating().max(rating - LEAD))
}

/// A car of the player's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Owned {
    pub fitted: Fitted,
    /// One bit for each part of each slot that was bought.
    bought: [u8; Slot::COUNT],
    /// Which of the [`PAINTS`](crate::garage::PAINTS) it has.
    pub paint: usize,
}

impl Owned {
    pub fn has(&self, slot: Slot, part: usize) -> bool {
        part == 0 || self.bought[slot as usize] >> part & 1 == 1
    }
}

/// What an event brought in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payout {
    pub prize: u32,
    pub repairs: u32,
    /// The event that opened with this result.
    pub opened: Option<Entry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Career {
    pub credits: u32,
    /// The best place in each event.
    places: [Option<usize>; EVENTS],
    cars: [Option<Owned>; Model::COUNT],
}

impl Default for Career {
    fn default() -> Self {
        let mut cars = [None; Model::COUNT];
        cars[Model::default().index()] = Some(Owned::default());
        Career {
            credits: START_CREDITS,
            places: [None; EVENTS],
            cars,
        }
    }
}

impl Career {
    pub fn place(&self, entry: Entry) -> Option<usize> {
        self.places[entry.0]
    }

    pub fn is_open(&self, entry: Entry) -> bool {
        entry.before().is_none_or(|before| {
            self.place(before)
                .is_some_and(|place| place <= before.place_needed())
        })
    }

    pub fn wins(&self) -> usize {
        self.places.iter().filter(|p| **p == Some(1)).count()
    }

    pub fn owned(&self, car: Model) -> Option<&Owned> {
        self.cars[car.index()].as_ref()
    }

    /// The car to show first in a class: one that is owned, if there is any.
    pub fn first_of(&self, class: Class) -> Model {
        let mut cars = Model::of_class(class);
        let first = cars.clone().next().unwrap_or_default();
        cars.find(|car| self.owned(*car).is_some()).unwrap_or(first)
    }

    /// The wanted car if the player has it, or else another of theirs.
    pub fn ready_car(&self, wanted: Model) -> Model {
        let mut choices = std::iter::once(wanted).chain(Model::all());
        choices
            .find(|car| self.owned(*car).is_some())
            .unwrap_or_default()
    }

    /// The car as the player has it, or as it is sold.
    pub fn spec(&self, car: Model) -> CarSpec {
        let fitted = self.owned(car).map_or(Fitted::default(), |car| car.fitted);
        fitted.apply(car.spec())
    }

    /// Whether the credits sufficed.
    pub fn buy_car(&mut self, car: Model) -> bool {
        let done = self.owned(car).is_none() && self.pay(car.price());
        if done {
            self.cars[car.index()] = Some(Owned::default());
        }
        done
    }

    /// Fits a part, and buys it first if need be. Whether that worked out.
    pub fn fit(&mut self, car: Model, slot: Slot, part: usize) -> bool {
        let Some(mut owned) = self.owned(car).copied() else {
            return false;
        };
        let Some(price) = slot.parts().get(part).map(|part| part.price) else {
            return false;
        };
        if !owned.has(slot, part) {
            if !self.pay(price) {
                return false;
            }
            owned.bought[slot as usize] |= 1 << part;
        }
        owned.fitted = owned.fitted.with(slot, part);
        self.cars[car.index()] = Some(owned);
        true
    }

    pub fn paint(&mut self, car: Model, paint: usize) {
        if let Some(owned) = &mut self.cars[car.index()] {
            owned.paint = paint;
        }
    }

    fn pay(&mut self, price: u32) -> bool {
        let enough = self.credits >= price;
        if enough {
            self.credits -= price;
        }
        enough
    }

    /// Settles an event. A win that is not the first pays half.
    pub fn finish(&mut self, entry: Entry, place: usize, damage: &Damage) -> Payout {
        let closed = entry.next().filter(|next| !self.is_open(*next));
        let again = self.place(entry) == Some(1);
        let prize = entry.prize(place) / if again { 2 } else { 1 };
        let harm = damage.engine + damage.wheels.iter().sum::<f32>() / 4.0;
        let repairs = (600.0 * harm).min(prize as f32 * DEAREST) as u32 / 10 * 10;
        self.credits += prize - repairs;
        let best = &mut self.places[entry.0];
        *best = Some(best.map_or(place, |best| best.min(place)));
        Payout {
            prize,
            repairs,
            opened: closed.filter(|next| self.is_open(*next)),
        }
    }

    /// Everything as lines of text, to keep in a file.
    pub fn to_text(&self) -> String {
        let mut text = format!("credits {}\n", self.credits);
        for (i, place) in self.places.iter().enumerate() {
            if let Some(place) = place {
                text += &format!("place {i} {place}\n");
            }
        }
        for car in Model::all() {
            if let Some(owned) = self.owned(car) {
                text += &format!("car {} {}\n", car.id(), owned.paint);
                for slot in Slot::ALL {
                    let (bought, fitted) = (owned.bought[slot as usize], owned.fitted.get(slot));
                    text += &format!("part {} {} {bought} {fitted}\n", car.id(), slot as usize);
                }
            }
        }
        text
    }

    /// Reads what [`to_text`](Self::to_text) wrote. Lines that make no sense
    /// are left out.
    pub fn from_text(text: &str) -> Career {
        let mut career = Career::default();
        for line in text.lines() {
            let _ = career.read(line);
        }
        career
    }

    fn read(&mut self, line: &str) -> Option<()> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let car = Model::from_id;
        match words[..] {
            ["credits", credits] => self.credits = credits.parse().ok()?,
            ["place", entry, place] => {
                let place = place.parse().ok().filter(|place| *place > 0)?;
                *self.places.get_mut(entry.parse::<usize>().ok()?)? = Some(place);
            }
            ["car", id, paint] => {
                let paint = paint.parse().ok()?;
                self.cars[car(id)?.index()] = Some(Owned {
                    paint,
                    ..Owned::default()
                });
            }
            ["part", id, slot, bought, fitted] => {
                let owned = self.cars[car(id)?.index()].as_mut()?;
                let slot = *Slot::ALL.get(slot.parse::<usize>().ok()?)?;
                let fitted: usize = fitted.parse().ok()?;
                owned.bought[slot as usize] = bought.parse().ok()?;
                if fitted < slot.parts().len() && owned.has(slot, fitted) {
                    owned.fitted = owned.fitted.with(slot, fitted);
                }
            }
            _ => {}
        }
        Some(())
    }
}

/// An opponent's car of this model, for a player with a car like this.
pub fn opponent(model: Model, entry: Option<Entry>, player: &CarSpec) -> CarSpec {
    let rating = rival_rating(entry, Figures::of(player).rating());
    matched(&model.spec(), rating)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn muscle() -> Model {
        Model::from_id("muscle").unwrap()
    }

    #[test]
    fn a_good_place_opens_the_next_event() {
        let mut career = Career::default();
        let open = |career: &Career| Entry::all().filter(|e| career.is_open(*e)).count();
        assert_eq!(open(&career), 5);
        let fine = Damage::default();
        assert_eq!(career.finish(Entry(0), 4, &fine).opened, None);
        assert_eq!(career.finish(Entry(0), 3, &fine).opened, Some(Entry(1)));
        assert_eq!(career.finish(Entry(0), 1, &fine).opened, None);
        // A drag race has to be won.
        assert_eq!(career.finish(Entry(16), 2, &fine).opened, None);
        assert_eq!(career.finish(Entry(16), 1, &fine).opened, Some(Entry(17)));
        // The last of a kind opens nothing.
        assert_eq!(career.finish(Entry(3), 1, &fine).opened, None);
        assert_eq!(open(&career), 7);
        assert_eq!(career.wins(), 3);
    }

    #[test]
    fn events_pay_and_repairs_never_eat_it_all() {
        let mut career = Career::default();
        let mut wreck = Damage::default();
        assert_eq!(career.finish(Entry(4), 1, &wreck).prize, 1000);
        assert_eq!(career.finish(Entry(4), 1, &wreck).prize, 500);
        wreck.engine = 0.9;
        wreck.wheels = [1.0; 4];
        let payout = career.finish(Entry(4), 6, &wreck);
        assert_eq!((payout.prize, payout.repairs), (150, 60));
        assert_eq!(career.credits, 500 + 1500 + 90);
    }

    #[test]
    fn three_poor_races_pay_for_a_part() {
        let mut career = Career::default();
        for _ in 0..3 {
            career.finish(Entry(0), 6, &Damage::default());
        }
        let cheapest = Slot::ALL.map(|slot| slot.parts()[1].price);
        assert!(career.credits >= *cheapest.iter().max().unwrap());
    }

    #[test]
    fn parts_are_paid_for_once() {
        let mut career = Career::default();
        let car = Model::default();
        assert!(!career.fit(car, Slot::Engine, 3), "too dear");
        assert!(career.fit(car, Slot::Engine, 1));
        assert_eq!(career.credits, 0);
        assert!(career.fit(car, Slot::Engine, 0));
        assert!(career.fit(car, Slot::Engine, 1));
        assert!(!career.fit(car, Slot::Engine, 9));
        assert!(!career.fit(muscle(), Slot::Engine, 1), "not owned");
        assert!(career.spec(car).torque[2] > car.spec().torque[2]);
    }

    #[test]
    fn survives_being_saved() {
        let mut career = Career {
            credits: 9000,
            ..Career::default()
        };
        career.finish(Entry(7), 2, &Damage::default());
        assert!(career.buy_car(muscle()));
        assert!(!career.buy_car(muscle()));
        assert!(career.fit(muscle(), Slot::Tyres, 4));
        assert!(career.fit(muscle(), Slot::Tyres, 2));
        career.paint(muscle(), 3);
        assert_eq!(Career::from_text(&career.to_text()), career);
        let odd = "credits x\nplace 99 1\nplace 2 0\npart muscle 3 1 1\npart hatch 0 0 3\nnonsense";
        assert_eq!(Career::from_text(odd), Career::default());
    }
}
