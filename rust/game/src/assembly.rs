//! Puts a race together a piece at a time, one per frame, with the loading
//! screen telling what is going on.

use racer_core::car_shape::BodyShape;
use racer_core::career::{Entry, Owned};
use racer_core::garage::Model;
use racer_core::track::{Course, Event};
use racer_core::vehicle::CarSpec;

use crate::light;
use crate::plans::{Brief, Planning, Plans};
use crate::settings::{Quality, thousands};
use crate::stage::Stage;
use crate::world::World;

/// Everything that decides what a race looks like and how it goes.
#[derive(Clone, Copy, PartialEq)]
pub struct Setup {
    pub event: Event,
    /// In the career.
    pub entry: Option<Entry>,
    /// How many stars the player has there.
    pub stars: usize,
    pub model: Model,
    pub owned: Owned,
    pub quality: Quality,
}

impl Setup {
    pub fn spec(&self) -> CarSpec {
        self.owned.fitted.apply(self.model.spec())
    }

    pub fn shape(&self) -> BodyShape {
        self.model.painted(self.owned.paint)
    }
}

/// Pieces that need Godot and come after the plans.
#[derive(Clone, Copy)]
enum Piece {
    Sky,
    Trees,
    Ground,
    LowPlants,
    Furniture,
    Cars,
}

const PIECES: [Piece; 6] = [
    Piece::Sky,
    Piece::Trees,
    Piece::Ground,
    Piece::LowPlants,
    Piece::Furniture,
    Piece::Cars,
];

enum State {
    Planning(Planning),
    /// How many pieces are there already.
    Building(Box<(Plans, World)>, usize),
    Done,
}

pub struct Assembly {
    setup: Setup,
    /// Puts the car somewhere along the road, for testing.
    start_at: Option<f32>,
    state: State,
}

impl Assembly {
    pub const STEPS: usize = Planning::PARTS + PIECES.len();

    /// Usually the plans are made meanwhile. Films and self-drives count frames,
    /// so there everything waits for them.
    pub fn start(setup: Setup, start_at: Option<f32>, wait: bool) -> Assembly {
        let planning = Planning::start(Brief {
            event: setup.event,
            entry: setup.entry,
            model: setup.model,
            spec: setup.spec(),
            to_sun: light::sunlight(setup.event).0,
        });
        while wait && !planning.is_over() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Assembly {
            setup,
            start_at,
            state: State::Planning(planning),
        }
    }

    pub fn steps_done(&self) -> usize {
        match &self.state {
            State::Planning(planning) => planning.done(),
            State::Building(_, pieces) => Planning::PARTS + pieces,
            State::Done => Assembly::STEPS,
        }
    }

    /// What the next step does.
    pub fn says(&self) -> String {
        let (plans, piece) = match &self.state {
            State::Planning(planning) => return planning.says().into(),
            State::Building(site, piece) => (&site.0, PIECES[*piece]),
            State::Done => return String::new(),
        };
        let city = self.setup.event.course == Course::Street;
        match piece {
            Piece::Sky => "Painting the sky".into(),
            Piece::Trees => {
                let trees = plans.scenery.trees.len() + plans.scenery.backdrop.len();
                format!("Planting {} trees", thousands(trees as u32))
            }
            Piece::Ground if city => "Putting up the buildings".into(),
            Piece::Ground => {
                let length = plans.track.lap().unwrap_or(plans.track.length());
                format!("Laying {:.1} km of road", length / 1000.0)
            }
            Piece::LowPlants => "Sowing grass and scattering rocks".into(),
            Piece::Furniture => format!(
                "Putting up {} signs and the start line",
                plans.scenery.signs.len()
            ),
            Piece::Cars => match &plans.field {
                Some(field) => format!("Rolling {} cars to the grid", field.rivals.len() + 1),
                None => format!("Fuelling your {}", self.setup.model.name().to_lowercase()),
            },
        }
    }

    /// Does one step, if there is one to do yet.
    pub fn step(&mut self) -> Option<Stage> {
        let quality = self.setup.quality;
        let state = std::mem::replace(&mut self.state, State::Done);
        self.state = match state {
            State::Planning(planning) if !planning.is_over() => State::Planning(planning),
            State::Planning(planning) => {
                let world = World::new(self.setup.event, quality);
                State::Building(Box::new((planning.finish(), world)), 1)
            }
            State::Building(mut site, piece) => {
                let (plans, world) = &mut *site;
                match PIECES[piece] {
                    Piece::Sky => {}
                    Piece::Trees => world.plant_trees(plans, quality),
                    Piece::Ground => world.lay_ground(plans, quality),
                    Piece::LowPlants => world.grow_low_plants(plans, quality),
                    Piece::Furniture => world.furnish(plans, quality),
                    Piece::Cars => {
                        let (plans, world) = *site;
                        return Some(Stage::build(self.setup, plans, world, self.start_at));
                    }
                }
                State::Building(site, piece + 1)
            }
            State::Done => State::Done,
        };
        None
    }
}
