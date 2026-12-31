//! Every car there is: ten in each of eight classes. A class sets what its
//! cars have in common, and each car says where it differs.

use glam::Vec3;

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
}

impl Car {
    pub fn shape(&self) -> BodyShape {
        match &self.make {
            Make::ByHand(shape, ..) => shape(),
            Make::Drawn(look, _) => look.shape(),
        }
    }

    pub fn spec(&self) -> CarSpec {
        match &self.make {
            Make::ByHand(_, spec, _) => spec(),
            Make::Drawn(look, drive) => drive.spec(&look.shape()),
        }
    }

    pub fn voice(&self) -> EngineVoice {
        match &self.make {
            Make::ByHand(.., voice) => *voice,
            Make::Drawn(_, drive) => drive.voice,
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

/// In the order of the garage, class by class. New ones may go
/// anywhere but first, where the car stands that everyone starts with.
#[rustfmt::skip]
pub(crate) static CARS: [Car; 80] = [
    // Hatchbacks: light, and pulled along by their front wheels.
    Car {
        id: "hatch", name: "Rally hatch", class: Class::Hatchback,
        make: Make::ByHand(BodyShape::rally_hatch, CarSpec::rally_hatch, EngineVoice::FOUR),
    },
    car("pip", "Pip", Class::Hatchback,
        Look { long: 3.2, wide: 1.52, high: 1.4, overhang: 0.55, wheelbase: 2.15, wheel: 0.27, tread: 0.08, nose: 0.76, screen: [0.24, 0.39, 0.86, 0.97], paint: MINT, accent: WHITE,
            style: Style { head: HeadLamps::Round, grille: Grille::Chrome, chrome: true, rims: Rims::Steel, stripes: Stripes::Top, ..Style::PLAIN }, ..HATCH },
        Drive { mass: 720.0, horsepower: 105.0, redline: 7000.0, pull: Pull::High, grip: 1.38, brakes: 13.6, drag: 0.56, top: 180.0, ..HATCH_DRIVE }),
    car("bramble", "Bramble", Class::Hatchback,
        Look { long: 3.7, high: 1.5, paint: PURPLE, accent: PINK, doors: &[-0.02, 0.78], screen: [0.23, 0.41, 0.88, 0.97], nose: 0.8, cowl: 1.0, tail: 1.03,
            style: Style { grille: Grille::Closed, rims: Rims::Spokes(10), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1020.0, horsepower: 138.0, top: 200.0, ..HATCH_DRIVE }),
    car("wicket", "Wicket GTi", Class::Hatchback,
        Look { long: 3.85, high: 1.38, paint: RED, accent: BLACK, screen: [0.3, 0.44, 0.83, 0.97], roof: 0.74,
            style: Style { head: HeadLamps::Twin, stripes: Stripes::Sills, wing: Wing::Lip, rims: Rims::Spokes(4), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 960.0, horsepower: 172.0, redline: 7200.0, pull: Pull::High, grip: 1.43, ..HATCH_DRIVE }),
    car("tansy", "Tansy", Class::Hatchback,
        Look { long: 4.15, wide: 1.74, paint: YELLOW, accent: GREY, doors: &[-0.04, 0.8], screen: [0.27, 0.42, 0.82, 0.97],
            style: Style { tail: TailLamps::Bar, head: HeadLamps::Slim, ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1210.0, horsepower: 190.0, pull: Pull::Low, grip: 1.41, top: 225.0, ..HATCH_DRIVE }),
    car("jolt", "Jolt", Class::Hatchback,
        Look { long: 3.55, wide: 1.72, high: 1.46, paint: LIME, accent: BLACK, overhang: 0.62, wheelbase: 2.45, wheel: 0.32, flare: 0.05, screen: [0.2, 0.42, 0.85, 0.97],
            style: Style { grille: Grille::Closed, head: HeadLamps::Slim, tail: TailLamps::Bar, stripes: Stripes::TwoTone, rims: Rims::Spokes(5), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1140.0, horsepower: 205.0, redline: 6400.0, pull: Pull::Low, front: 0.0, grip: 1.42, slip: 1.6, top: 205.0, ..HATCH_DRIVE }),
    car("thimble", "Thimble Turbo", Class::Hatchback,
        Look { long: 3.45, wide: 1.66, high: 1.36, paint: WHITE, accent: BLUE, overhang: 0.62, wheelbase: 2.35, flare: 0.06, tread: 0.11,
            style: Style { hood: Hood::Intake, stripes: Stripes::Sills, wing: Wing::Lip, rims: Rims::Spokes(6), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 870.0, horsepower: 188.0, redline: 6600.0, pull: Pull::Even, grip: 1.42, slip: 1.3, ..HATCH_DRIVE }),
    car("marten", "Marten S", Class::Hatchback,
        Look { long: 4.25, wide: 1.8, high: 1.4, paint: GREY, accent: ORANGE, wheel: 0.335, tread: 0.115, flare: 0.03, screen: [0.3, 0.45, 0.76, 0.95],
            style: Style { head: HeadLamps::Slim, hood: Hood::Vents, wing: Wing::Lip, rims: Rims::Spokes(5), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1280.0, horsepower: 280.0, grip: 1.49, downforce: 0.6, brakes: 15.2, stiff: 1.15, top: 245.0, ..HATCH_DRIVE }),
    car("zinnia", "Zinnia Quattuor", Class::Hatchback,
        Look { long: 4.2, wide: 1.79, paint: TEAL, accent: SILVER, wheel: 0.33, tread: 0.115, doors: &[-0.03, 0.8], screen: [0.28, 0.43, 0.86, 0.98],
            style: Style { head: HeadLamps::Twin, tail: TailLamps::Bar, wing: Wing::Rally, rims: Rims::Spokes(9), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1390.0, horsepower: 300.0, front: 0.5, grip: 1.47, downforce: 0.5, brakes: 15.0, top: 245.0, ..HATCH_DRIVE }),
    car("hornbill", "Hornbill R", Class::Hatchback,
        Look { long: 4.35, wide: 1.86, high: 1.4, paint: SKY, accent: RED, wheel: 0.34, tread: 0.12, flare: 0.05, screen: [0.29, 0.44, 0.78, 0.94],
            style: Style { hood: Hood::Intake, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(7), ..Style::PLAIN }, ..HATCH },
        Drive { mass: 1330.0, horsepower: 335.0, redline: 7400.0, pull: Pull::High, grip: 1.56, downforce: 1.1, brakes: 16.2, stiff: 1.3, travel: 0.2, top: 260.0, ..HATCH_DRIVE }),

    // Saloons: calm, with room for five.
    car("alder", "Alder", Class::Saloon, SALOON,
        Drive { mass: 1390.0, horsepower: 185.0, front: 1.0, grip: 1.36, slip: 1.0, top: 225.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    car("magistrate", "Magistrate", Class::Saloon,
        Look { long: 5.2, wide: 1.92, high: 1.48, wheelbase: 3.1, wheel: 0.35, paint: BLACK, accent: SILVER, doors: &[0.05, 0.98], nose: 0.82, cowl: 0.98, tail: 1.0, screen: [0.3, 0.41, 0.7, 0.82],
            style: Style { grille: Grille::Slots, tail: TailLamps::Bar, rims: Rims::Spokes(12), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1930.0, horsepower: 390.0, redline: 6000.0, pull: Pull::Low, grip: 1.42, stiff: 0.85, top: 255.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    car("beacon", "Beacon Taxi", Class::Saloon,
        Look { long: 4.75, high: 1.52, paint: YELLOW, accent: BLACK, nose: 0.82, cowl: 0.97, tail: 0.96, screen: [0.29, 0.39, 0.66, 0.76], roof: 0.74,
            style: Style { head: HeadLamps::Twin, chrome: true, grille: Grille::Chrome, rims: Rims::Steel, stripes: Stripes::Line, ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1620.0, horsepower: 205.0, redline: 5400.0, pull: Pull::Low, grip: 1.33, stiff: 0.8, brakes: 13.0, slip: 1.8, top: 205.0, ..SALOON_DRIVE }),
    car("corvel", "Corvel 2.5", Class::Saloon,
        Look { long: 4.45, wide: 1.72, high: 1.38, wheelbase: 2.6, paint: BLUE, accent: WHITE, wheel: 0.32, nose: 0.74, screen: [0.32, 0.43, 0.67, 0.78], roof: 0.72,
            style: Style { head: HeadLamps::Twin, wing: Wing::Lip, stripes: Stripes::Sills, rims: Rims::Spokes(10), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1210.0, horsepower: 238.0, redline: 7400.0, pull: Pull::High, grip: 1.44, brakes: 14.8, ..SALOON_DRIVE }),
    car("sandover", "Sandover Estate", Class::Saloon,
        Look { long: 4.8, high: 1.47, paint: MAROON, accent: CREAM, doors: &[0.05, 0.86], screen: [0.28, 0.4, 0.88, 0.97], tail: 1.0,
            style: Style { roof_rack: true, tail: TailLamps::Blocks, rims: Rims::Spokes(7), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1600.0, horsepower: 255.0, front: 0.4, grip: 1.4, slip: 1.0, top: 235.0, ..SALOON_DRIVE }),
    car("linden", "Linden", Class::Saloon,
        Look { long: 4.55, high: 1.46, paint: MINT, accent: GREY, wheelbase: 2.85, nose: 0.72, cowl: 0.96, tail: 1.04, screen: [0.23, 0.42, 0.7, 0.92],
            style: Style { head: HeadLamps::Slim, grille: Grille::Closed, tail: TailLamps::Bar, rims: Rims::Spokes(5), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1720.0, horsepower: 330.0, redline: 6200.0, pull: Pull::Low, front: 0.5, slip: 1.0, grip: 1.42, drag: 0.5, top: 230.0, ..SALOON_DRIVE }),
    car("whimbrel", "Whimbrel ST", Class::Saloon,
        Look { long: 4.6, wide: 1.84, high: 1.4, paint: ORANGE, accent: BLACK, wheel: 0.34, tread: 0.12, flare: 0.035,
            style: Style { hood: Hood::Vents, wing: Wing::Lip, tail: TailLamps::Round, rims: Rims::Spokes(6), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1520.0, horsepower: 340.0, redline: 7000.0, grip: 1.49, downforce: 0.5, brakes: 15.4, stiff: 1.15, top: 265.0, ..SALOON_DRIVE }),
    car("chancel", "Chancel", Class::Saloon,
        Look { long: 5.0, wide: 1.86, high: 1.46, paint: NAVY, accent: CREAM, wheelbase: 2.95, wheel: 0.34, nose: 0.86, cowl: 0.98, tail: 0.92, screen: [0.33, 0.43, 0.68, 0.79],
            style: Style { head: HeadLamps::Twin, grille: Grille::Slots, chrome: true, stripes: Stripes::TwoTone, rims: Rims::Steel, ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1790.0, horsepower: 300.0, redline: 5200.0, pull: Pull::Low, grip: 1.36, stiff: 0.75, brakes: 13.2, slip: 1.9, top: 225.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),
    car("nightjar", "Nightjar Evo", Class::Saloon,
        Look { long: 4.5, wide: 1.82, high: 1.42, wheelbase: 2.65, paint: WHITE, accent: RED, wheel: 0.335, tread: 0.12, flare: 0.05,
            style: Style { hood: Hood::Intake, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(6), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1410.0, horsepower: 350.0, redline: 7200.0, pull: Pull::Even, front: 0.45, slip: 1.0, grip: 1.54, downforce: 1.0, brakes: 15.9, stiff: 1.2, top: 255.0, voice: EngineVoice::FOUR, ..SALOON_DRIVE }),
    car("tarn", "Tarn V8", Class::Saloon,
        Look { long: 4.9, wide: 1.92, high: 1.41, wheelbase: 2.9, paint: GREY, accent: RED, wheel: 0.355, tread: 0.135, flare: 0.045, screen: [0.32, 0.44, 0.7, 0.86],
            style: Style { head: HeadLamps::Slim, hood: Hood::Vents, wing: Wing::Lip, tail: TailLamps::Bar, rims: Rims::Spokes(5), ..Style::PLAIN }, ..SALOON },
        Drive { mass: 1760.0, horsepower: 510.0, redline: 7000.0, grip: 1.54, downforce: 0.7, brakes: 16.2, stiff: 1.2, slip: 1.9, top: 290.0, voice: EngineVoice::EIGHT, ..SALOON_DRIVE }),

    // SUVs: tall and heavy, and at home where the road ends.
    car("boulder", "Boulder", Class::Suv, SUV, SUV_DRIVE),
    car("fellside", "Fellside", Class::Suv,
        Look { long: 4.0, wide: 1.72, high: 1.86, wheelbase: 2.4, overhang: 0.66, paint: OLIVE, accent: CREAM, nose: 1.02, cowl: 1.12, tail: 1.12, screen: [0.29, 0.34, 0.92, 0.97], roof: 0.86, doors: &[0.2],
            style: Style { head: HeadLamps::Round, spare: true, rims: Rims::Steel, side_steps: true, ..SUV.style }, ..SUV },
        Drive { mass: 1560.0, horsepower: 185.0, redline: 5200.0, grip: 1.3, travel: 0.36, stiff: 0.85, drag: 0.95, top: 180.0, voice: EngineVoice::FOUR, ..SUV_DRIVE }),
    car("moraine", "Moraine", Class::Suv,
        Look { long: 5.1, wide: 1.98, high: 1.88, wheelbase: 3.0, paint: BLACK, accent: SILVER, doors: &[0.05, 1.0],
            style: Style { grille: Grille::Chrome, side_steps: true, tail: TailLamps::Bar, roof_rack: false, ..SUV.style }, ..SUV },
        Drive { mass: 2380.0, horsepower: 400.0, redline: 5800.0, grip: 1.38, stiff: 0.9, top: 225.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("larch", "Larch", Class::Suv,
        Look { long: 4.3, wide: 1.82, high: 1.62, ride: 0.34, wheel: 0.35, nose: 0.9, cowl: 1.05, tail: 1.1, wheelbase: 2.65, paint: ORANGE, accent: GREY, screen: [0.25, 0.4, 0.84, 0.97],
            style: Style { head: HeadLamps::Slim, grille: Grille::Closed, rims: Rims::Spokes(5), ..SUV.style }, ..SUV },
        Drive { mass: 1490.0, horsepower: 215.0, redline: 6400.0, front: 0.6, grip: 1.4, travel: 0.25, drag: 0.7, top: 215.0, voice: EngineVoice::FOUR, ..SUV_DRIVE }),
    car("cairn", "Cairn", Class::Suv,
        Look { long: 3.7, wide: 1.68, high: 1.74, wheelbase: 2.3, overhang: 0.62, ride: 0.4, wheel: 0.36, paint: SKY, accent: WHITE, doors: &[0.18], nose: 0.96, cowl: 1.08, tail: 1.1, screen: [0.28, 0.36, 0.9, 0.97], roof: 0.82,
            style: Style { head: HeadLamps::Round, spare: true, stripes: Stripes::TwoTone, rims: Rims::Steel, roof_rack: false, ..SUV.style }, ..SUV },
        Drive { mass: 1180.0, horsepower: 140.0, redline: 6200.0, pull: Pull::Even, grip: 1.36, travel: 0.32, top: 175.0, voice: EngineVoice::FOUR, ..SUV_DRIVE }),
    car("packhorse", "Packhorse", Class::Suv,
        Look { long: 4.85, high: 1.96, wheelbase: 2.85, paint: SAND, accent: BROWN, wheel: 0.4, ride: 0.46, nose: 1.08, cowl: 1.22, tail: 1.22, roof: 0.84, screen: [0.25, 0.32, 0.93, 0.98],
            style: Style { head: HeadLamps::Twin, side_steps: true, mudflaps: true, rims: Rims::Steel, ..SUV.style }, ..SUV },
        Drive { mass: 2180.0, horsepower: 290.0, redline: 5000.0, grip: 1.34, travel: 0.37, stiff: 0.88, drag: 1.0, top: 185.0, ..SUV_DRIVE }),
    car("escarp", "Escarp Coupe", Class::Suv,
        Look { long: 4.75, wide: 1.96, high: 1.66, ride: 0.34, wheel: 0.38, tread: 0.14, nose: 0.94, cowl: 1.1, tail: 1.16, paint: RED, accent: BLACK, screen: [0.27, 0.41, 0.66, 0.94], flare: 0.05,
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, wing: Wing::Lip, roof_rack: false, rims: Rims::Spokes(5), ..SUV.style }, ..SUV },
        Drive { mass: 1980.0, horsepower: 450.0, redline: 6800.0, pull: Pull::Even, grip: 1.5, downforce: 0.6, brakes: 15.4, travel: 0.25, stiff: 1.2, drag: 0.74, top: 260.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("grizzle", "Grizzle", Class::Suv,
        Look { long: 4.5, wide: 2.02, high: 1.94, ride: 0.52, wheel: 0.44, tread: 0.155, flare: 0.07, wheelbase: 2.75, paint: GREY, accent: YELLOW, nose: 1.12, cowl: 1.24, tail: 1.24, screen: [0.3, 0.38, 0.88, 0.96], overhang: 0.76,
            style: Style { head: HeadLamps::Round, spare: true, side_steps: true, mudflaps: true, ..SUV.style }, ..SUV },
        Drive { mass: 2120.0, horsepower: 380.0, redline: 5600.0, grip: 1.42, travel: 0.4, stiff: 0.95, drag: 1.0, top: 200.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("outfell", "Outfell RS", Class::Suv,
        Look { long: 4.55, wide: 1.94, high: 1.6, ride: 0.3, wheel: 0.375, tread: 0.145, flare: 0.05, nose: 0.88, cowl: 1.04, tail: 1.1, paint: BLUE, accent: YELLOW, screen: [0.29, 0.42, 0.84, 0.97],
            style: Style { hood: Hood::Vents, wing: Wing::Rally, stripes: Stripes::Sills, roof_rack: false, head: HeadLamps::Slim, rims: Rims::Spokes(7), ..SUV.style }, ..SUV },
        Drive { mass: 1890.0, horsepower: 530.0, redline: 6800.0, pull: Pull::Even, grip: 1.56, downforce: 0.9, brakes: 16.4, travel: 0.22, stiff: 1.35, drag: 0.74, top: 275.0, voice: EngineVoice::EIGHT, ..SUV_DRIVE }),
    car("burr", "Burr", Class::Suv,
        Look { long: 3.6, wide: 1.66, high: 1.66, ride: 0.4, wheel: 0.37, wheelbase: 2.35, overhang: 0.52, paint: YELLOW, accent: BLACK, nose: 0.98, cowl: 1.06, tail: 1.0, screen: [0.34, 0.41, 0.6, 0.62], doors: &[0.3],
            style: Style { cabin: Cabin::Open, head: HeadLamps::Round, spare: true, mudflaps: true, rims: Rims::Spokes(6), roof_rack: false, ..SUV.style }, ..SUV },
        Drive { mass: 1240.0, horsepower: 210.0, redline: 5800.0, grip: 1.4, travel: 0.38, drag: 0.95, top: 180.0, ..SUV_DRIVE }),

    // Sports cars: low and quick, and nervous when the road is wet.
    car("swallowtail", "Swallowtail", Class::Sports, SPORTS, SPORTS_DRIVE),
    car("lancet", "Lancet", Class::Sports,
        Look { long: 3.8, wide: 1.7, high: 1.18, wheelbase: 2.3, overhang: 0.78, wheel: 0.305, tread: 0.105, nose: 0.6, cowl: 0.8, tail: 0.8, paint: GREEN, accent: YELLOW, screen: [0.36, 0.45, 0.6, 0.62], doors: &[0.42],
            style: Style { cabin: Cabin::Open, stripes: Stripes::Top, rims: Rims::Spokes(8), head: HeadLamps::Round, ..SPORTS.style }, ..SPORTS },
        Drive { mass: 780.0, horsepower: 178.0, redline: 7800.0, grip: 1.56, downforce: 0.4, brakes: 15.8, drag: 0.55, top: 225.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    car("cicada", "Cicada", Class::Sports,
        Look { long: 4.0, wide: 1.74, high: 1.23, paint: WHITE, accent: RED, wheel: 0.31, wheelbase: 2.35, tread: 0.11, nose: 0.62, cowl: 0.82, tail: 0.86, doors: &[0.42], screen: [0.35, 0.46, 0.6, 0.62],
            style: Style { cabin: Cabin::Open, tail: TailLamps::Round, stripes: Stripes::Line, rims: Rims::Spokes(7), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1040.0, horsepower: 190.0, redline: 7600.0, grip: 1.47, downforce: 0.3, brakes: 14.8, stiff: 1.05, top: 225.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    car("damsel", "Damsel", Class::Sports,
        Look { long: 4.4, wide: 1.8, high: 1.3, paint: SILVER, accent: MAROON, nose: 0.66, cowl: 0.86, tail: 0.84, screen: [0.42, 0.53, 0.7, 0.92],
            style: Style { grille: Grille::Slots, head: HeadLamps::Round, tail: TailLamps::Round, rims: Rims::Spokes(12), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1410.0, horsepower: 310.0, redline: 6800.0, pull: Pull::Low, grip: 1.47, downforce: 0.4, brakes: 15.0, slip: 1.8, stiff: 1.05, top: 260.0, ..SPORTS_DRIVE }),
    car("needle", "Needle", Class::Sports,
        Look { long: 4.5, wide: 1.94, high: 1.12, wheelbase: 2.62, paint: YELLOW, accent: BLACK, nose: 0.5, cowl: 0.74, tail: 0.88, screen: [0.24, 0.44, 0.58, 0.86], tread: 0.15, overhang: 1.0, wheel: 0.34, doors: &[0.35],
            style: Style { tail: TailLamps::Bar, hood: Hood::Vents, wing: Wing::Racing, stripes: Stripes::Sills, ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1450.0, horsepower: 520.0, redline: 7950.0, grip: 1.6, downforce: 1.4, brakes: 17.0, stiff: 1.4, top: 310.0, voice: EngineVoice::TWELVE, ..SPORTS_DRIVE }),
    car("quill", "Quill", Class::Sports,
        Look { long: 4.05, wide: 1.76, high: 1.29, paint: BLUE, accent: WHITE, nose: 0.66, cowl: 0.86, tail: 0.92, wheelbase: 2.42, tread: 0.12, screen: [0.32, 0.46, 0.72, 0.94],
            style: Style { grille: Grille::Bars, stripes: Stripes::Top, wing: Wing::Lip, rims: Rims::Spokes(6), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1210.0, horsepower: 235.0, redline: 7400.0, grip: 1.47, downforce: 0.4, brakes: 14.9, slip: 1.6, top: 240.0, voice: EngineVoice::FOUR, ..SPORTS_DRIVE }),
    car("vesper", "Vesper", Class::Sports,
        Look { long: 4.65, wide: 1.92, high: 1.29, wheelbase: 2.72, paint: PURPLE, accent: SILVER, nose: 0.68, cowl: 0.88, tail: 0.92, wheel: 0.35, tread: 0.135, screen: [0.36, 0.5, 0.68, 0.92],
            style: Style { grille: Grille::Bars, tail: TailLamps::Bar, rims: Rims::Spokes(10), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1690.0, horsepower: 540.0, redline: 7000.0, pull: Pull::Even, grip: 1.54, downforce: 0.7, brakes: 16.4, slip: 1.7, top: 305.0, voice: EngineVoice::EIGHT, ..SPORTS_DRIVE }),
    car("adderley", "Adderley", Class::Sports,
        Look { long: 4.1, wide: 1.88, high: 1.2, wheelbase: 2.35, paint: NAVY, accent: WHITE, nose: 0.68, cowl: 0.84, tail: 0.8, screen: [0.46, 0.53, 0.6, 0.62], wheel: 0.345, tread: 0.15, flare: 0.08, doors: &[0.62],
            style: Style { cabin: Cabin::Open, head: HeadLamps::Round, grille: Grille::Bars, hood: Hood::Intake, stripes: Stripes::Top, rims: Rims::Spokes(5), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1130.0, horsepower: 400.0, redline: 6500.0, pull: Pull::Low, grip: 1.52, downforce: 0.3, brakes: 14.8, slip: 2.3, stiff: 1.05, drag: 0.7, top: 265.0, voice: EngineVoice::EIGHT, ..SPORTS_DRIVE }),
    car("peregrine", "Peregrine", Class::Sports,
        Look { long: 4.45, wide: 1.9, high: 1.28, wheelbase: 2.46, overhang: 0.92, paint: ORANGE, accent: BLACK, nose: 0.66, cowl: 0.84, tail: 0.86, screen: [0.3, 0.45, 0.62, 0.92], tread: 0.145, flare: 0.07,
            style: Style { head: HeadLamps::Round, tail: TailLamps::Bar, wing: Wing::Lip, rims: Rims::Spokes(5), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1470.0, horsepower: 480.0, redline: 7800.0, front: 0.3, grip: 1.6, downforce: 1.0, brakes: 17.2, slip: 1.0, stiff: 1.35, top: 280.0, ..SPORTS_DRIVE }),
    car("flint", "Flint", Class::Sports,
        Look { long: 4.35, wide: 1.86, high: 1.34, paint: GREY, accent: LIME, nose: 0.7, cowl: 0.89, tail: 0.95, wheelbase: 2.55, screen: [0.32, 0.45, 0.68, 0.88], flare: 0.06,
            style: Style { grille: Grille::Bars, hood: Hood::Intake, wing: Wing::Racing, tail: TailLamps::Round, stripes: Stripes::Sills, rims: Rims::Spokes(6), ..SPORTS.style }, ..SPORTS },
        Drive { mass: 1540.0, horsepower: 430.0, redline: 7000.0, pull: Pull::Even, front: 0.4, grip: 1.55, downforce: 1.0, brakes: 16.2, slip: 1.0, top: 280.0, ..SPORTS_DRIVE }),

    // Racing cars: glued to the road, and lost without one.
    car("sprint", "Sprint Junior", Class::Racing,
        Look { paint: WHITE, accent: BLUE, ..SINGLE_SEATER },
        Drive { mass: 560.0, horsepower: 180.0, grip: 1.68, downforce: 1.2, brakes: 17.4, drag: 0.6, top: 230.0, ..SINGLE_DRIVE }),
    car("monocle", "Monocle", Class::Racing,
        Look { paint: RED, accent: WHITE, ..SINGLE_SEATER }, SINGLE_DRIVE),
    car("javelot", "Javelot", Class::Racing,
        Look { paint: NAVY, accent: YELLOW, wide: 1.86, tread: 0.18, wheel: 0.335, style: Style { stripes: Stripes::Sills, ..SINGLE_SEATER.style }, ..SINGLE_SEATER },
        Drive { mass: 720.0, horsepower: 510.0, redline: 7900.0, grip: 1.84, downforce: 3.0, brakes: 20.5, drag: 0.82, top: 295.0, voice: EngineVoice::SIX, ..SINGLE_DRIVE }),
    car("apex", "Apex One", Class::Racing,
        Look { paint: ORANGE, accent: BLACK, wide: 1.94, tread: 0.2, wheel: 0.345, wheelbase: 3.0, style: Style { stripes: Stripes::TwoTone, rims: Rims::Spokes(9), ..SINGLE_SEATER.style }, ..SINGLE_SEATER },
        Drive { mass: 740.0, horsepower: 620.0, redline: 7950.0, grip: 1.94, downforce: 4.0, brakes: 22.0, drag: 0.86, top: 320.0, voice: EngineVoice::TWELVE, ..SINGLE_DRIVE }),
    car("thistle", "Thistle Cup", Class::Racing,
        Look { long: 3.95, wide: 1.8, high: 1.36, wheelbase: 2.5, ride: 0.18, wheel: 0.32, nose: 0.68, cowl: 0.9, tail: 0.96, paint: YELLOW, accent: BLUE, screen: [0.29, 0.45, 0.83, 0.96], overhang: 0.76, roof: 0.7,
            style: Style { head: HeadLamps::Slanted, tail: TailLamps::Blocks, grille: Grille::Bars, number: Some(42), ..GRAND_TOURER.style }, ..GRAND_TOURER },
        Drive { mass: 970.0, horsepower: 260.0, redline: 7800.0, front: 1.0, slip: 1.0, grip: 1.62, downforce: 1.4, brakes: 16.8, top: 245.0, voice: EngineVoice::FOUR, ..RACING_DRIVE }),
    car("gale", "Gale GT", Class::Racing,
        Look { paint: SKY, accent: ORANGE, ..GRAND_TOURER }, RACING_DRIVE),
    car("falchion", "Falchion GT", Class::Racing,
        Look { long: 4.7, high: 1.23, wheelbase: 2.72, paint: WHITE, accent: GREEN, screen: [0.4, 0.53, 0.68, 0.88], nose: 0.66, cowl: 0.84,
            style: Style { grille: Grille::Bars, head: HeadLamps::Round, hood: Hood::Intake, number: Some(91), ..GRAND_TOURER.style }, ..GRAND_TOURER },
        Drive { mass: 1290.0, horsepower: 530.0, redline: 7000.0, pull: Pull::Even, slip: 1.7, top: 295.0, voice: EngineVoice::EIGHT, ..RACING_DRIVE }),
    car("torrent", "Torrent Saloon", Class::Racing,
        Look { long: 4.75, wide: 1.94, high: 1.34, wheelbase: 2.8, ride: 0.17, wheel: 0.345, nose: 0.7, cowl: 0.88, tail: 0.98, paint: RED, accent: YELLOW, screen: [0.31, 0.43, 0.68, 0.84], doors: &[0.12, 0.88], roof: 0.66,
            style: Style { grille: Grille::Bars, tail: TailLamps::Bar, number: Some(5), ..GRAND_TOURER.style }, ..GRAND_TOURER },
        Drive { mass: 1310.0, horsepower: 560.0, redline: 7600.0, slip: 1.6, grip: 1.68, downforce: 1.9, drag: 0.72, top: 290.0, voice: EngineVoice::EIGHT, ..RACING_DRIVE }),
    car("longtail", "Longtail", Class::Racing,
        Look { long: 4.95, wide: 2.0, high: 1.04, wheelbase: 2.8, overhang: 1.02, paint: BLUE, accent: ORANGE, nose: 0.5, cowl: 0.7, tail: 0.78, screen: [0.28, 0.42, 0.55, 0.8], tread: 0.17, doors: &[0.2], roof: 0.54,
            style: Style { tail: TailLamps::Bar, hood: Hood::Plain, number: Some(17), ..GRAND_TOURER.style }, ..GRAND_TOURER },
        Drive { mass: 940.0, horsepower: 640.0, redline: 7900.0, grip: 1.8, downforce: 3.2, brakes: 20.0, drag: 0.66, top: 330.0, voice: EngineVoice::TWELVE, ..RACING_DRIVE }),
    car("monsoon", "Monsoon", Class::Racing,
        Look { long: 4.2, wide: 1.92, high: 1.05, wheelbase: 2.55, paint: MAROON, accent: CREAM, nose: 0.56, cowl: 0.74, tail: 0.76, screen: [0.36, 0.43, 0.6, 0.62], tread: 0.16, doors: &[0.35],
            style: Style { cabin: Cabin::Open, head: HeadLamps::Round, hood: Hood::Plain, tail: TailLamps::Round, number: Some(33), ..GRAND_TOURER.style }, ..GRAND_TOURER },
        Drive { mass: 830.0, horsepower: 420.0, redline: 7900.0, grip: 1.7, downforce: 2.1, brakes: 18.2, top: 290.0, ..RACING_DRIVE }),

    // Rally specials: four driven wheels and long springs.
    car("ridgeback", "Ridgeback", Class::Rally,
        Look { paint: BLUE, accent: YELLOW, long: 4.35, wheelbase: 2.55, doors: &[0.05, 0.84], screen: [0.3, 0.42, 0.7, 0.84], tail: 0.99,
            style: Style { wing: Wing::Racing, number: Some(3), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1290.0, horsepower: 330.0, ..RALLY_DRIVE }),
    car("gravelhound", "Gravelhound", Class::Rally,
        Look { paint: RED, accent: WHITE, long: 3.85, wide: 1.84, wheelbase: 2.4, flare: 0.09, screen: [0.29, 0.45, 0.84, 0.96],
            style: Style { hood: Hood::Intake, number: Some(1), rims: Rims::Spokes(6), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1080.0, horsepower: 420.0, redline: 7800.0, pull: Pull::High, grip: 1.54, downforce: 1.5, slip: 1.3, top: 240.0, ..RALLY_DRIVE }),
    car("timberline", "Timberline", Class::Rally,
        Look { paint: GREEN, accent: YELLOW, long: 4.05, wide: 1.64, high: 1.4, wheel: 0.32, tread: 0.095, flare: 0.04, nose: 0.76, tail: 0.9, screen: [0.34, 0.44, 0.65, 0.78],
            style: Style { head: HeadLamps::Round, grille: Grille::Chrome, wing: Wing::None, hood: Hood::Plain, tail: TailLamps::Round, roof_scoop: false, number: Some(14), rims: Rims::Spokes(8), ..Style::RALLY }, ..RALLY },
        Drive { mass: 980.0, horsepower: 235.0, redline: 7800.0, pull: Pull::High, front: 0.0, slip: 1.9, grip: 1.45, downforce: 0.2, brakes: 14.0, top: 210.0, ..RALLY_DRIVE }),
    car("mudlark", "Mudlark", Class::Rally,
        Look { paint: YELLOW, accent: BLACK, long: 3.55, wide: 1.66, high: 1.42, wheelbase: 2.3, overhang: 0.64, wheel: 0.315, screen: [0.25, 0.42, 0.86, 0.97],
            style: Style { head: HeadLamps::Round, hood: Hood::Plain, number: Some(56), ..Style::RALLY }, ..RALLY },
        Drive { mass: 890.0, horsepower: 188.0, redline: 7800.0, pull: Pull::High, front: 1.0, grip: 1.47, downforce: 0.5, brakes: 14.8, top: 205.0, ..RALLY_DRIVE }),
    car("frostbite", "Frostbite", Class::Rally,
        Look { paint: SKY, accent: WHITE, long: 4.2, wide: 1.82, high: 1.44, wheelbase: 2.55, screen: [0.27, 0.43, 0.86, 0.97], doors: &[-0.02, 0.8],
            style: Style { head: HeadLamps::Slim, stripes: Stripes::TwoTone, number: Some(20), rims: Rims::Spokes(10), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1250.0, horsepower: 320.0, pull: Pull::Low, grip: 1.55, travel: 0.3, ..RALLY_DRIVE }),
    car("quatrain", "Quatrain S4", Class::Rally,
        Look { paint: WHITE, accent: ORANGE, long: 4.15, wide: 1.88, high: 1.34, wheelbase: 2.32, overhang: 0.9, flare: 0.1, tread: 0.13, nose: 0.74, screen: [0.36, 0.49, 0.76, 0.93],
            style: Style { hood: Hood::Intake, head: HeadLamps::Twin, wing: Wing::Racing, number: Some(4), rims: Rims::Spokes(5), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1110.0, horsepower: 490.0, redline: 7900.0, pull: Pull::High, slip: 1.5, grip: 1.56, downforce: 1.9, brakes: 16.2, top: 250.0, voice: EngineVoice::FIVE, ..RALLY_DRIVE }),
    car("sisu", "Sisu", Class::Rally,
        Look { paint: NAVY, accent: WHITE, long: 4.1, high: 1.4, tail: 0.88, screen: [0.33, 0.44, 0.64, 0.76], wide: 1.68, tread: 0.1,
            style: Style { head: HeadLamps::Twin, grille: Grille::Bars, wing: Wing::Lip, roof_scoop: false, tail: TailLamps::Round, number: Some(9), rims: Rims::Spokes(4), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1040.0, horsepower: 262.0, front: 0.0, slip: 1.8, grip: 1.47, downforce: 0.4, brakes: 14.4, top: 220.0, ..RALLY_DRIVE }),
    car("larkspur", "Larkspur WR", Class::Rally,
        Look { paint: PURPLE, accent: LIME, long: 4.1, wide: 1.88, high: 1.4, flare: 0.09, tread: 0.125, wheel: 0.335, screen: [0.29, 0.45, 0.82, 0.95],
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, lamp_pod: false, number: Some(11), rims: Rims::Spokes(7), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1190.0, horsepower: 400.0, pull: Pull::Low, grip: 1.61, downforce: 2.0, brakes: 17.0, stiff: 1.15, top: 235.0, ..RALLY_DRIVE }),
    car("ternary", "Ternary Raid", Class::Rally,
        Look { paint: SAND, accent: RED, long: 4.3, wide: 1.96, high: 1.72, wheelbase: 2.7, ride: 0.44, wheel: 0.4, tread: 0.14, nose: 0.98, cowl: 1.12, tail: 1.18, flare: 0.08, screen: [0.29, 0.42, 0.82, 0.95],
            style: Style { hood: Hood::Intake, spare: true, roof_rack: true, roof_scoop: false, wing: Wing::None, number: Some(60), rims: Rims::Spokes(6), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1720.0, horsepower: 400.0, redline: 6400.0, pull: Pull::Low, grip: 1.47, travel: 0.42, drag: 0.9, top: 215.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),
    car("pikebreaker", "Pikebreaker", Class::Rally,
        Look { paint: ORANGE, accent: BLUE, long: 4.4, wide: 1.98, high: 1.28, wheelbase: 2.5, overhang: 0.98, ride: 0.22, flare: 0.1, tread: 0.16, wheel: 0.34, nose: 0.66, cowl: 0.86, tail: 0.92, screen: [0.3, 0.45, 0.72, 0.9],
            style: Style { hood: Hood::Intake, wing: Wing::Racing, head: HeadLamps::Slim, tail: TailLamps::Round, lamp_pod: false, mudflaps: false, number: Some(82), rims: Rims::Spokes(5), ..Style::RALLY }, ..RALLY },
        Drive { mass: 1080.0, horsepower: 600.0, redline: 7800.0, pull: Pull::Even, grip: 1.68, downforce: 3.2, brakes: 18.4, stiff: 1.35, travel: 0.22, drag: 0.84, top: 260.0, voice: EngineVoice::SIX, ..RALLY_DRIVE }),

    // Pickups and buggies: an empty bed makes for a light tail.
    car("haywain", "Haywain", Class::Pickup, PICKUP, PICKUP_DRIVE),
    car("millhand", "Millhand", Class::Pickup,
        Look { long: 4.5, wide: 1.68, high: 1.56, ride: 0.32, wheel: 0.335, tread: 0.1, wheelbase: 2.7, nose: 0.88, cowl: 1.0, tail: 0.96, paint: CREAM, accent: BROWN, overhang: 0.76, doors: &[-0.02],
            style: Style { head: HeadLamps::Round, grille: Grille::Chrome, chrome: true, rims: Rims::Steel, ..PICKUP.style }, ..PICKUP },
        Drive { mass: 1190.0, horsepower: 150.0, redline: 5800.0, front: 0.0, slip: 1.9, grip: 1.31, travel: 0.28, top: 180.0, voice: EngineVoice::FOUR, ..PICKUP_DRIVE }),
    car("dustoff", "Dustoff", Class::Pickup,
        Look { long: 4.95, wide: 2.0, high: 1.8, ride: 0.5, wheel: 0.43, tread: 0.15, flare: 0.09, nose: 1.06, cowl: 1.2, tail: 1.18, paint: RED, accent: WHITE,
            style: Style { hood: Hood::Intake, roof_rack: true, mudflaps: true, stripes: Stripes::Sweep, number: Some(77), ..PICKUP.style }, ..PICKUP },
        Drive { mass: 1890.0, horsepower: 440.0, redline: 6200.0, grip: 1.44, travel: 0.44, drag: 0.98, top: 215.0, ..PICKUP_DRIVE }),
    car("ironbark", "Ironbark Crew", Class::Pickup,
        Look { long: 5.5, wide: 1.98, high: 1.86, wheelbase: 3.4, nose: 1.08, cowl: 1.2, tail: 1.14, wheel: 0.41, ride: 0.46, paint: BLACK, accent: SILVER, screen: [0.25, 0.33, 0.6, 0.64], doors: &[-0.18, 0.62],
            style: Style { grille: Grille::Slots, side_steps: true, ..PICKUP.style }, ..PICKUP },
        Drive { mass: 2320.0, horsepower: 420.0, redline: 5400.0, grip: 1.36, top: 205.0, ..PICKUP_DRIVE }),
    car("quarryman", "Quarryman", Class::Pickup,
        Look { long: 4.9, high: 1.84, nose: 1.1, cowl: 1.18, tail: 1.1, wheel: 0.4, ride: 0.48, paint: YELLOW, accent: BLACK, screen: [0.28, 0.33, 0.52, 0.55], roof: 0.84,
            style: Style { head: HeadLamps::Twin, grille: Grille::Slots, rims: Rims::Steel, mudflaps: true, side_steps: true, ..PICKUP.style }, ..PICKUP },
        Drive { mass: 2060.0, horsepower: 300.0, redline: 5000.0, grip: 1.33, travel: 0.36, drag: 1.0, top: 175.0, ..PICKUP_DRIVE }),
    car("outrigger", "Outrigger", Class::Pickup,
        Look { long: 5.0, wide: 1.94, high: 1.66, ride: 0.34, wheel: 0.375, tread: 0.14, flare: 0.05, nose: 0.92, cowl: 1.06, tail: 1.04, paint: TEAL, accent: ORANGE,
            style: Style { head: HeadLamps::Slim, hood: Hood::Vents, tail: TailLamps::Bar, stripes: Stripes::Sills, rims: Rims::Spokes(5), ..PICKUP.style }, ..PICKUP },
        Drive { mass: 1760.0, horsepower: 460.0, redline: 6200.0, front: 0.0, slip: 2.1, grip: 1.46, downforce: 0.4, brakes: 14.8, travel: 0.24, stiff: 1.1, drag: 0.8, top: 250.0, ..PICKUP_DRIVE }),
    car("steppe", "Steppe", Class::Pickup,
        Look { long: 5.2, wide: 1.86, high: 1.78, paint: OLIVE, accent: SAND, screen: [0.25, 0.34, 0.58, 0.62], doors: &[-0.14, 0.56],
            style: Style { roof_rack: true, side_steps: true, grille: Grille::Bars, stripes: Stripes::TwoTone, ..PICKUP.style }, ..PICKUP },
        Drive { mass: 1920.0, horsepower: 265.0, redline: 5400.0, grip: 1.37, travel: 0.34, top: 195.0, voice: EngineVoice::SIX, ..PICKUP_DRIVE }),
    car("dunehopper", "Dunehopper", Class::Pickup,
        Look { long: 3.6, wide: 1.8, high: 1.5, ride: 0.4, wheel: 0.38, tread: 0.15, wheelbase: 2.4, overhang: 0.6, nose: 0.72, cowl: 0.94, tail: 0.98, flare: 0.06, paint: LIME, accent: PURPLE, screen: [0.32, 0.43, 0.6, 0.62], doors: &[0.24],
            style: Style { cabin: Cabin::Open, head: HeadLamps::Round, grille: Grille::Closed, stripes: Stripes::Top, lamp_pod: true, number: Some(25), ..PICKUP.style }, ..PICKUP },
        Drive { mass: 760.0, horsepower: 178.0, redline: 6800.0, pull: Pull::Even, front: 0.0, slip: 1.9, grip: 1.42, travel: 0.42, drag: 0.8, top: 185.0, voice: EngineVoice::FOUR, ..PICKUP_DRIVE }),
    car("tumbleweed", "Tumbleweed", Class::Pickup,
        Look { long: 5.0, wide: 1.84, high: 1.62, ride: 0.33, wheel: 0.35, tread: 0.12, nose: 0.92, cowl: 1.04, tail: 0.98, paint: ORANGE, accent: CREAM, screen: [0.32, 0.4, 0.54, 0.57], doors: &[0.24],
            style: Style { head: HeadLamps::Twin, grille: Grille::Chrome, chrome: true, stripes: Stripes::TwoTone, rims: Rims::Spokes(5), ..PICKUP.style }, ..PICKUP },
        Drive { mass: 1610.0, horsepower: 325.0, redline: 5400.0, front: 0.0, slip: 2.2, grip: 1.35, travel: 0.27, top: 210.0, ..PICKUP_DRIVE }),
    car("trophy", "Trophy Bruiser", Class::Pickup,
        Look { long: 5.3, wide: 2.1, high: 1.88, ride: 0.56, wheel: 0.47, tread: 0.165, flare: 0.12, nose: 1.06, cowl: 1.24, tail: 1.26, wheelbase: 3.15, paint: WHITE, accent: PURPLE,
            style: Style { hood: Hood::Intake, head: HeadLamps::Slim, roof_rack: true, stripes: Stripes::Sweep, number: Some(99), spare: true, ..PICKUP.style }, ..PICKUP },
        Drive { mass: 2100.0, horsepower: 680.0, redline: 6800.0, pull: Pull::Even, front: 0.4, slip: 1.5, grip: 1.52, brakes: 15.2, travel: 0.5, drag: 1.02, top: 235.0, ..PICKUP_DRIVE }),

    // Muscle cars and classics: more engine than brakes.
    Car {
        id: "muscle", name: "Muscle car", class: Class::Muscle,
        make: Make::ByHand(BodyShape::muscle_coupe, CarSpec::muscle_coupe, EngineVoice::EIGHT),
    },
    car("thunderhead", "Thunderhead", Class::Muscle,
        Look { long: 5.1, wide: 1.94, wheelbase: 2.95, paint: PURPLE, accent: WHITE, screen: [0.37, 0.5, 0.66, 0.86], wheel: 0.35, tread: 0.14,
            style: Style { tail: TailLamps::Bar, head: HeadLamps::Twin, wing: Wing::Lip, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1720.0, horsepower: 500.0, redline: 6200.0, grip: 1.4, slip: 2.6, top: 255.0, ..MUSCLE_DRIVE }),
    car("copperline", "Copperline", Class::Muscle,
        Look { long: 4.6, paint: GREEN, accent: CREAM, wheelbase: 2.74, screen: [0.39, 0.51, 0.67, 0.92], tail: 0.86,
            style: Style { head: HeadLamps::Round, tail: TailLamps::Blocks, hood: Hood::Plain, chrome: true, grille: Grille::Bars, stripes: Stripes::Line, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1430.0, horsepower: 325.0, redline: 6000.0, grip: 1.36, slip: 2.1, top: 230.0, ..MUSCLE_DRIVE }),
    car("brawler", "Brawler", Class::Muscle,
        Look { long: 4.8, wide: 1.95, high: 1.38, paint: GREY, accent: YELLOW, nose: 0.86, cowl: 0.96, tail: 1.0, wheel: 0.36, tread: 0.145, flare: 0.05, screen: [0.36, 0.48, 0.68, 0.84],
            style: Style { head: HeadLamps::Slim, tail: TailLamps::Bar, wing: Wing::Lip, stripes: Stripes::Top, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1750.0, horsepower: 600.0, redline: 6400.0, pull: Pull::Even, grip: 1.5, downforce: 0.6, brakes: 15.4, stiff: 1.05, slip: 2.3, top: 280.0, ..MUSCLE_DRIVE }),
    car("sundown", "Sundown", Class::Muscle,
        Look { long: 5.3, wide: 1.98, high: 1.32, wheelbase: 3.05, paint: PINK, accent: WHITE, nose: 0.8, cowl: 0.92, tail: 0.96, screen: [0.36, 0.44, 0.6, 0.62], doors: &[0.35], tread: 0.105,
            style: Style { cabin: Cabin::Open, head: HeadLamps::Twin, tail: TailLamps::Round, grille: Grille::Chrome, chrome: true, hood: Hood::Plain, stripes: Stripes::TwoTone, rims: Rims::Steel, ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1910.0, horsepower: 340.0, redline: 5000.0, grip: 1.3, stiff: 0.7, slip: 2.0, brakes: 12.2, top: 215.0, ..MUSCLE_DRIVE }),
    car("marquise", "Marquise", Class::Muscle,
        Look { long: 4.7, wide: 1.7, high: 1.5, paint: MAROON, accent: CREAM, wheelbase: 2.85, nose: 0.88, cowl: 1.0, tail: 0.88, doors: &[0.12, 0.86], screen: [0.35, 0.43, 0.68, 0.78], wheel: 0.335,
            style: Style { grille: Grille::Slots, stripes: Stripes::TwoTone, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 1420.0, horsepower: 225.0, redline: 5600.0, pull: Pull::Low, stiff: 0.8, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    car("penny", "Penny Roadster", Class::Muscle,
        Look { long: 3.75, wide: 1.54, high: 1.22, wheelbase: 2.2, wheel: 0.3, nose: 0.68, cowl: 0.82, tail: 0.78, paint: RED, accent: CREAM, screen: [0.43, 0.49, 0.6, 0.62], doors: &[0.45], tread: 0.075,
            style: Style { cabin: Cabin::Open, grille: Grille::Slots, stripes: Stripes::Line, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 790.0, horsepower: 128.0, redline: 6200.0, grip: 1.33, top: 185.0, ..CLASSIC_DRIVE }),
    car("duchess", "Duchess", Class::Muscle,
        Look { long: 4.5, wide: 1.72, high: 1.24, wheelbase: 2.5, paint: SILVER, accent: MAROON, nose: 0.68, cowl: 0.85, tail: 0.78, screen: [0.44, 0.54, 0.68, 0.94], doors: &[0.58], wheel: 0.33, tread: 0.095,
            style: Style { grille: Grille::Bars, rims: Rims::Spokes(16), ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 1230.0, horsepower: 295.0, redline: 6400.0, grip: 1.38, brakes: 13.4, drag: 0.52, top: 250.0, voice: EngineVoice::SIX, ..CLASSIC_DRIVE }),
    car("cinder", "Cinder", Class::Muscle,
        Look { long: 4.4, paint: BLACK, accent: RED, wide: 1.82, high: 1.34, wheelbase: 2.65, wheel: 0.345, tread: 0.15, flare: 0.07, nose: 0.78, tail: 0.94, screen: [0.36, 0.5, 0.74, 0.95],
            style: Style { tail: TailLamps::Round, wing: Wing::Racing, stripes: Stripes::Sills, rims: Rims::Spokes(5), ..MUSCLE.style }, ..MUSCLE },
        Drive { mass: 1330.0, horsepower: 450.0, redline: 6800.0, pull: Pull::Even, grip: 1.45, downforce: 0.8, brakes: 14.2, slip: 2.4, stiff: 1.0, ..MUSCLE_DRIVE }),
    car("bluebell", "Bluebell", Class::Muscle,
        Look { long: 3.9, wide: 1.56, high: 1.46, wheelbase: 2.35, paint: SKY, accent: WHITE, nose: 0.74, cowl: 0.96, tail: 0.84, screen: [0.3, 0.41, 0.66, 0.88], roof: 0.76, tread: 0.075,
            style: Style { grille: Grille::Closed, stripes: Stripes::Line, ..CLASSIC.style }, ..CLASSIC },
        Drive { mass: 830.0, horsepower: 112.0, redline: 5600.0, grip: 1.32, top: 170.0, ..CLASSIC_DRIVE }),
];
