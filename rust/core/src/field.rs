//! The other cars in a race, and who is in front.

use glam::Vec3;

use crate::driver::Driver;
use crate::garage::Model;
use crate::rng::Rng;
use crate::scenery::{ObstacleKind, Scenery};
use crate::track::Track;
use crate::vehicle::{Car, Controls, DT, Damage, Impact};

/// Rivals in a circuit race.
pub const RIVALS: usize = 5;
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
    let side = if place.is_multiple_of(2) {
        -COLUMN
    } else {
        COLUMN
    };
    (track.start - 5.0 - ROW * place as f32, side)
}

pub struct Rival {
    pub model: Model,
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
    /// The side of the road it likes when nobody is near.
    home: f32,
    stuck_for: f32,
}

pub struct Field {
    pub rivals: Vec<Rival>,
}

impl Field {
    /// Lines rivals up in front of the player, who starts last.
    pub fn line_up(track: &Track) -> Field {
        let mut rng = Rng::stream(track.seed, 0xF1E1);
        let rivals = (0..RIVALS)
            .map(|place| {
                let (progress, side) = grid_place(track, place);
                let model = Model::ALL[(place + track.seed as usize) % Model::ALL.len()];
                let mut car = Car::on_road(model.spec(), track, progress);
                car.move_aside(track, side);
                // The quickest start in front, but not by much.
                let skill = 0.74 - 0.03 * place as f32 + rng.range(-0.015, 0.015);
                Rival {
                    model,
                    number: NUMBERS[place],
                    colours: COLOURS[place],
                    last: car.clone(),
                    car,
                    throttle: 0.0,
                    braking: false,
                    progress,
                    finished: None,
                    driver: Driver { skill, lane: side },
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
                    player.damage.add(place, speed, player.spec.half_size);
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
        self.throttle = controls.throttle;
        self.braking = controls.brake > 0.1;
        self.car.step(&controls, track, scenery, &mut Vec::new());
        // Nobody wants to watch rivals break down.
        self.car.damage = Damage::default();

        let Some(time) = time else {
            return;
        };
        let place = track.locate(self.car.pos.x, self.car.pos.z);
        let well = place.is_some_and(|(_, side)| side.abs() < 16.0)
            && self.car.up().y > 0.3
            && speed.abs() > 1.5;
        self.stuck_for = if well { 0.0 } else { self.stuck_for + DT };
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
