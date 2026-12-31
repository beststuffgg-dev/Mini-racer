//! What can be fitted to a car, what it costs and what it changes.

use crate::ground::KINDS;
use crate::vehicle::CarSpec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Engine,
    Gearbox,
    Differential,
    Tyres,
    Suspension,
    Brakes,
    Weight,
    Aero,
}

pub struct Part {
    pub name: &'static str,
    pub price: u32,
    /// What it is good for and what it costs in return.
    pub about: &'static str,
}

const fn part(name: &'static str, price: u32, about: &'static str) -> Part {
    Part { name, price, about }
}

/// Every slot's first part comes with the car.
const ENGINE: [Part; 4] = [
    part("Standard", 0, "As it left the factory."),
    part("Intake", 500, "Breathes better: a little more power."),
    part("Map", 1200, "More power at all revs, and more wheelspin."),
    part("Turbo", 2800, "Much more power, once it has spun up."),
];
const GEARBOX: [Part; 3] = [
    part("Standard", 0, "A bit of everything."),
    part(
        "Close",
        600,
        "Quick changes and close gears, lower top speed.",
    ),
    part("Long", 600, "Higher top speed, slower off the mark."),
];
const DIFFERENTIAL: [Part; 3] = [
    part("Standard", 0, "Turns in easily."),
    part(
        "Limited-slip",
        700,
        "Pulls harder out of corners, turns in a little less.",
    ),
    part(
        "Rally",
        1400,
        "Pulls hardest out of corners, turns in less.",
    ),
];
const TYRES: [Part; 7] = [
    part("Road", 0, "All right everywhere, best nowhere."),
    part("Sport", 700, "Grips tarmac better, loose ground worse."),
    part(
        "Slick",
        1300,
        "Best on dry tarmac. Poor in the wet and off it.",
    ),
    part("Gravel", 700, "Best on gravel and sand."),
    part("Mud", 700, "Best in mud and grass."),
    part("Winter", 700, "Best on snow, good on ice."),
    part("Studded", 1100, "Best on ice. Poor on tarmac."),
];
const SUSPENSION: [Part; 3] = [
    part("Standard", 0, "A bit of everything."),
    part("Stiff", 800, "Low and sharp on tarmac, nervous on bumps."),
    part(
        "Long travel",
        800,
        "Soaks up bumps and jumps, softer on tarmac.",
    ),
];
const BRAKES: [Part; 3] = [
    part("Standard", 0, "As it left the factory."),
    part("Sport", 400, "Stops sooner."),
    part("Racing", 1000, "Stops soonest."),
];
const WEIGHT: [Part; 4] = [
    part("Standard", 0, "Everything in place."),
    part("Light", 600, "No back seats. Damaged a little sooner."),
    part("Lighter", 1300, "Bare inside. Damaged sooner."),
    part("Lightest", 2300, "Thin panels. Damaged soonest."),
];
const AERO: [Part; 3] = [
    part("Standard", 0, "As it left the factory."),
    part(
        "Splitter",
        700,
        "More grip at speed, slightly lower top speed.",
    ),
    part("Wing", 1500, "Much more grip at speed, lower top speed."),
];

impl Slot {
    pub const COUNT: usize = 8;
    pub const ALL: [Slot; Slot::COUNT] = [
        Slot::Engine,
        Slot::Gearbox,
        Slot::Differential,
        Slot::Tyres,
        Slot::Suspension,
        Slot::Brakes,
        Slot::Weight,
        Slot::Aero,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Engine => "Engine",
            Slot::Gearbox => "Gearbox",
            Slot::Differential => "Differential",
            Slot::Tyres => "Tyres",
            Slot::Suspension => "Suspension",
            Slot::Brakes => "Brakes",
            Slot::Weight => "Weight",
            Slot::Aero => "Aero",
        }
    }

    pub fn parts(self) -> &'static [Part] {
        match self {
            Slot::Engine => &ENGINE,
            Slot::Gearbox => &GEARBOX,
            Slot::Differential => &DIFFERENTIAL,
            Slot::Tyres => &TYRES,
            Slot::Suspension => &SUSPENSION,
            Slot::Brakes => &BRAKES,
            Slot::Weight => &WEIGHT,
            Slot::Aero => &AERO,
        }
    }
}

/// Share of its usual grip that each kind of tyre has on dry and wet tarmac,
/// loose ground, soft ground, snow and ice.
const TREADS: [[f32; KINDS]; 7] = [
    [1.0; KINDS],
    [1.07, 1.05, 0.95, 0.92, 0.92, 0.92],
    [1.16, 0.88, 0.85, 0.78, 0.75, 0.75],
    [0.95, 0.97, 1.12, 1.04, 1.02, 0.97],
    [0.9, 0.95, 1.05, 1.16, 1.06, 0.95],
    [0.93, 1.0, 1.0, 1.02, 1.15, 1.1],
    [0.86, 0.9, 0.98, 1.0, 1.1, 1.28],
];

/// The part in each slot, as its place in the slot's list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fitted(pub [u8; Slot::COUNT]);

impl Fitted {
    pub fn get(&self, slot: Slot) -> usize {
        usize::from(self.0[slot as usize])
    }

    pub fn with(mut self, slot: Slot, part: usize) -> Fitted {
        self.0[slot as usize] = part as u8;
        self
    }

    /// The car with these parts on.
    pub fn apply(&self, mut spec: CarSpec) -> CarSpec {
        let level = |slot: Slot| self.get(slot);
        let power = [1.0, 1.06, 1.13, 1.06][level(Slot::Engine)];
        spec.torque.iter_mut().for_each(|torque| *torque *= power);
        if level(Slot::Engine) == 3 {
            spec.turbo = 0.24;
        }
        match level(Slot::Gearbox) {
            // First gear stays much as it is and the others move up to it.
            1 => {
                spec.shift_time *= 0.4;
                for (i, gear) in spec.gears.iter_mut().enumerate() {
                    *gear *= 1.04 + 0.03 * i as f32;
                }
            }
            2 => spec.final_drive *= 0.89,
            _ => {}
        }

        let diff = level(Slot::Differential);
        spec.bias = [0.0, 0.5, 1.0][diff];
        spec.diff_lock *= [1.0, 1.1, 1.2][diff];

        spec.tyres = TREADS[level(Slot::Tyres)];
        let (sealed, rough) = [(1.0, 1.0), (1.04, 0.96), (0.97, 1.04)][level(Slot::Suspension)];
        for (kind, hold) in spec.tyres.iter_mut().enumerate() {
            *hold *= if kind < 2 { sealed } else { rough };
        }
        let (stiff, reach) = [(1.0, 1.0), (1.3, 0.9), (0.9, 1.18)][level(Slot::Suspension)];
        spec.spring *= stiff;
        spec.damping *= stiff.sqrt();
        spec.anti_roll *= stiff * stiff;
        spec.travel *= reach;

        spec.brake_torque *= [1.0, 1.15, 1.32][level(Slot::Brakes)];
        let light = level(Slot::Weight);
        spec.mass *= [1.0, 0.95, 0.91, 0.87][light];
        spec.inertia *= [1.0, 0.95, 0.91, 0.87][light];
        spec.toughness *= [1.0, 0.9, 0.8, 0.68][light];
        let aero = level(Slot::Aero);
        spec.downforce += [0.0, 0.5, 1.1][aero];
        spec.drag += [0.0, 0.025, 0.07][aero];
        spec
    }
}
