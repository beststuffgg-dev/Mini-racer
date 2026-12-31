//! The main game: forty events, the stars and credits they give, and the cars
//! those buy.

use crate::figures::{Figures, matched};
use crate::garage::Model;
use crate::parts::{Fitted, Slot};
use crate::roster::Class;
use crate::stars::{self, Targets};
use crate::track::{Course, Event, Season};
use crate::vehicle::{CarSpec, Damage};

/// Events of each kind, in the order that they open. Each has a second one at
/// the other time of day.
pub const SEASONS: [Season; 4] = [
    Season::Summer,
    Season::Spring,
    Season::Autumn,
    Season::Winter,
];
/// How many events are the first of their season.
const FIRSTS: usize = Course::ALL.len() * SEASONS.len();
pub const EVENTS: usize = 2 * FIRSTS;
const START_CREDITS: u32 = 500;
/// For first, second and third place, and for any other.
const PRIZES: [u32; 4] = [1000, 600, 450, 300];
/// The same in the second to fourth event of a kind, as a share.
const RAISES: [f32; 4] = [1.0, 1.3, 1.6, 2.0];
/// Rating of the opponents in the first to fourth event of a kind.
const RATINGS: [f32; 4] = [285.0, 305.0, 325.0, 350.0];
/// How much better they are in the second event of a season, and how much more
/// it pays.
const SECOND_RATING: f32 = 10.0;
const SECOND_RAISE: f32 = 1.2;
/// How close to the limit they dare to go, compared to a quick race.
/// Measured for each road, so that the winner takes about 0.94 of the pace in
/// the first event of a kind, or a little more, and 0.92 in the last.
#[rustfmt::skip]
const NERVES: [f32; EVENTS] = [
    1.0, 1.0, 1.0, 1.0,
    0.75, 0.85, 0.89, 0.885,
    0.81, 0.91, 0.86, 0.905,
    0.785, 0.945, 0.835, 0.91,
    1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0,
    0.845, 0.835, 0.835, 0.925,
    0.86, 0.91, 0.82, 0.91,
    0.815, 0.845, 0.885, 0.82,
    1.0, 1.0, 1.0, 1.0,
];
/// Drag races are over in seconds, so they pay less.
const DRAG_PRIZE: f32 = 0.5;
/// What an event pays when it is done no better than before, as a share of the
/// prize for winning it, and the same for a drag race.
const AGAIN: f32 = 0.5;
const DRAG_AGAIN: f32 = 0.2;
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
/// The same for the second events.
const SECOND_SEEDS: [[u32; 4]; Course::ALL.len()] = [
    [17, 8, 5, 13],
    [6, 12, 14, 8],
    [5, 9, 3, 12],
    [5, 2, 8, 13],
    [6, 3, 9, 8],
];
/// What [`stars::pace`] takes for each event, in seconds, in a car like the
/// rivals'.
#[rustfmt::skip]
pub const PARS: [f32; EVENTS] = [
    118.0, 123.5, 119.0, 125.5,
    102.6, 126.7, 116.2, 123.5,
    131.8, 123.0, 117.7, 118.1,
    117.3, 126.9, 115.5, 114.9,
    12.1, 11.9, 11.4, 11.4,
    113.0, 133.0, 119.0, 131.0,
    94.0, 117.4, 101.1, 118.3,
    117.9, 129.5, 106.5, 113.3,
    114.7, 142.5, 135.8, 120.1,
    11.9, 11.6, 11.2, 11.2,
];
/// Times of the others on a rally stage, compared to that.
const PACES: [f32; 5] = [0.97, 1.02, 1.07, 1.12, 1.17];
/// How much slower they all are in the first to fourth event.
const EASE: [f32; 4] = [1.12, 1.08, 1.04, 1.0];

/// One of the events, by its place in the list. The second ones come after all
/// the first ones, which were there before them. Saved careers rely on that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry(pub usize);

impl Entry {
    pub fn all() -> impl Iterator<Item = Entry> {
        (0..EVENTS).map(Entry)
    }

    pub fn of(course: Course, step: usize, second: bool) -> Entry {
        let first = course as usize * SEASONS.len() + step;
        Entry(first + if second { FIRSTS } else { 0 })
    }

    /// Those that this one opens.
    pub fn opens(self) -> impl Iterator<Item = Entry> {
        [Entry(self.0 + FIRSTS), Entry(self.0 + 1)]
            .into_iter()
            .filter(move |next| next.0 < EVENTS && next.before() == Some(self))
    }

    /// Whether it is the second of its season.
    pub fn is_second(self) -> bool {
        self.0 >= FIRSTS
    }

    /// How many of its kind come before it.
    pub fn step(self) -> usize {
        self.0 % SEASONS.len()
    }

    /// Kinds of race stand in the order of [`Course::ALL`].
    pub fn event(self) -> Event {
        let course = self.0 % FIRSTS / SEASONS.len();
        let seeds = if self.is_second() {
            SECOND_SEEDS
        } else {
            SEEDS
        };
        let seed = seeds[course][self.step()];
        let event = Event::new(Course::ALL[course], seed, SEASONS[self.step()]);
        Event {
            night: event.night != self.is_second(),
            ..event
        }
    }

    /// The one that has to be done well before this one opens.
    pub fn before(self) -> Option<Entry> {
        if self.is_second() {
            Some(Entry(self.0 - FIRSTS))
        } else {
            (self.step() > 0).then(|| Entry(self.0 - 1))
        }
    }

    /// The place it takes to open the next one.
    pub fn place_needed(self) -> usize {
        if self.is_drag() { 1 } else { 3 }
    }

    pub fn rating(self) -> f32 {
        let more = if self.is_second() { SECOND_RATING } else { 0.0 };
        RATINGS[self.step()] + more
    }

    pub fn nerve(self) -> f32 {
        NERVES[self.0]
    }

    pub fn prize(self, place: usize) -> u32 {
        let prize = PRIZES[place.clamp(1, PRIZES.len()) - 1];
        let more = if self.is_second() { SECOND_RAISE } else { 1.0 };
        let less = if self.is_drag() { DRAG_PRIZE } else { 1.0 };
        in_tens(prize as f32 * RAISES[self.step()] * more * less)
    }

    fn is_drag(self) -> bool {
        self.event().course == Course::Drag
    }

    /// What the driver who sets the pace takes, in a car like the rivals'.
    pub fn par(self) -> f32 {
        PARS[self.0]
    }

    /// How much more time there is on a rally stage, where nobody else shows
    /// how quick it can be done.
    fn ease(self) -> f32 {
        if self.event().course == Course::Stage {
            EASE[self.step()]
        } else {
            1.0
        }
    }

    /// The times that earn stars. They allow only half as much extra time as
    /// it takes to win.
    pub fn targets(self) -> Targets {
        Targets::of(self.event().course, self.par() * self.ease().sqrt())
    }

    /// The times to beat on a rally stage, quickest first.
    pub fn times(self) -> Option<[f32; 5]> {
        (self.event().course == Course::Stage)
            .then(|| PACES.map(|pace| pace * self.par() * self.ease()))
    }
}

fn in_tens(credits: f32) -> u32 {
    (credits / 10.0).round() as u32 * 10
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payout {
    pub stars: usize,
    pub prize: u32,
    pub repairs: u32,
    /// The events that opened with this result.
    pub opened: Vec<Entry>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Career {
    pub credits: u32,
    /// The best place in each event.
    places: [Option<usize>; EVENTS],
    /// The most stars in each event.
    stars: [usize; EVENTS],
    cars: [Option<Owned>; Model::COUNT],
}

impl Default for Career {
    fn default() -> Self {
        let mut cars = [None; Model::COUNT];
        cars[Model::default().index()] = Some(Owned::default());
        Career {
            credits: START_CREDITS,
            places: [None; EVENTS],
            stars: [0; EVENTS],
            cars,
        }
    }
}

impl Career {
    pub fn place(&self, entry: Entry) -> Option<usize> {
        self.places[entry.0]
    }

    /// The most stars so far. Events done before there were any count for one.
    pub fn stars(&self, entry: Entry) -> usize {
        let least = usize::from(self.place(entry).is_some());
        self.stars[entry.0].max(least)
    }

    pub fn all_stars(&self) -> usize {
        Entry::all().map(|entry| self.stars(entry)).sum()
    }

    /// Stars in events of one kind.
    pub fn stars_in(&self, course: Course) -> usize {
        let events = Entry::all().filter(|entry| entry.event().course == course);
        events.map(|entry| self.stars(entry)).sum()
    }

    pub fn is_open(&self, entry: Entry) -> bool {
        entry.before().is_none_or(|before| {
            self.place(before)
                .is_some_and(|place| place <= before.place_needed())
        })
    }

    /// The event of a kind to go for: the first open one that is not won yet,
    /// or else one that still has stars to give.
    pub fn next_up(&self, course: Course) -> Entry {
        let mut open = (0..SEASONS.len())
            .flat_map(|step| [false, true].map(|second| Entry::of(course, step, second)))
            .filter(|entry| self.is_open(*entry));
        let mut again = open.clone();
        open.find(|entry| self.place(*entry) != Some(1))
            .or_else(|| again.find(|entry| self.stars(*entry) < stars::MOST))
            .unwrap_or(Entry::of(course, 0, false))
    }

    pub fn garage(&self) -> Vec<Model> {
        let cars = Model::all().filter(|car| self.owned(*car).is_some());
        cars.collect()
    }

    /// The car some places further on in the garage, which goes round.
    pub fn step(&self, from: Model, by: isize) -> Model {
        let cars = self.garage();
        let place = cars.iter().position(|car| *car == from).unwrap_or(0) as isize;
        cars[(place + by).rem_euclid(cars.len() as isize) as usize]
    }

    pub fn owned(&self, car: Model) -> Option<&Owned> {
        self.cars[car.index()].as_ref()
    }

    /// The car to show first in the shop: one that is still to be had, if there
    /// is any.
    pub fn first_of(&self, class: Class) -> Model {
        let mut cars = Model::of_class(class);
        let first = cars.clone().next().unwrap_or_default();
        cars.find(|car| self.owned(*car).is_none()).unwrap_or(first)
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

    /// What each star would pay for this result. It is less if neither the
    /// place nor the stars are better than before, and coming second again
    /// never pays more than winning again.
    pub fn worth(&self, entry: Entry, place: usize, stars: usize) -> u32 {
        let prize = entry.prize(place);
        let best = self.place(entry).unwrap_or(usize::MAX);
        if place < best || stars > self.stars(entry) {
            return prize;
        }
        let share = if entry.is_drag() { DRAG_AGAIN } else { AGAIN };
        if best == 1 {
            in_tens(prize as f32 * share)
        } else {
            prize.min(in_tens(entry.prize(1) as f32 * share))
        }
    }

    /// Settles an event. Each star pays what it is worth once.
    pub fn finish(&mut self, entry: Entry, place: usize, time: f32, damage: &Damage) -> Payout {
        let stars = entry.targets().stars(time);
        let closed: Vec<Entry> = entry.opens().filter(|next| !self.is_open(*next)).collect();
        let prize = self.worth(entry, place, stars) * stars as u32;
        let harm = damage.engine + damage.wheels.iter().sum::<f32>() / 4.0;
        let repairs = (600.0 * harm).min(prize as f32 * DEAREST) as u32 / 10 * 10;
        self.credits += prize - repairs;
        let best = &mut self.places[entry.0];
        *best = Some(best.map_or(place, |best| best.min(place)));
        self.stars[entry.0] = self.stars[entry.0].max(stars);
        Payout {
            stars,
            prize,
            repairs,
            opened: closed
                .into_iter()
                .filter(|next| self.is_open(*next))
                .collect(),
        }
    }

    /// Pays for a race outside the career.
    pub fn earn(&mut self, prize: u32) {
        self.credits += prize;
    }

    /// Everything as lines of text, to keep in a file.
    pub fn to_text(&self) -> String {
        let mut text = format!("credits {}\n", self.credits);
        for (i, place) in self.places.iter().enumerate() {
            if let Some(place) = place {
                text += &format!("place {i} {place}\n");
            }
            if self.stars[i] > 0 {
                text += &format!("stars {i} {}\n", self.stars[i]);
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
            ["stars", entry, count] => {
                let count = count.parse().ok().filter(|count| *count <= stars::MOST)?;
                *self.stars.get_mut(entry.parse::<usize>().ok()?)? = count;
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

    /// Good for one star only.
    const SLOW: f32 = 400.0;

    #[test]
    fn a_good_place_opens_the_next_event() {
        let mut career = Career::default();
        let open = |career: &Career| Entry::all().filter(|e| career.is_open(*e)).count();
        assert_eq!(open(&career), 5);
        let fine = Damage::default();
        let mut opened = |entry, place| {
            let opened = career.finish(Entry(entry), place, SLOW, &fine).opened;
            opened.iter().map(|entry| entry.0).collect::<Vec<_>>()
        };
        assert_eq!(opened(0, 4), []);
        assert_eq!(opened(0, 3), [20, 1]);
        assert_eq!(opened(0, 1), []);
        // A drag race has to be won.
        assert_eq!(opened(16, 2), []);
        assert_eq!(opened(16, 1), [36, 17]);
        // The last season opens only its second event, and that one nothing.
        assert_eq!(opened(3, 1), [23]);
        assert_eq!(opened(23, 1), []);
        assert_eq!(open(&career), 10);
        assert_eq!(career.all_stars(), 4);
        assert_eq!(career.stars_in(Course::Stage), 3);
        assert_eq!(career.next_up(Course::Stage), Entry(20));
        assert_eq!(career.next_up(Course::Street), Entry(12));
    }

    #[test]
    fn every_season_has_a_race_by_day_and_one_at_night() {
        for course in Course::ALL {
            for step in 0..SEASONS.len() {
                let [first, second] = [false, true].map(|second| Entry::of(course, step, second));
                assert_eq!((first.step(), second.step()), (step, step));
                assert_eq!(second.before(), Some(first));
                let (first, second) = (first.event(), second.event());
                assert_eq!((first.course, second.course), (course, course));
                assert_eq!(first.season, second.season);
                assert!(first.at_usual_time() && !second.at_usual_time());
                assert_ne!(first.seed, second.seed);
            }
        }
    }

    #[test]
    fn the_garage_goes_round() {
        let mut career = Career::default();
        let first = Model::default();
        assert_eq!(career.step(first, 1), first);
        career.credits = 9000;
        career.buy_car(muscle());
        assert_eq!(career.garage(), [first, muscle()]);
        assert_eq!(career.step(first, 1), muscle());
        assert_eq!(career.step(muscle(), 1), first);
        assert_eq!(career.step(first, -1), muscle());
    }

    #[test]
    fn events_pay_and_repairs_never_eat_it_all() {
        let mut career = Career::default();
        let mut wreck = Damage::default();
        assert_eq!(career.finish(Entry(4), 1, SLOW, &wreck).prize, 1000);
        assert_eq!(career.finish(Entry(4), 1, SLOW, &wreck).prize, 500);
        wreck.engine = 0.9;
        wreck.wheels = [1.0; 4];
        let payout = career.finish(Entry(4), 6, SLOW, &wreck);
        assert_eq!((payout.prize, payout.repairs), (150, 60));
        assert_eq!(career.credits, 500 + 1500 + 90);
    }

    #[test]
    fn stars_multiply_the_prize() {
        let mut career = Career::default();
        let (entry, fine) = (Entry(4), Damage::default());
        let targets = entry.targets();
        let mut drive = |place, time| {
            let payout = career.finish(entry, place, time, &fine);
            (payout.stars, payout.prize)
        };
        assert_eq!(drive(3, targets.two), (2, 900));
        assert_eq!(drive(1, SLOW), (1, 1000));
        // Won before, but never with this many stars.
        assert_eq!(drive(1, targets.three), (3, 3000));
        assert_eq!(drive(1, targets.three), (3, 1500));
        assert_eq!(career.stars(entry), 3);
        assert_eq!(career.next_up(Course::Circuit), Entry(24));
    }

    #[test]
    fn doing_no_better_never_pays_more_than_winning_again() {
        let fine = Damage::default();
        for entry in [Entry(4), Entry(16)] {
            let mut career = Career::default();
            let mut drive = |place| career.finish(entry, place, 1.0, &fine).prize;
            assert_eq!(drive(2), 3 * entry.prize(2));
            let second = drive(2);
            assert_eq!(drive(1), 3 * entry.prize(1));
            assert!(second <= drive(1));
        }
        // Drag races are short, so doing them over and over pays little.
        assert!(entry_again(16) * 4 < entry_again(4));
    }

    fn entry_again(entry: usize) -> u32 {
        let mut career = Career::default();
        career.finish(Entry(entry), 1, 1.0, &Damage::default());
        career.worth(Entry(entry), 1, stars::MOST)
    }

    #[test]
    fn careers_from_before_stars_have_one_for_each_event() {
        let career = Career::from_text("place 0 1\nplace 1 4\nstars 2 9");
        assert_eq!(career.all_stars(), 2);
        // The first event was won, but has more stars to give.
        assert_eq!(career.next_up(Course::Stage), Entry(20));
    }

    #[test]
    fn three_poor_races_pay_for_a_part() {
        let mut career = Career::default();
        for _ in 0..3 {
            career.finish(Entry(0), 6, SLOW, &Damage::default());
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
        career.finish(Entry(7), 2, 1.0, &Damage::default());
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
