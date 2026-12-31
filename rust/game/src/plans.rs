//! Everything about a race that can be worked out without Godot. That happens
//! on a thread of its own, so that the loading screen keeps moving.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::JoinHandle;

use racer_core::career::{Entry, opponent};
use racer_core::city_model::{self, Front};
use racer_core::field::Field;
use racer_core::garage::Model;
use racer_core::ghost::Ghost;
use racer_core::glam::Vec3;
use racer_core::lamplight::LampLight;
use racer_core::mesh::Mesh;
use racer_core::scenery::Scenery;
use racer_core::shade::{Caster, ShadeMap};
use racer_core::stars;
use racer_core::stock::{self, Woods};
use racer_core::track::{Course, Event, Season, Track};
use racer_core::vehicle::CarSpec;

use crate::world;

pub struct Plans {
    pub track: Track,
    pub scenery: Scenery,
    pub field: Option<Field>,
    /// The drive that sets the pace in the player's car, and how long it took.
    pub pace: (Ghost, f32),
    pub woods: Arc<Woods>,
    pub ground: Vec<Mesh>,
    /// Shadows of the trees. A city has none.
    pub shade: Option<ShadeMap>,
    pub city: Option<CityPlans>,
}

pub struct CityPlans {
    pub fronts: Vec<Vec<Front>>,
    pub light: LampLight,
}

/// What the plans are drawn up for.
#[derive(Clone)]
pub struct Brief {
    pub event: Event,
    pub entry: Option<Entry>,
    pub model: Model,
    /// The player's car.
    pub spec: CarSpec,
    /// Where the sun is.
    pub to_sun: Vec3,
}

/// Plans in the making.
pub struct Planning {
    thread: JoinHandle<Plans>,
    done: Arc<AtomicUsize>,
    event: Event,
}

impl Planning {
    /// How many pieces of work it takes.
    pub const PARTS: usize = 4;

    pub fn start(brief: Brief) -> Planning {
        let done = Arc::new(AtomicUsize::new(0));
        let event = brief.event;
        let count = done.clone();
        let thread = std::thread::spawn(move || {
            draw_up(&brief, || {
                count.fetch_add(1, Ordering::Relaxed);
            })
        });
        Planning {
            thread,
            done,
            event,
        }
    }

    /// Pieces of work done so far.
    pub fn done(&self) -> usize {
        self.done.load(Ordering::Relaxed)
    }

    pub fn is_over(&self) -> bool {
        self.thread.is_finished()
    }

    /// Waits for the plans if they are not ready yet.
    pub fn finish(self) -> Plans {
        self.thread.join().expect("every race can be planned")
    }

    /// What is being worked on.
    pub fn says(&self) -> &'static str {
        let city = self.event.course == Course::Street;
        let season = self.event.season;
        match (self.done(), self.event.course) {
            (0, Course::Stage) => "Finding a way through the hills",
            (0, Course::Circuit) => "Drawing the racing line",
            (0, Course::Offroad) => "Heaping up the jumps",
            (0, Course::Street) => "Closing the streets to traffic",
            (0, Course::Drag) => "Rolling a quarter mile flat",
            (1, _) => match season {
                Season::Spring => "Growing blossom and fresh leaves",
                Season::Summer => "Growing oaks, birches and pines",
                Season::Autumn => "Turning the leaves gold",
                Season::Winter => "Covering the trees in snow",
            },
            (2, _) if city => "Wetting the tarmac and laying bricks",
            (2, _) => match season {
                Season::Spring => "Filling puddles and softening the mud",
                Season::Summer => "Spreading gravel and grass",
                Season::Autumn => "Scattering fallen leaves",
                Season::Winter => "Packing snow and polishing ice",
            },
            _ if city => "Switching on the street lamps",
            _ => "Working out where shadows fall",
        }
    }
}

fn draw_up(brief: &Brief, done: impl Fn()) -> Plans {
    let track = Track::of(brief.event);
    let scenery = Scenery::generate(&track);
    let field = (track.course.rivals() > 0).then(|| {
        let tune = |model| opponent(model, brief.entry, &brief.spec);
        let nerve = brief.entry.map_or(1.0, Entry::nerve);
        Field::line_up(&track, brief.model, tune, nerve)
    });
    let pace = stars::pace(&track, &scenery, brief.spec.clone());
    done();
    let woods = stock::woods(track.season);
    done();
    stock::mix_ground(track.season, track.city.is_some());
    done();
    let city = track.city.as_ref().map(|city| {
        let fronts = city_model::fronts(city, track.seed);
        let light = LampLight::cast(city, &scenery.lamps, &fronts);
        CityPlans { fronts, light }
    });
    let shade = city.is_none().then(|| {
        ShadeMap::cast(
            &track,
            &Caster::all(&scenery, &woods.outlines),
            brief.to_sun,
        )
    });
    let ground = world::ground_meshes(&track, &scenery);
    done();
    Plans {
        track,
        scenery,
        field,
        pace,
        woods,
        ground,
        shade,
        city,
    }
}
