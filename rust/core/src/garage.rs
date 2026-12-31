//! The cars there are to drive.

use crate::car_shape::BodyShape;
use crate::figures::Figures;
use crate::roster::{self, Car, Class};
use crate::sound::EngineVoice;
use crate::vehicle::CarSpec;

/// Colours of the body and its stripes.
type Colours = ([f32; 3], [f32; 3]);
/// Colours to choose from. The first is each car's own.
pub const PAINTS: [Option<Colours>; 8] = [
    None,
    Some(([0.62, 0.05, 0.05], [0.92, 0.9, 0.82])),
    Some(([0.05, 0.16, 0.5], [0.95, 0.72, 0.12])),
    Some(([0.05, 0.27, 0.17], [0.9, 0.86, 0.72])),
    Some(([0.93, 0.66, 0.08], [0.06, 0.06, 0.07])),
    Some(([0.36, 0.1, 0.42], [0.35, 0.85, 0.8])),
    Some(([0.06, 0.065, 0.075], [0.88, 0.55, 0.12])),
    Some(([0.5, 0.53, 0.56], [0.75, 0.1, 0.08])),
];

/// One of the cars, by its place in the list.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Model(u8);

impl Model {
    pub const COUNT: usize = roster::COUNT;
    /// The first car.
    pub const RALLY_HATCH: Model = Model(0);

    pub fn all() -> impl Iterator<Item = Model> + Clone {
        (0..Model::COUNT as u8).map(Model)
    }

    pub fn of_class(class: Class) -> impl Iterator<Item = Model> + Clone {
        Model::all().filter(move |model| model.class() == class)
    }

    pub fn from_id(id: &str) -> Option<Model> {
        Model::all().find(|model| model.id() == id)
    }

    fn car(self) -> &'static Car {
        roster::car_at(self.0 as usize)
    }

    /// Its place among all cars.
    pub fn index(self) -> usize {
        self.0 as usize
    }

    /// Name in settings and saved times.
    pub fn id(self) -> &'static str {
        self.car().id
    }

    pub fn name(self) -> &'static str {
        self.car().name
    }

    pub fn class(self) -> Class {
        self.car().class
    }

    /// The car some places further on in its class, which goes round.
    pub fn step(self, by: isize) -> Model {
        let class: Vec<Model> = Model::of_class(self.class()).collect();
        let place = self.place() as isize + by;
        class[place.rem_euclid(class.len() as isize) as usize]
    }

    /// Its place in its class.
    pub fn place(self) -> usize {
        Model::of_class(self.class())
            .take_while(|model| *model != self)
            .count()
    }

    /// In credits. The quicker the car, the steeper it gets.
    pub fn price(self) -> u32 {
        let rating = Figures::of(&self.spec()).rating();
        let more = rating - 268.0;
        let steep = if more > 0.0 { 0.0175 } else { 0.0152 };
        let price = 2500.0 * (more * steep).exp();
        (price / 100.0).round() as u32 * 100
    }

    pub fn spec(self) -> CarSpec {
        self.car().spec()
    }

    pub fn shape(self) -> BodyShape {
        self.car().shape()
    }

    /// In one of the [`PAINTS`].
    pub fn painted(self, paint: usize) -> BodyShape {
        let mut shape = self.shape();
        if let Some(Some((body, stripes))) = PAINTS.get(paint) {
            (shape.paint, shape.accent) = (*body, *stripes);
        }
        shape
    }

    pub fn voice(self) -> EngineVoice {
        self.car().voice()
    }
}

impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
