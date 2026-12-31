//! The cars there are to drive.

use crate::car_model::BodyShape;
use crate::sound::EngineVoice;
use crate::vehicle::CarSpec;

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

    pub fn voice(self) -> EngineVoice {
        match self {
            Model::RallyHatch => EngineVoice::FOUR,
            Model::MuscleCoupe => EngineVoice::EIGHT,
        }
    }
}
