//! Every car there is: ten in each of eight classes. A class sets what its
//! cars have in common, and each car says where it differs.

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
use crate::car_shape::{
    BodyShape, Cabin, Grille, HeadLamps, Hood, Rims, Stripes, Style, TailLamps, Wing,
};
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

/// Measurements in metres. Places along the car count from the front bumper,
/// as shares of its length.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    long: f32,
    wide: f32,
    high: f32,
    /// Front bumper to front axle, and between the axles.
    overhang: f32,
    wheelbase: f32,
    ride: f32,
    wheel: f32,
    tread: f32,
    flare: f32,
    /// Heights of the bonnet's front edge, the foot of the windscreen and the
    /// tail.
    nose: f32,
    cowl: f32,
    tail: f32,
    /// Foot and top of the windscreen, end of the roof, foot of the rear window.
    screen: [f32; 4],
    /// Half width of the roof compared to that of the body.
    roof: f32,
    doors: &'static [f32],
    paint: [f32; 3],
    accent: [f32; 3],
    style: Style,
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
    /// Measured and tuned by hand.
    ByHand(fn() -> BodyShape, fn() -> CarSpec, EngineVoice),
    Drawn(Look, Drive),
    Built(&'static Blueprint, Drive),
    /// Drawn like the others, with a feel of its own.
    Tuned(&'static Blueprint, fn() -> CarSpec, EngineVoice),
}

impl Car {
    pub fn shape(&self) -> BodyShape {
        match &self.make {
            Make::ByHand(shape, ..) => shape(),
            Make::Drawn(look, _) => look.shape(),
            Make::Built(plan, _) | Make::Tuned(plan, ..) => BodyShape::drawn(plan),
        }
    }

    pub fn spec(&self) -> CarSpec {
        match &self.make {
            Make::ByHand(_, spec, _) => spec(),
            Make::Drawn(look, drive) => drive.spec(&look.shape()),
            Make::Built(plan, drive) => drive.spec(&BodyShape::drawn(plan)),
            Make::Tuned(_, spec, _) => spec(),
        }
    }

    pub fn voice(&self) -> EngineVoice {
        match &self.make {
            Make::ByHand(.., voice) => *voice,
            Make::Drawn(_, drive) | Make::Built(_, drive) => drive.voice,
            Make::Tuned(.., voice) => *voice,
        }
    }
}

impl Look {
    fn shape(&self) -> BodyShape {
        // The middle between the axles is the origin.
        let front = -(self.overhang + self.wheelbase / 2.0);
        let along = |share: f32| front + share * self.long;
        let half_width = self.wide / 2.0;
        BodyShape {
            half_width,
            front,
            rear: front + self.long,
            front_axle: -self.wheelbase / 2.0,
            rear_axle: self.wheelbase / 2.0,
            half_track: half_width + self.flare - self.tread + 0.01,
            wheel_radius: self.wheel,
            arch_radius: self.wheel + 0.085,
            flare: self.flare,
            sill: self.ride,
            nose_height: self.nose,
            cowl_height: self.cowl,
            tail_height: self.tail,
            roof_height: self.high,
            screen_base: along(self.screen[0]),
            roof_front: along(self.screen[1]),
            roof_rear: along(self.screen[2]),
            window_rear: along(self.screen[3]),
            roof_half_width: half_width * self.roof,
            paint: self.paint,
            accent: self.accent,
            tread: self.tread,
            doors: self.doors,
            style: self.style,
            drawing: None,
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
const MAROON: [f32; 3] = [0.24, 0.02, 0.035];
const ORANGE: [f32; 3] = [0.84, 0.33, 0.03];
const YELLOW: [f32; 3] = [0.9, 0.62, 0.05];
const LIME: [f32; 3] = [0.42, 0.66, 0.06];
const GREEN: [f32; 3] = [0.03, 0.2, 0.09];
const OLIVE: [f32; 3] = [0.2, 0.22, 0.09];
const MINT: [f32; 3] = [0.45, 0.72, 0.6];
const TEAL: [f32; 3] = [0.02, 0.3, 0.33];
const SKY: [f32; 3] = [0.3, 0.55, 0.78];
const BLUE: [f32; 3] = [0.03, 0.12, 0.45];
const NAVY: [f32; 3] = [0.015, 0.035, 0.13];
const PURPLE: [f32; 3] = [0.24, 0.06, 0.34];
const PINK: [f32; 3] = [0.8, 0.3, 0.42];
const BROWN: [f32; 3] = [0.2, 0.1, 0.05];
const SAND: [f32; 3] = [0.62, 0.48, 0.3];
const SILVER: [f32; 3] = grey(0.55);
const GREY: [f32; 3] = grey(0.2);

const HATCH: Look = Look {
    long: 3.95,
    wide: 1.7,
    high: 1.42,
    overhang: 0.76,
    wheelbase: 2.5,
    ride: 0.26,
    wheel: 0.31,
    tread: 0.1,
    flare: 0.02,
    nose: 0.74,
    cowl: 0.94,
    tail: 0.98,
    screen: [0.29, 0.45, 0.84, 0.96],
    roof: 0.7,
    doors: &[0.4],
    paint: WHITE,
    accent: BLACK,
    style: Style::PLAIN,
};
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

const SALOON: Look = Look {
    long: 4.7,
    wide: 1.8,
    high: 1.43,
    overhang: 0.86,
    wheelbase: 2.78,
    ride: 0.26,
    wheel: 0.33,
    tread: 0.11,
    flare: 0.015,
    nose: 0.76,
    cowl: 0.93,
    tail: 0.98,
    screen: [0.29, 0.41, 0.68, 0.82],
    roof: 0.68,
    doors: &[0.08, 0.86],
    paint: SILVER,
    accent: BLACK,
    style: Style::PLAIN,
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

const SUV: Look = Look {
    long: 4.6,
    wide: 1.9,
    high: 1.82,
    overhang: 0.84,
    wheelbase: 2.75,
    ride: 0.42,
    wheel: 0.385,
    tread: 0.125,
    flare: 0.035,
    nose: 1.0,
    cowl: 1.16,
    tail: 1.2,
    screen: [0.27, 0.37, 0.9, 0.98],
    roof: 0.74,
    doors: &[0.08, 0.92],
    paint: GREEN,
    accent: GREY,
    style: Style {
        grille: Grille::Slots,
        rims: Rims::Spokes(6),
        roof_rack: true,
        ..Style::PLAIN
    },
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

const SPORTS: Look = Look {
    long: 4.3,
    wide: 1.84,
    high: 1.26,
    overhang: 0.88,
    wheelbase: 2.5,
    ride: 0.2,
    wheel: 0.335,
    tread: 0.13,
    flare: 0.045,
    nose: 0.63,
    cowl: 0.84,
    tail: 0.88,
    screen: [0.32, 0.47, 0.66, 0.9],
    roof: 0.62,
    doors: &[0.5],
    paint: RED,
    accent: BLACK,
    style: Style {
        head: HeadLamps::Slim,
        tail: TailLamps::Round,
        grille: Grille::Closed,
        rims: Rims::Spokes(5),
        ..Style::PLAIN
    },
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

const GRAND_TOURER: Look = Look {
    long: 4.55,
    wide: 1.98,
    high: 1.18,
    overhang: 0.98,
    wheelbase: 2.65,
    ride: 0.16,
    wheel: 0.345,
    tread: 0.155,
    flare: 0.06,
    nose: 0.6,
    cowl: 0.8,
    tail: 0.88,
    screen: [0.33, 0.48, 0.64, 0.88],
    style: Style {
        wing: Wing::Racing,
        hood: Hood::Vents,
        stripes: Stripes::Sweep,
        number: Some(8),
        ..SPORTS.style
    },
    ..SPORTS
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
const SINGLE_SEATER: Look = Look {
    long: 4.5,
    wide: 1.76,
    high: 1.0,
    overhang: 0.85,
    wheelbase: 2.9,
    ride: 0.14,
    wheel: 0.325,
    tread: 0.16,
    flare: 0.0,
    nose: 0.45,
    cowl: 0.64,
    tail: 0.5,
    screen: [0.4, 0.45, 0.6, 0.65],
    roof: 0.3,
    doors: &[],
    paint: RED,
    accent: WHITE,
    style: Style {
        cabin: Cabin::Single,
        stripes: Stripes::Top,
        rims: Rims::Spokes(5),
        ..Style::PLAIN
    },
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

const RALLY: Look = Look {
    long: 4.1,
    wide: 1.8,
    overhang: 0.8,
    wheelbase: 2.52,
    ride: 0.29,
    wheel: 0.33,
    tread: 0.115,
    flare: 0.07,
    screen: [0.31, 0.47, 0.8, 0.94],
    style: Style::RALLY,
    ..HATCH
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

const PICKUP: Look = Look {
    long: 5.1,
    wide: 1.9,
    high: 1.76,
    overhang: 0.86,
    wheelbase: 3.1,
    ride: 0.42,
    wheel: 0.385,
    tread: 0.125,
    flare: 0.03,
    nose: 1.0,
    cowl: 1.12,
    tail: 1.08,
    screen: [0.27, 0.36, 0.52, 0.56],
    roof: 0.74,
    doors: &[0.12],
    paint: BLUE,
    accent: WHITE,
    style: Style {
        cabin: Cabin::Pickup,
        rims: Rims::Spokes(6),
        ..Style::PLAIN
    },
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

const MUSCLE: Look = Look {
    long: 4.75,
    wide: 1.86,
    high: 1.36,
    overhang: 0.9,
    wheelbase: 2.8,
    ride: 0.26,
    wheel: 0.34,
    tread: 0.12,
    flare: 0.03,
    nose: 0.78,
    cowl: 0.9,
    tail: 0.9,
    screen: [0.38, 0.51, 0.7, 0.86],
    roof: 0.66,
    doors: &[0.55],
    paint: ORANGE,
    accent: BLACK,
    style: Style {
        hood: Hood::Intake,
        stripes: Stripes::Top,
        rims: Rims::Spokes(5),
        ..Style::PLAIN
    },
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
const CLASSIC: Look = Look {
    long: 4.2,
    wide: 1.62,
    high: 1.38,
    overhang: 0.72,
    wheelbase: 2.5,
    ride: 0.27,
    wheel: 0.315,
    tread: 0.085,
    flare: 0.02,
    nose: 0.76,
    cowl: 0.92,
    tail: 0.88,
    screen: [0.34, 0.44, 0.64, 0.76],
    roof: 0.7,
    doors: &[0.45],
    paint: CREAM,
    accent: MAROON,
    style: Style {
        head: HeadLamps::Round,
        tail: TailLamps::Round,
        grille: Grille::Chrome,
        rims: Rims::Steel,
        chrome: true,
        ..Style::PLAIN
    },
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

const fn car(id: &'static str, name: &'static str, class: Class, look: Look, drive: Drive) -> Car {
    Car {
        id,
        name,
        class,
        make: Make::Drawn(look, drive),
    }
}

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
