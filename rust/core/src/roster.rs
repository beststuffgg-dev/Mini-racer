//! Every car there is: at least ten in each of eight classes. A class sets what its
//! cars have in common, and each car says where it differs.

// 3.14 is a place along a car here, not a circle.
#![allow(clippy::approx_constant)]

mod classics;
mod hatchbacks;
mod pickups;
mod racing;
mod rally;
mod saloons;
mod sports;
mod suvs;

use glam::Vec3;

use crate::blueprint::{
    Blueprint, Cowl, Decal, Detail, Finish, Helm, Inlay, Inside, Lever, Seats, View,
};
use crate::car_model::Part;
use crate::car_shape::{BodyShape, Cabin, Rims};
use crate::ground::KINDS;
use crate::sound::EngineVoice;
use crate::vehicle::CarSpec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Hatchback,
    Saloon,
    Suv,
    Sports,
    Racing,
    Rally,
    Pickup,
    Muscle,
}

impl Class {
    pub const ALL: [Class; 8] = [
        Class::Hatchback,
        Class::Saloon,
        Class::Suv,
        Class::Sports,
        Class::Racing,
        Class::Rally,
        Class::Pickup,
        Class::Muscle,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Class::Hatchback => "Hatchbacks",
            Class::Saloon => "Saloons",
            Class::Suv => "SUVs",
            Class::Sports => "Sports",
            Class::Racing => "Racing",
            Class::Rally => "Rally",
            Class::Pickup => "Pickups",
            Class::Muscle => "Classics",
        }
    }
}

/// Which part of its range an engine pulls best in.
#[derive(Clone, Copy)]
enum Pull {
    Low,
    Even,
    High,
}

#[derive(Clone, Copy)]
pub(crate) struct Drive {
    mass: f32,
    horsepower: f32,
    redline: f32,
    pull: Pull,
    /// Share of the drive that goes to the front wheels.
    front: f32,
    grip: f32,
    downforce: f32,
    /// Metres per second lost in a second of hard braking.
    brakes: f32,
    /// Wheel travel in metres, and how stiff the springs are; 1 is the usual.
    travel: f32,
    stiff: f32,
    /// How much wheelspin it allows; 1 is tidy.
    slip: f32,
    drag: f32,
    /// Where the highest gear runs out, in kilometres an hour.
    top: f32,
    voice: EngineVoice,
}

pub(crate) struct Car {
    /// Name in settings and saved times. Never change one.
    pub id: &'static str,
    pub name: &'static str,
    pub class: Class,
    make: Make,
}

enum Make {
    Built(&'static Blueprint, Drive),
    /// Drawn like the others, with a feel of its own.
    Tuned(&'static Blueprint, fn() -> CarSpec, EngineVoice),
}

impl Car {
    pub fn shape(&self) -> BodyShape {
        match &self.make {
            Make::Built(plan, _) | Make::Tuned(plan, ..) => BodyShape::drawn(plan),
        }
    }

    pub fn spec(&self) -> CarSpec {
        match &self.make {
            Make::Built(plan, drive) => drive.spec(&BodyShape::drawn(plan)),
            Make::Tuned(_, spec, _) => spec(),
        }
    }

    pub fn voice(&self) -> EngineVoice {
        match &self.make {
            Make::Built(_, drive) => drive.voice,
            Make::Tuned(.., voice) => *voice,
        }
    }
}

impl Drive {
    fn spec(&self, shape: &BodyShape) -> CarSpec {
        // Torque at even steps from standing still to the redline.
        let curve: [f32; 9] = match self.pull {
            Pull::Low => [0.6, 0.8, 0.95, 1.0, 0.98, 0.93, 0.84, 0.68, 0.45],
            Pull::Even => [0.38, 0.52, 0.72, 0.92, 1.0, 0.98, 0.93, 0.82, 0.55],
            Pull::High => [0.3, 0.42, 0.56, 0.7, 0.84, 0.95, 1.0, 0.97, 0.74],
        };
        let torque: [f32; 8] = std::array::from_fn(|i| {
            let place = (1000.0 * (i + 1) as f32 / self.redline * 8.0).min(7.999);
            let (low, share) = (place as usize, place.fract());
            curve[low] + (curve[low + 1] - curve[low]) * share
        });
        let radius = shape.wheel_radius;
        let (long, half_width) = (shape.rear - shape.front, shape.half_width);
        let turns = self.redline * std::f32::consts::TAU / 60.0;
        let gears = [3.3, 2.3, 1.72, 1.34, 1.08, 0.88];
        // The engine runs out of revs before it runs out of power, so that
        // longer gears are of use.
        let watts = self.horsepower * 745.7;
        let most = 0.9 * (watts / self.drag).cbrt();
        let top = (self.top / 3.6).min(most);
        let mut spec = CarSpec {
            mass: self.mass,
            inertia: Vec3::new(
                self.mass * long * long * 0.088,
                self.mass * long * long * 0.073,
                self.mass * half_width * half_width * 0.61,
            ),
            // The heavy parts sit low.
            com_height: 0.2 + 0.21 * shape.roof_height + 0.4 * (shape.sill - 0.27),
            half_track: shape.half_track,
            front_axle: -shape.front_axle,
            rear_axle: shape.rear_axle,
            wheel_radius: radius,
            travel: self.travel,
            spring: self.mass * 32.3 * self.stiff,
            damping: self.mass * 2.9 * self.stiff.sqrt(),
            anti_roll: self.mass * 7.3 * self.stiff,
            torque,
            redline: self.redline,
            gears,
            reverse: 3.2,
            shift_time: 0.14,
            final_drive: turns * radius / (top * gears[5]),
            front_drive: self.front,
            axle_lock: if self.front > 0.0 && self.front < 1.0 {
                18.0
            } else {
                0.0
            },
            wheelspin: self.slip,
            brake_torque: self.brakes * self.mass * radius,
            brake_front: 0.6,
            drag: self.drag,
            downforce: self.downforce,
            grip: self.grip,
            half_size: Vec3::new(half_width + 0.02, shape.roof_height * 0.436, long / 2.0),
            diff_lock: 60.0,
            bias: 0.0,
            turbo: 0.0,
            tyres: [1.0; KINDS],
            toughness: 1.0,
        };
        let more = self.horsepower / spec.horsepower();
        spec.torque.iter_mut().for_each(|torque| *torque *= more);
        spec
    }
}

const fn grey(light: f32) -> [f32; 3] {
    [light, light, light * 1.03]
}

const WHITE: [f32; 3] = [0.9, 0.9, 0.87];
const CREAM: [f32; 3] = [0.86, 0.8, 0.64];
const BLACK: [f32; 3] = [0.03, 0.03, 0.035];
const RED: [f32; 3] = [0.6, 0.035, 0.03];
const ORANGE: [f32; 3] = [0.84, 0.33, 0.03];
const YELLOW: [f32; 3] = [0.9, 0.62, 0.05];
const NAVY: [f32; 3] = [0.015, 0.035, 0.13];
const SILVER: [f32; 3] = grey(0.55);
const GREY: [f32; 3] = grey(0.2);

const HATCH_DRIVE: Drive = Drive {
    mass: 1080.0,
    horsepower: 160.0,
    redline: 6800.0,
    pull: Pull::Even,
    front: 1.0,
    grip: 1.4,
    downforce: 0.3,
    brakes: 14.0,
    travel: 0.24,
    stiff: 1.0,
    slip: 1.0,
    drag: 0.6,
    top: 215.0,
    voice: EngineVoice::FOUR,
};

const SALOON_DRIVE: Drive = Drive {
    mass: 1480.0,
    horsepower: 240.0,
    redline: 6500.0,
    front: 0.0,
    grip: 1.4,
    brakes: 14.3,
    slip: 1.5,
    top: 245.0,
    voice: EngineVoice::SIX,
    ..HATCH_DRIVE
};

const SUV_DRIVE: Drive = Drive {
    mass: 1850.0,
    horsepower: 280.0,
    redline: 6000.0,
    pull: Pull::Low,
    front: 0.45,
    grip: 1.38,
    brakes: 13.6,
    travel: 0.32,
    stiff: 0.95,
    drag: 0.85,
    top: 220.0,
    voice: EngineVoice::SIX,
    ..HATCH_DRIVE
};

const SPORTS_DRIVE: Drive = Drive {
    mass: 1320.0,
    horsepower: 340.0,
    redline: 7600.0,
    pull: Pull::High,
    front: 0.0,
    grip: 1.54,
    downforce: 0.8,
    brakes: 15.8,
    travel: 0.2,
    stiff: 1.25,
    slip: 1.4,
    drag: 0.52,
    top: 275.0,
    voice: EngineVoice::SIX,
};

const RACING_DRIVE: Drive = Drive {
    mass: 1220.0,
    horsepower: 480.0,
    redline: 8000.0,
    grip: 1.7,
    downforce: 2.4,
    brakes: 18.0,
    travel: 0.17,
    stiff: 1.5,
    drag: 0.68,
    top: 290.0,
    ..SPORTS_DRIVE
};
const SINGLE_DRIVE: Drive = Drive {
    mass: 700.0,
    horsepower: 320.0,
    redline: 7900.0,
    grip: 1.78,
    downforce: 2.2,
    brakes: 19.0,
    slip: 1.0,
    drag: 0.72,
    top: 265.0,
    voice: EngineVoice::FOUR,
    ..RACING_DRIVE
};

const RALLY_DRIVE: Drive = Drive {
    mass: 1230.0,
    horsepower: 340.0,
    redline: 7200.0,
    front: 0.45,
    grip: 1.52,
    downforce: 1.0,
    brakes: 15.6,
    travel: 0.28,
    drag: 0.64,
    top: 235.0,
    ..HATCH_DRIVE
};

const PICKUP_DRIVE: Drive = Drive {
    mass: 1780.0,
    horsepower: 270.0,
    redline: 5600.0,
    front: 0.4,
    grip: 1.36,
    slip: 1.3,
    top: 205.0,
    voice: EngineVoice::EIGHT,
    ..SUV_DRIVE
};

const MUSCLE_DRIVE: Drive = Drive {
    mass: 1560.0,
    horsepower: 380.0,
    redline: 5900.0,
    pull: Pull::Low,
    front: 0.0,
    grip: 1.36,
    downforce: 0.25,
    brakes: 12.8,
    travel: 0.25,
    stiff: 0.85,
    slip: 2.3,
    drag: 0.68,
    top: 240.0,
    voice: EngineVoice::EIGHT,
};
const CLASSIC_DRIVE: Drive = Drive {
    mass: 1020.0,
    horsepower: 175.0,
    redline: 6600.0,
    pull: Pull::Even,
    grip: 1.32,
    brakes: 12.6,
    slip: 1.8,
    drag: 0.6,
    top: 210.0,
    voice: EngineVoice::FOUR,
    ..MUSCLE_DRIVE
};

const fn built(
    id: &'static str,
    name: &'static str,
    class: Class,
    plan: &'static Blueprint,
    drive: Drive,
) -> Car {
    Car {
        id,
        name,
        class,
        make: Make::Built(plan, drive),
    }
}

/// In the order of the garage. New cars may go anywhere but first, where the
/// one stands that everyone starts with.
static CLASSES: [&[Car]; 8] = [
    &hatchbacks::CARS,
    &saloons::CARS,
    &suvs::CARS,
    &sports::CARS,
    &racing::CARS,
    &rally::CARS,
    &pickups::CARS,
    &classics::CARS,
];

/// How many cars there are.
pub(crate) const COUNT: usize = 81;

/// The car at a place in the garage's order.
pub(crate) fn car_at(place: usize) -> &'static Car {
    CLASSES
        .iter()
        .flat_map(|class| class.iter())
        .nth(place)
        .expect("a car's place is below their number")
}
