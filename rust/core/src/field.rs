//! The other cars in a race, and who is in front.

use glam::Vec3;

use crate::drag::{self, Gearbox, Habits};
use crate::driver::Driver;
use crate::garage::Model;
use crate::rng::Rng;
use crate::scenery::{ObstacleKind, Scenery};
use crate::track::{Course, Track};
use crate::vehicle::{Car, CarSpec, Controls, DT, Damage, Impact};

/// Rivals in a circuit race.
pub const RIVALS: usize = 5;
pub const NAMES: [&str; RIVALS] = ["Blue", "Yellow", "Green", "Red", "Grey"];
/// Body and stripes of each.
const COLOURS: [([f32; 3], [f32; 3]); RIVALS] = [
    ([0.07, 0.2, 0.5], [0.95, 0.75, 0.15]),
    ([0.92, 0.62, 0.08], [0.12, 0.12, 0.14]),
    ([0.1, 0.36, 0.22], [0.92, 0.9, 0.82]),
    ([0.62, 0.08, 0.07], [0.92, 0.9, 0.82]),
    ([0.16, 0.17, 0.2], [0.25, 0.75, 0.8]),
];
const NUMBERS: [u8; RIVALS] = [4, 11, 36, 58, 72];
/// Metres between rows of the grid, and from the middle of the road.
const ROW: f32 = 7.5;
const COLUMN: f32 = 2.0;
/// Half the room cars leave each other side by side.
const ABREAST: f32 = 2.3;
/// Hits from other cars do less harm than walls and trees.
const SOFTNESS: f32 = 0.55;

/// Where a car starts: distance along the road and metres to the right.
/// Place 0 is at the front.
pub fn grid_place(track: &Track, place: usize) -> (f32, f32) {
    let side = if place.is_multiple_of(2) { -1.0 } else { 1.0 };
    if track.course == Course::Drag {
        return (track.start - 3.2, side * drag::LANE);
    }
    (track.start - 5.0 - ROW * place as f32, side * COLUMN)
}

pub struct Rival {
    pub model: Model,
    /// The colour of its body.
    pub name: &'static str,
    /// On its doors. No two have the same.
    pub number: u8,
    /// Body and stripes.
    pub colours: ([f32; 3], [f32; 3]),
    pub car: Car,
    /// As it was a step earlier.
    pub last: Car,
    pub throttle: f32,
    pub braking: bool,
    pub progress: f32,
    /// Seconds from the start to the finish line, once there.
    pub finished: Option<f32>,
    driver: Driver,
    /// How it times a drag race.
    habits: Option<Habits>,
    /// The side of the road it likes when nobody is near.
    home: f32,
    stuck_for: f32,
}

pub struct Field {
    pub rivals: Vec<Rival>,
}

impl Field {
    /// Lines rivals up in front of the player, who starts last. A drag race is
    /// between two cars of the `player`'s model. `tune` gives each model's car,
    /// and `nerve` is how close to the limit they dare to go, 1 being the usual.
    pub fn line_up(
        track: &Track,
        player: Model,
        tune: impl Fn(Model) -> CarSpec,
        nerve: f32,
    ) -> Field {
        let drag = track.course == Course::Drag;
        let mut rng = Rng::stream(track.seed, 0xF1E1);
        // Everyone brings another car of the same class.
        let mut team: Vec<Model> = Model::of_class(player.class())
            .filter(|model| *model != player)
            .collect();
        let first = track.seed as usize % team.len();
        team.rotate_left(first);
        let rivals = (0..track.course.rivals())
            .map(|place| {
                let (progress, side) = grid_place(track, place);
                let looks = if drag {
                    track.seed as usize % RIVALS
                } else {
                    place
                };
                let model = if drag {
                    player
                } else {
                    team[place % team.len()]
                };
                let mut car = Car::on_road(tune(model), track, progress);
                car.move_aside(track, side);
                car.gearbox = drag.then(Gearbox::default);
                // The quickest start in front, but not by much.
                let skill = 0.74 - 0.03 * place as f32 + rng.range(-0.015, 0.015);
                let skill = skill * nerve;
                Rival {
                    model,
                    name: NAMES[looks],
                    number: NUMBERS[looks],
                    colours: COLOURS[looks],
                    last: car.clone(),
                    car,
                    throttle: 0.0,
                    braking: false,
                    progress,
                    finished: None,
                    driver: Driver { skill, lane: side },
                    habits: drag.then(|| Habits::of_rival(&mut rng)),
                    home: rng.range(-1.4, 1.4),
                    stuck_for: 0.0,
                }
            })
            .collect();
        Field { rivals }
    }

    /// Moves every rival on by [`DT`] and lets cars bump. `time` is that since
    /// the start, or `None` before it.
    pub fn step(
        &mut self,
        player: &mut Car,
        player_progress: f32,
        time: Option<f32>,
        track: &Track,
        scenery: &Scenery,
        impacts: &mut Vec<Impact>,
    ) {
        // Progress, distance from the middle and speed of every car.
        let side = |car: &Car| {
            track
                .locate(car.pos.x, car.pos.z)
                .map_or(0.0, |(_, side)| side)
        };
        let mut traffic: Vec<(f32, f32, f32)> = self
            .rivals
            .iter()
            .map(|r| (r.progress, side(&r.car), r.car.speed()))
            .collect();
        traffic.push((player_progress, side(player), player.speed()));

        for (i, rival) in self.rivals.iter_mut().enumerate() {
            rival.last = rival.car.clone();
            let others = traffic
                .iter()
                .enumerate()
                .filter(|(k, _)| *k != i)
                .map(|(_, car)| *car);
            rival.drive(others, traffic[i].1, time, track, scenery);
        }

        for i in 0..self.rivals.len() {
            let (before, rest) = self.rivals.split_at_mut(i);
            let rival = &mut rest[0].car;
            for other in before {
                rival.collide(&mut other.car);
            }
            if let Some((closing, place, push)) = player.collide(rival) {
                let speed = closing * SOFTNESS;
                let impact = Impact {
                    local_point: place,
                    local_push: player.rot.inverse() * push,
                    speed,
                    struck: ObstacleKind::Solid,
                };
                if impact.severity() > 0.0 {
                    player.damage.add(place, speed, &player.spec);
                    impacts.push(impact);
                }
            }
        }
    }

    /// The place of a player who has not finished yet, 1 being first.
    pub fn place(&self, progress: f32) -> usize {
        let ahead = |rival: &&Rival| rival.finished.is_some() || rival.progress > progress;
        1 + self.rivals.iter().filter(ahead).count()
    }

    /// Everyone from first to last, at the moment that the player reaches the
    /// finish. The player is `None`.
    pub fn order(&self) -> Vec<Option<&Rival>> {
        let mut rivals: Vec<&Rival> = self.rivals.iter().collect();
        rivals.sort_by(|a, b| {
            let time = |rival: &Rival| rival.finished.unwrap_or(f32::MAX);
            let by_time = time(a).total_cmp(&time(b));
            by_time.then(b.progress.total_cmp(&a.progress))
        });
        let home = rivals.iter().filter(|r| r.finished.is_some()).count();
        let mut order: Vec<Option<&Rival>> = rivals.into_iter().map(Some).collect();
        order.insert(home, None);
        order
    }
}

impl Rival {
    fn drive(
        &mut self,
        others: impl Iterator<Item = (f32, f32, f32)>,
        side: f32,
        time: Option<f32>,
        track: &Track,
        scenery: &Scenery,
    ) {
        let controls = match self.habits {
            Some(habits) if self.finished.is_none() => {
                habits.drive(&self.car, track, self.driver.lane, time)
            }
            Some(_) => Controls {
                throttle: 0.0,
                brake: 0.5,
                ..self.driver.drive(&self.car, track)
            },
            None => self.race(others, side, time, track),
        };
        self.throttle = controls.throttle;
        self.braking = controls.brake > 0.1;
        self.car.step(&controls, track, scenery, &mut Vec::new());
        // Nobody wants to watch rivals break down.
        self.car.damage = Damage::default();
        self.keep_going(time, track);
    }

    /// Finds a way round the others.
    fn race(
        &mut self,
        others: impl Iterator<Item = (f32, f32, f32)>,
        side: f32,
        time: Option<f32>,
        track: &Track,
    ) -> Controls {
        let speed = self.car.speed();
        // Clip the inside of the corner just ahead.
        let bend = track.at(self.progress + 10.0 + speed * 0.6).curvature;
        let mut lane = self.home * 0.6 + (bend * 90.0).clamp(-1.0, 1.0) * 2.4;
        let mut held_up = f32::MAX;
        for (progress, beside, pace) in others {
            let gap = progress - self.progress;
            let reach = 8.0 + (speed - pace).max(0.0) * 1.6;
            if gap > -4.5 && gap < reach && (lane - beside).abs() < ABREAST {
                // Go round on the side with more room.
                let way = if (beside - side).abs() > 0.4 {
                    (side - beside).signum()
                } else {
                    -beside.signum()
                };
                lane = beside + way * ABREAST;
                if gap > 3.5 && (side - beside).abs() < 1.7 {
                    held_up = held_up.min(pace + (gap - 5.5) * 1.2);
                }
            }
        }
        let room = track.at(self.progress).half_width - 1.3;
        let lane = lane.clamp(-room, room);
        let ease = 3.2 * DT;
        self.driver.lane += (lane - self.driver.lane).clamp(-ease, ease);

        let mut controls = match time {
            Some(_) => self.driver.drive(&self.car, track),
            None => Controls {
                handbrake: true,
                ..Controls::default()
            },
        };
        if speed > held_up {
            controls.throttle = 0.0;
            controls.brake = controls.brake.max(((speed - held_up) * 0.25).min(0.8));
        }
        if self.finished.is_some() {
            // An easy lap to cool down.
            controls.throttle = controls.throttle.min(if speed > 14.0 { 0.0 } else { 0.4 });
        }
        controls
    }

    /// Keeps count of how far it is, and puts it back on the road when stuck.
    fn keep_going(&mut self, time: Option<f32>, track: &Track) {
        let speed = self.car.speed();
        let Some(time) = time else {
            return;
        };
        let place = track.locate(self.car.pos.x, self.car.pos.z);
        let well = place.is_some_and(|(_, side)| side.abs() < 16.0)
            && self.car.up().y > 0.3
            && speed.abs() > 1.5;
        let parked = self.habits.is_some() && (self.finished.is_some() || time < 3.0);
        self.stuck_for = if well || parked {
            0.0
        } else {
            self.stuck_for + DT
        };
        if self.stuck_for > 3.0 {
            self.stuck_for = 0.0;
            self.car.place(track, self.progress);
            self.last = self.car.clone();
        } else if let Some((s, _)) = place {
            self.progress = track.carry_on(self.progress, s);
        }
        if self.progress >= track.finish && self.finished.is_none() {
            self.finished = Some(time);
        }
    }
}

impl Car {
    /// Shifts a standing car across the road.
    pub fn move_aside(&mut self, track: &Track, side: f32) {
        self.pos += self.rot * Vec3::X * side;
        let height = track.height(self.pos.x, self.pos.z);
        self.pos.y = height + self.spec.com_height + 0.03;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{Course, Season};

    #[test]
    fn orders_everyone_at_the_finish() {
        let track = Track::circuit(Course::Circuit, 1, Season::Summer);
        let mut field = Field::line_up(&track, Model::RALLY_HATCH, Model::spec, 1.0);
        for (rival, progress) in field
            .rivals
            .iter_mut()
            .zip([900.0, 800.0, 950.0, 990.0, 700.0])
        {
            rival.progress = progress;
        }
        field.rivals[1].finished = Some(98.0);
        field.rivals[4].finished = Some(97.0);
        let names: Vec<&str> = field
            .order()
            .iter()
            .map(|rival| rival.map_or("You", |rival| rival.name))
            .collect();
        assert_eq!(names, ["Grey", "Yellow", "You", "Red", "Green", "Blue"]);
        assert_eq!(field.place(1000.0), 3);
    }
}
