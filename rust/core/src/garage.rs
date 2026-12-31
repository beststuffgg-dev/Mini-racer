//! The cars there are to drive.

use crate::car_model::BodyShape;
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Model {
    #[default]
    RallyHatch,
    MuscleCoupe,
}

impl Model {
    pub const ALL: [Model; 2] = [Model::RallyHatch, Model::MuscleCoupe];

    /// Name in settings and saved times. Never change one.
    pub fn id(self) -> &'static str {
        match self {
            Model::RallyHatch => "hatch",
            Model::MuscleCoupe => "muscle",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Model::RallyHatch => "Rally hatch",
            Model::MuscleCoupe => "Muscle car",
        }
    }

    /// In credits.
    pub fn price(self) -> u32 {
        match self {
            Model::RallyHatch => 3000,
            Model::MuscleCoupe => 2500,
        }
    }

    pub fn spec(self) -> CarSpec {
        match self {
            Model::RallyHatch => CarSpec::rally_hatch(),
            Model::MuscleCoupe => CarSpec::muscle_coupe(),
        }
    }

    pub fn shape(self) -> BodyShape {
        match self {
            Model::RallyHatch => BodyShape::rally_hatch(),
            Model::MuscleCoupe => BodyShape::muscle_coupe(),
        }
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
        match self {
            Model::RallyHatch => EngineVoice::FOUR,
            Model::MuscleCoupe => EngineVoice::EIGHT,
        }
    }
}
