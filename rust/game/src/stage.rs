//! One drive along one road: what is on the road, and the rules of the race.

use godot::prelude::*;
use racer_core::career::Entry;
use racer_core::drag::Gearbox;
use racer_core::field::{Field, grid_place};
use racer_core::garage::Model;
use racer_core::ghost::Ghost;
use racer_core::glam::Vec3;
use racer_core::rock::Rock;
use racer_core::scenery::{Board, ObstacleKind, Scenery};
use racer_core::stars::{self, Targets};
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::{Car, Controls, DT, Impact};

use crate::assembly::Setup;
use crate::car_view::CarView;
use crate::finish::Finish;
use crate::ghost_view::GhostView;
use crate::plans::Plans;
use crate::records::{self, Times};
use crate::rivals::RivalViews;
use crate::trail::Trails;
use crate::world::World;

pub const SPLITS: usize = 3;
const SPLIT_SHOWN_FOR: f32 = 4.0;
/// Jumping further ahead than this means cutting across the stage.
const LONGEST_CUT: f32 = 70.0;
/// Seconds the car may be off the course or on its roof.
const PATIENCE: f32 = 2.5;

/// Something that the race has to react to.
pub enum Turn {
    /// The car has to go back to the road.
    Lost,
    EngineDied,
    Finished,
}

pub struct Stage {
    /// Holds everything there is to see.
    pub root: Gd<Node3D>,
    /// What it was built for.
    setup: Setup,
    /// Whose car is on show.
    shown: Setup,
    finish: Finish,
    pub event: Event,
    pub model: Model,
    pub track: Track,
    scenery: Scenery,
    pub world: World,
    pub car: Car,
    pub last_car: Car,
    pub view: CarView,
    trails: Trails,
    /// What it takes to get stars.
    pub targets: Targets,
    /// What each star is worth outside the career.
    pub worth: u32,
    /// The drive to race against, on show.
    ghost: Option<GhostView>,
    /// Those raced against, on circuits.
    pub field: Option<(Field, RivalViews)>,
    /// This drive.
    pub recording: Ghost,
    /// Where the car starts: distance along the road and metres to the right.
    start: (f32, f32),
    /// Among the rivals, 1 being first.
    pub place: usize,
    pub time: f32,
    /// How long the engine has been broken.
    dead_for: f32,
    pub progress: f32,
    pub splits: Times,
    pub best: Times,
    /// Difference to the best time at the last split, and until when to show it.
    split_shown: Option<(f32, f32)>,
    stuck_for: f32,
}

impl Stage {
    /// `start_at` puts the car somewhere along the road, for testing.
    pub fn build(setup: Setup, plans: Plans, world: World, start_at: Option<f32>) -> Stage {
        let Setup { event, model, .. } = setup;
        let Plans {
            track,
            scenery,
            field,
            pace: (pace, par),
            ..
        } = plans;
        let (grid, side) = field.as_ref().map_or((track.start, 0.0), |field| {
            grid_place(&track, field.rivals.len())
        });
        let start = start_at.unwrap_or(grid);
        let mut car = Car::on_road(setup.spec(), &track, start);
        car.move_aside(&track, side);
        car.gearbox = (event.course == Course::Drag).then(Gearbox::default);
        let finish = Finish::of(event);
        let view = CarView::build(&setup, &finish);
        let trails = Trails::new(event.season, setup.quality);
        let targets = setup
            .entry
            .map_or_else(|| Targets::of(event.course, par), Entry::targets);
        let ghost = match setup.entry {
            // In the career it shows the way to the next star, and once there
            // are none left, the player's best drive.
            Some(_) => {
                let goal = (setup.stars + 1).clamp(2, stars::MOST);
                let time = targets.time_for(goal).unwrap_or(par);
                records::ghost(event, model)
                    .filter(|_| setup.stars == stars::MOST)
                    .or_else(|| Some(pace.stretched(time / par)))
            }
            None => records::ghost(event, model).filter(|_| field.is_none()),
        };
        let ghost = ghost.map(|ghost| GhostView::build(ghost, &model.shape(), &car));
        let field = field.map(|field| {
            let views = RivalViews::build(&field, &finish);
            (field, views)
        });

        let mut root = Node3D::new_alloc();
        root.set_name("Stage");
        for part in [&trails.root, &world.root, view.debris(), &view.root] {
            root.add_child(part);
        }
        if let Some(ghost) = &ghost {
            root.add_child(&ghost.root);
        }
        if let Some((_, rivals)) = &field {
            root.add_child(&rivals.root);
        }

        Stage {
            root,
            setup,
            shown: setup,
            finish,
            event,
            model,
            best: records::best(event, model),
            progress: start,
            last_car: car.clone(),
            track,
            scenery,
            world,
            car,
            view,
            trails,
            targets,
            worth: stars::worth(par),
            ghost,
            place: field
                .as_ref()
                .map_or(1, |(field, _)| field.rivals.len() + 1),
            field,
            start: (start, side),
            recording: Ghost::default(),
            time: 0.0,
            dead_for: 0.0,
            splits: Times::default(),
            split_shown: None,
            stuck_for: 0.0,
        }
    }

    /// Whether it is what `wanted` asks for, down to the paint of the car.
    pub fn suits(&self, wanted: &Setup) -> bool {
        self.setup == *wanted && self.shown == *wanted
    }

    /// Puts another car, or the same one in other colours, in place of the
    /// player's. Only to look at: the race has to be built for it.
    pub fn show_car(&mut self, wanted: &Setup) {
        let looks = |setup: &Setup| (setup.model, setup.owned.paint);
        if looks(&self.shown) != looks(wanted) {
            self.view.debris().clone().queue_free();
            self.view.root.queue_free();
            self.view = CarView::build(wanted, &self.finish);
            self.root.add_child(self.view.debris());
            self.root.add_child(&self.view.root);
            let mut car = Car::on_road(wanted.spec(), &self.track, self.start.0);
            car.move_aside(&self.track, self.start.1);
            car.gearbox = self.car.gearbox.take();
            self.last_car = car.clone();
            self.car = car;
        }
        self.shown = *wanted;
    }

    /// The place in a career event. On a rally stage the times decide.
    pub fn final_place(&self) -> usize {
        match self.setup.entry.and_then(Entry::times) {
            Some(times) => 1 + times.iter().filter(|time| **time < self.time).count(),
            None => self.place,
        }
    }

    pub fn entry(&self) -> Option<Entry> {
        self.setup.entry
    }

    /// From where to where to look, to see each kind of thing there is.
    pub fn sights(&self) -> Vec<(Vec3, Vec3)> {
        let track = &self.track;
        let up = Vec3::Y * 2.0;
        let behind = |s: f32| (track.at(s - 7.0).pos + up, track.at(s + 6.0).pos);
        let mut sights = vec![behind(self.start.0), behind(track.finish - 15.0)];
        let signs = &self.scenery.signs;
        let barrier = signs.iter().find(|sign| sign.board == Board::Barrier);
        for sign in signs.first().into_iter().chain(barrier) {
            let front = Vec3::new(sign.turn.sin(), 0.0, sign.turn.cos());
            sights.push((sign.pos + front * 9.0 + up, sign.pos));
        }
        for kind in Rock::ALL {
            if let Some((_, _, rock)) = self.scenery.rocks.iter().find(|r| r.0 == kind) {
                sights.push((rock.pos + Vec3::new(4.0, 2.0, 4.0), rock.pos));
            }
        }
        if let Some(lake) = track.lake {
            let centre = Vec3::new(lake.centre.x, lake.level, lake.centre.y);
            let away = |p: Vec3| p.distance_squared(centre);
            let nearest = track
                .points
                .iter()
                .min_by(|a, b| away(a.pos).total_cmp(&away(b.pos)))
                .map_or(centre, |p| p.pos);
            sights.push((nearest + up, centre));
        }
        sights
    }

    /// Shows everything that can turn up while driving. Creeping along leaves
    /// tyre tracks to draw.
    pub fn rehearse(&mut self, frame: usize) {
        let still = Controls::default();
        self.car
            .place(&self.track, self.start.0 + frame as f32 * 0.6);
        // It takes the step to put the wheels on the ground.
        for _ in 0..12 {
            self.car
                .step(&still, &self.track, &self.scenery, &mut Vec::new());
        }
        self.last_car = self.car.clone();
        self.view.update(
            &self.car,
            &self.car,
            0.0,
            &self.track,
            still.throttle,
            false,
            DT,
        );
        self.view.mute();
        self.view.rehearse(true);
        self.trails.update(&self.car, &self.track);
        if let Some(ghost) = &mut self.ghost {
            ghost.rehearse(&self.car);
        }
        if let Some((field, rivals)) = &mut self.field {
            rivals.update(field, 1.0);
        }
    }

    /// The side of the road that the car started on.
    pub fn lane(&self) -> f32 {
        self.start.1
    }

    /// Clears up after rehearsing.
    pub fn line_up(&mut self) {
        let (start, side) = self.start;
        self.car.place(&self.track, start);
        self.car.move_aside(&self.track, side);
        self.last_car = self.car.clone();
        self.trails.clear();
        self.view.rehearse(false);
    }

    pub fn put_back_on_road(&mut self) {
        self.car.place(&self.track, self.progress);
        self.last_car = self.car.clone();
        self.stuck_for = 0.0;
    }

    pub fn mute(&mut self) {
        self.view.mute();
        if let Some((_, rivals)) = &mut self.field {
            rivals.mute();
        }
    }

    /// Moves every car on by [`DT`]. Rivals wait until the race is
    /// `under_way`. Returns how hard the worst hit was, 0 for none.
    pub fn drive(&mut self, controls: &Controls, under_way: bool) -> f32 {
        let mut impacts: Vec<Impact> = Vec::new();
        self.last_car = self.car.clone();
        self.car
            .step(controls, &self.track, &self.scenery, &mut impacts);
        if let Some((field, _)) = &mut self.field {
            field.step(
                &mut self.car,
                self.progress,
                under_way.then_some(self.time),
                &self.track,
                &self.scenery,
                &mut impacts,
            );
        }
        for impact in &impacts {
            self.view.take_hit(impact, &self.car);
            match impact.struck {
                ObstacleKind::Solid => {}
                ObstacleKind::Sign(index) => {
                    let sign = self.world.signs[index].clone();
                    let velocity = self.car.vel * 0.8 + Vec3::Y * 4.0;
                    self.view.throw(sign.upcast(), Vec3::Y * 0.9, velocity);
                }
                ObstacleKind::Bush(index) => self.world.shrubs.flatten(index),
            }
        }
        impacts.iter().map(Impact::severity).fold(0.0, f32::max)
    }

    /// Runs the clock for [`DT`] and applies the rules of the race.
    pub fn judge(&mut self) -> Option<Turn> {
        self.recording.record(self.time, &self.car);
        self.time += DT;
        if self.car.damage.engine_dead() {
            self.dead_for += DT;
            if self.dead_for > PATIENCE {
                return Some(Turn::EngineDied);
            }
        }
        if self.is_lost() {
            return Some(Turn::Lost);
        }
        if let Some((field, _)) = &self.field {
            self.place = field.place(self.progress);
        }
        self.pass_split()
    }

    /// Follows the car along the road, and tells whether it has left it for
    /// good.
    fn is_lost(&mut self) -> bool {
        let car = &self.car;
        let place = self
            .track
            .locate(car.pos.x, car.pos.z)
            .map(|(s, side)| (self.track.carry_on(self.progress, s), side));
        let on_course = place.is_some_and(|(_, side)| side.abs() < 18.0) && car.up().y > 0.25;
        // Playing on the ice is fine; driving into the water is not.
        let lake = self
            .track
            .lake
            .filter(|lake| lake.outside(car.pos.x, car.pos.z) < 0.0);
        let frozen = self.event.season == Season::Winter;
        let on_ice = frozen && lake.is_some() && car.up().y > 0.25;
        let sunk = !frozen && lake.is_some_and(|lake| car.pos.y < lake.level + 0.1);

        self.stuck_for = if on_course || on_ice {
            0.0
        } else {
            self.stuck_for + DT
        };
        let cut = place.is_some_and(|(s, _)| s > self.progress + LONGEST_CUT);
        if let Some((s, _)) = place.filter(|_| on_course && !cut) {
            self.progress = s;
        }
        cut || sunk || self.stuck_for > PATIENCE
    }

    fn pass_split(&mut self) -> Option<Turn> {
        let done = self.splits.0.len();
        let gate = self.track.start + self.track.length() * (done + 1) as f32 / SPLITS as f32;
        if self.progress < gate {
            return None;
        }
        self.splits.0.push(self.time);
        if let Some(best) = self.best.0.get(done) {
            self.split_shown = Some((self.time - best, self.time + SPLIT_SHOWN_FOR));
        }
        (done + 1 == SPLITS).then_some(Turn::Finished)
    }

    /// Difference to the best time at a split passed just now.
    pub fn split(&self) -> Option<f32> {
        self.split_shown
            .filter(|(_, until)| self.time <= *until)
            .map(|(difference, _)| difference)
    }

    /// Moves what there is to see to match the cars. `blend` goes from the
    /// previous physics step (0) to the latest one (1). `ghost_time` is when to
    /// show the ghost, if at all.
    pub fn show(&mut self, controls: &Controls, blend: f32, ghost_time: Option<f32>, delta: f32) {
        let braking = if self.car.gear < 0 {
            controls.throttle > 0.1
        } else {
            controls.brake > 0.1 || controls.handbrake
        };
        self.view.update(
            &self.last_car,
            &self.car,
            blend,
            &self.track,
            controls.throttle,
            braking,
            delta,
        );
        self.trails.update(&self.car, &self.track);
        if let Some(lamps) = &mut self.world.lamps {
            lamps.follow(self.car.pos);
        }
        if let Some((field, rivals)) = &mut self.field {
            rivals.update(field, blend);
        }
        if let Some(ghost) = &mut self.ghost {
            ghost.update(
                ghost_time.unwrap_or(self.time),
                ghost_time.is_some(),
                &self.car,
            );
        }
    }
}
