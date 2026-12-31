//! The measurements that a car's body is built from.

use glam::{Vec2, Vec3};

/// In the views from on and in a car, nothing closer to the eye than this is
/// drawn. More would cut into the car, and less would make far things flicker.
pub const NEAREST: f32 = 0.05;

use crate::blueprint::{Blueprint, Line, follow};
use crate::{lerp, smoothstep};

/// Shape of a car. All cars are described by data like this.
/// What stands on the body, or is cut out of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cabin {
    Closed,
    /// With an open bed behind it.
    Pickup,
    /// No roof.
    Open,
    /// A narrow tub between wheels that stand free.
    Single,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadLamps {
    Slanted,
    Round,
    /// Two round ones on each side.
    Twin,
    Slim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailLamps {
    Blocks,
    /// From side to side.
    Bar,
    Round,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grille {
    Bars,
    Chrome,
    /// Upright bars.
    Slots,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wing {
    None,
    Lip,
    /// Over the rear window.
    Rally,
    /// High above the tail.
    Racing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hood {
    Plain,
    Vents,
    Intake,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stripes {
    None,
    /// A band that climbs along the sides, and two stripes on top.
    Sweep,
    /// Along the sills, and two on top.
    Sills,
    /// Only two on top.
    Top,
    /// The lower half in the second colour.
    TwoTone,
    /// A narrow line along the sides.
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rims {
    /// How many spokes.
    Spokes(u8),
    /// Pressed steel with a bright cap.
    Steel,
}

/// Everything about a car's looks that is not a measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub cabin: Cabin,
    pub head: HeadLamps,
    pub tail: TailLamps,
    pub grille: Grille,
    pub wing: Wing,
    pub hood: Hood,
    pub stripes: Stripes,
    pub rims: Rims,
    /// Slim bright bumpers instead of painted ones.
    pub chrome: bool,
    pub lamp_pod: bool,
    pub mudflaps: bool,
    pub roof_scoop: bool,
    /// Rails and lamps on the roof.
    pub roof_rack: bool,
    pub side_steps: bool,
    /// A spare wheel on the tail.
    pub spare: bool,
    pub number: Option<u8>,
}

impl Style {
    pub const PLAIN: Style = Style {
        cabin: Cabin::Closed,
        head: HeadLamps::Slanted,
        tail: TailLamps::Blocks,
        grille: Grille::Bars,
        wing: Wing::None,
        hood: Hood::Plain,
        stripes: Stripes::Line,
        rims: Rims::Spokes(8),
        chrome: false,
        lamp_pod: false,
        mudflaps: false,
        roof_scoop: false,
        roof_rack: false,
        side_steps: false,
        spare: false,
        number: None,
    };
    pub const RALLY: Style = Style {
        wing: Wing::Rally,
        hood: Hood::Vents,
        stripes: Stripes::Sweep,
        lamp_pod: true,
        mudflaps: true,
        roof_scoop: true,
        number: Some(27),
        ..Style::PLAIN
    };
}

#[derive(Clone, Debug)]
pub struct BodyShape {
    pub half_width: f32,
    /// Front and rear end, along Z (front is negative).
    pub front: f32,
    pub rear: f32,
    pub front_axle: f32,
    pub rear_axle: f32,
    pub half_track: f32,
    pub wheel_radius: f32,
    pub arch_radius: f32,
    /// How far the arches stick out from the sides.
    pub flare: f32,
    pub sill: f32,
    /// Height of the bonnet at its front edge and at the windscreen.
    pub nose_height: f32,
    pub cowl_height: f32,
    pub tail_height: f32,
    pub roof_height: f32,
    /// Where the windscreen, roof and rear window start and end, along Z.
    pub screen_base: f32,
    pub roof_front: f32,
    pub roof_rear: f32,
    pub window_rear: f32,
    pub roof_half_width: f32,
    pub paint: [f32; 3],
    pub accent: [f32; 3],
    /// Half the width of a tyre.
    pub tread: f32,
    /// Where each door on one side ends, along Z.
    pub doors: &'static [f32],
    pub style: Style,
    /// What the body is drawn from, if not only from the figures above.
    pub drawing: Option<&'static Blueprint>,
}

impl BodyShape {
    pub(crate) fn drawn(plan: &'static Blueprint) -> Self {
        // The middle between the axles is the origin.
        let front = -(plan.axles[0] + plan.axles[1]) / 2.0;
        let half_width = plan.wide / 2.0;
        let [radius, width] = plan.wheel;
        let roof = |end: Option<&(f32, f32)>| end.map_or(plan.high, |p| p.0 + front);
        Self {
            half_width,
            front,
            rear: front + plan.long,
            front_axle: front + plan.axles[0],
            rear_axle: front + plan.axles[1],
            half_track: half_width - plan.tuck - width / 2.0,
            wheel_radius: radius,
            arch_radius: plan.arch,
            flare: plan.flare[0].max(plan.flare[1]),
            sill: plan.ride,
            nose_height: follow(plan.deck, 0.0),
            cowl_height: follow(plan.deck, plan.screens[0]),
            tail_height: follow(plan.deck, plan.long),
            roof_height: plan.high,
            screen_base: front + plan.screens[0],
            roof_front: roof(plan.roof.first()),
            roof_rear: roof(plan.roof.last()),
            window_rear: front + plan.screens[1],
            roof_half_width: follow(plan.roof_plan, plan.screens[0]),
            paint: plan.paint,
            accent: plan.accent,
            tread: width / 2.0,
            doors: &[],
            style: Style {
                cabin: plan.cabin,
                rims: plan.rims,
                chrome: plan.classic,
                number: plan.number.map(|number| number.0),
                stripes: Stripes::None,
                ..Style::PLAIN
            },
            drawing: Some(plan),
        }
    }

    /// Where each door on one side ends, along Z.
    pub(crate) fn door_ends(&self) -> Vec<f32> {
        match self.drawing {
            Some(plan) => plan.doors[1..].iter().map(|z| self.front + z).collect(),
            None => self.doors.to_vec(),
        }
    }

    /// Moves a point of the body back from the ends, as far as the side view of
    /// the nose or tail and the rounded corners tell.
    pub(crate) fn round_off(&self, p: Vec3) -> Vec3 {
        let Some(plan) = self.drawing else {
            return p;
        };
        let across = (p.x.abs() / self.side(p.z, p.y).max(0.05)).min(1.0);
        let ends = [
            (
                self.front,
                self.front_axle - plan.arch,
                plan.nose,
                plan.corners[0],
            ),
            (
                self.rear,
                self.rear_axle + plan.arch,
                plan.tail,
                plan.corners[1],
            ),
        ];
        let mut z = p.z;
        for (end, last, line, corner) in ends {
            let room = (last - end).abs().max(0.05);
            let share = 1.0 - (p.z - end) / (last - end);
            if (0.0..=1.0).contains(&share) || (p.z - end) * (last - end) < 0.0 {
                let back = follow(line, p.y) + corner * across.powi(3);
                z += back.clamp(-0.3, room * 0.92) * share.min(1.0) * (last - end).signum();
            }
        }
        p.with_z(z)
    }

    /// The bonnet or the lid of the boot, from the middle (0) to its edges (-1
    /// and 1).
    pub(crate) fn lid_at(&self, z: f32, across: f32) -> Vec3 {
        let (deck, edge) = (self.deck(z), self.shoulder(z));
        let crown = self.drawing.map_or(0.035, |plan| plan.crown);
        // With creases beside the raised middle on the plainer cars.
        let crease = if self.drawing.is_some() { 0.0 } else { 0.018 };
        let y = lerp(deck, edge, smoothstep(0.3, 0.64, across.abs()))
            + crown * (1.0 - across * across)
            + crease * smoothstep(0.62, 0.45, across.abs());
        Vec3::new(across * self.side(z, edge), y, z)
    }

    pub fn rally_hatch() -> Self {
        Self {
            half_width: 0.86,
            front: -2.02,
            rear: 1.98,
            front_axle: -1.24,
            rear_axle: 1.3,
            half_track: 0.79,
            wheel_radius: 0.325,
            arch_radius: 0.42,
            flare: 0.07,
            sill: 0.27,
            nose_height: 0.74,
            cowl_height: 0.95,
            tail_height: 1.0,
            roof_height: 1.42,
            screen_base: -0.78,
            roof_front: -0.12,
            roof_rear: 1.22,
            window_rear: 1.78,
            roof_half_width: 0.58,
            paint: [0.93, 0.93, 0.9],
            accent: [0.86, 0.2, 0.1],
            tread: 0.115,
            doors: &[0.42],
            style: Style::RALLY,
            drawing: None,
        }
    }

    /// Where the view over the bonnet looks from: the foot of the windscreen,
    /// or the driver's helmet where there is none.
    pub fn bonnet_view(&self) -> Vec3 {
        if self.style.cabin == Cabin::Single {
            Vec3::new(0.0, self.roof_height + 0.01, self.roof_front)
        } else {
            Vec3::new(0.0, self.cowl_height + 0.32, self.screen_base)
        }
    }

    /// Where the headlamps are.
    pub fn lamps(&self) -> [Vec3; 2] {
        if let Some(plan) = self.drawing {
            let (x, y) = plan.lamps;
            let at = self.round_off(Vec3::new(x, y, self.front)) - Vec3::Z * 0.05;
            return [at.with_x(-x), at];
        }
        [-1.0, 1.0].map(|side| {
            Vec3::new(
                side * (self.half_width - 0.26),
                self.nose_height - 0.02,
                self.front + 0.07,
            )
        })
    }

    /// A height on the front end, given as it is on the first car, whose nose
    /// is 0.74 m high.
    pub(crate) fn on_nose(&self, y: f32) -> f32 {
        self.sill + (y - 0.27) * (self.nose_height - self.sill) / 0.47
    }

    /// The same for the rear end, which is 1 m high there.
    pub(crate) fn on_tail(&self, y: f32) -> f32 {
        self.sill + (y - 0.27) * (self.tail_height - self.sill) / 0.73
    }

    /// A distance from the middle, given as it is on the first car.
    pub(crate) fn across(&self, x: f32) -> f32 {
        x * self.half_width / 0.86
    }

    /// Long bonnet, short tail, low roof.
    pub fn muscle_coupe() -> Self {
        Self {
            half_width: 0.91,
            front: -2.21,
            rear: 2.35,
            front_axle: -1.32,
            rear_axle: 1.46,
            half_track: 0.8,
            wheel_radius: 0.34,
            arch_radius: 0.42,
            flare: 0.035,
            sill: 0.26,
            nose_height: 0.78,
            cowl_height: 0.9,
            tail_height: 0.89,
            roof_height: 1.37,
            screen_base: -0.37,
            roof_front: 0.27,
            roof_rear: 1.12,
            window_rear: 1.8,
            roof_half_width: 0.6,
            paint: [0.8, 0.33, 0.05],
            accent: [0.045, 0.04, 0.04],
            tread: 0.115,
            doors: &[0.42],
            style: Style {
                hood: Hood::Intake,
                stripes: Stripes::Sills,
                ..Style::PLAIN
            },
            drawing: None,
        }
    }

    /// Adds the places where the lines bend, and sorts all of them. Only those
    /// between the first and the last count.
    pub(crate) fn add_knots(&self, places: &mut Vec<f32>, lines: &[Line]) {
        let (first, last) = (places[0], places[places.len() - 1]);
        let knots = lines.iter().flat_map(|line| line.iter());
        let knots = knots.map(|(along, _)| self.front + along);
        let knots: Vec<f32> = knots.filter(|z| *z > first && *z < last).collect();
        // The even steps make way for a bend close to them.
        places.retain(|z| {
            *z == first || *z == last || knots.iter().all(|knot| (z - knot).abs() > 0.05)
        });
        places.extend(knots);
        places.sort_by(f32::total_cmp);
        places.dedup_by(|a, b| (*a - *b).abs() < 0.004);
    }

    /// Height of the sides' top edge. On low cars it rises over the wheels.
    pub(crate) fn shoulder(&self, z: f32) -> f32 {
        let rise = |plan: &Blueprint| follow(plan.haunch, z - self.front);
        let deck = self.deck(z) + self.drawing.map_or(0.0, rise);
        [self.front_axle, self.rear_axle]
            .into_iter()
            .map(|axle| {
                let over = self.wheel_radius + 0.055 + self.arch_radius;
                let near = smoothstep(1.55, 0.5, (z - axle).abs() / self.arch_radius);
                deck + (over - deck).max(0.0) * near
            })
            .fold(deck, f32::max)
    }

    /// Height of the bonnet, the foot of the windows and the tail.
    pub(crate) fn deck(&self, z: f32) -> f32 {
        if let Some(plan) = self.drawing {
            return follow(plan.deck, z - self.front);
        }
        if z < self.screen_base {
            let t = (z - self.front) / (self.screen_base - self.front);
            lerp(
                self.nose_height,
                self.cowl_height,
                t.clamp(0.0, 1.0).powf(0.75),
            )
        } else {
            let t = (z - self.screen_base) / (self.rear - self.screen_base);
            lerp(self.cowl_height, self.tail_height, t)
        }
    }

    /// The body and its windows as seen from the right, for drawings: metres
    /// ahead of the middle, and above the ground.
    pub fn side_view(&self) -> [Vec<Vec2>; 2] {
        if let Some(plan) = self.drawing
            && self.style.cabin != Cabin::Single
        {
            return plan.side_view();
        }
        let steps = |from: f32, to: f32| (0..=6).map(move |i| lerp(from, to, i as f32 / 6.0));
        let top = |z: f32| Vec2::new(-z, self.deck(z));
        if self.style.cabin == Cabin::Single {
            let tub = TUB.map(|(z, _, _, high)| Vec2::new(-z, high));
            let mut body: Vec<Vec2> = tub.to_vec();
            body.extend(TUB.iter().rev().map(|(z, _, low, _)| Vec2::new(-z, *low)));
            let seat = [(-0.12, 0.6), (0.0, 0.74), (0.3, 0.8), (0.36, 0.6)];
            return [body, seat.map(|(x, y)| Vec2::new(-x, y)).to_vec()];
        }
        let mut body: Vec<Vec2> = vec![
            Vec2::new(-self.front, self.sill),
            Vec2::new(-self.front - 0.04, self.nose_height - 0.1),
        ];
        body.extend(steps(self.front + 0.12, self.screen_base).map(top));
        if self.style.cabin == Cabin::Open {
            let brow = Vec2::new(-self.roof_front, self.roof_height);
            body.extend([brow, brow - Vec2::X * 0.06, top(self.screen_base + 0.3)]);
            body.extend(steps(self.screen_base + 0.35, self.rear - 0.04).map(top));
            body.push(Vec2::new(-self.rear, self.sill + 0.12));
            let glass = vec![
                top(self.screen_base + 0.12) + Vec2::Y * 0.02,
                brow - Vec2::new(0.03, 0.05),
                top(self.screen_base + 0.24) + Vec2::Y * 0.02,
            ];
            return [body, glass];
        }
        body.extend([
            Vec2::new(-self.roof_front, self.roof_height - 0.02),
            Vec2::new(
                -lerp(self.roof_front, self.roof_rear, 0.4),
                self.roof_height,
            ),
            Vec2::new(-self.roof_rear, self.roof_height - 0.04),
        ]);
        body.extend(steps(self.window_rear, self.rear - 0.04).map(top));
        body.push(Vec2::new(-self.rear, self.sill + 0.12));
        let glass = self.roof_height - 0.1;
        let windows = vec![
            top(self.screen_base + 0.14) + Vec2::Y * 0.02,
            Vec2::new(-self.roof_front - 0.03, glass),
            Vec2::new(-self.roof_rear + 0.04, glass - 0.02),
            top(self.window_rear - 0.2) + Vec2::Y * 0.02,
        ];
        [body, windows]
    }

    /// Lower edge of the side, cut away around the wheels.
    pub(crate) fn skirt(&self, z: f32) -> f32 {
        let sill = match self.drawing {
            Some(plan) if !plan.under.is_empty() => follow(plan.under, z - self.front),
            _ => self.sill,
        };
        let power = self.arch_power();
        [self.front_axle, self.rear_axle]
            .into_iter()
            .map(|axle| {
                let d = (z - axle) / self.arch_radius;
                if d.abs() < 1.0 {
                    let up = (1.0 - d.abs().powf(power)).powf(1.0 / power);
                    self.wheel_radius + 0.02 + self.arch_radius * up
                } else {
                    sill
                }
            })
            .fold(sill, f32::max)
    }

    /// An arch is a circle at 2, and nearly square at 5.
    fn arch_power(&self) -> f32 {
        match self.drawing {
            Some(plan) if plan.square => 5.0,
            _ => 2.0,
        }
    }

    /// A point on the edge of an arch, back and up from its middle. The angle
    /// goes from 0 at the front to a half turn.
    pub(crate) fn arch_at(&self, angle: f32) -> Vec2 {
        let bend = |share: f32| share.signum() * share.abs().powf(2.0 / self.arch_power());
        let (sin, cos) = angle.sin_cos();
        Vec2::new(-bend(cos), bend(sin.max(0.0))) * self.arch_radius
    }

    /// Half width of the body: narrower at the ends, pinched towards the
    /// bottom and the window line, and swollen over the wheels.
    pub(crate) fn side(&self, z: f32, y: f32) -> f32 {
        if let Some(plan) = self.drawing {
            let (low, high) = (self.sill, self.shoulder(z));
            let up = ((y - low) / (high - low).max(0.05)).clamp(0.0, 1.0);
            return follow(plan.plan, z - self.front) - follow(plan.section, up);
        }
        let plan = 1.0
            - 0.13 * smoothstep(self.front_axle, self.front, z).powi(2)
            - 0.08 * smoothstep(self.rear_axle, self.rear, z).powi(2);
        let shoulder = self.shoulder(z);
        let belt = self.sill + (shoulder - self.sill) * 0.62;
        let tuck = if y > belt {
            0.075 * ((y - belt) / (shoulder - belt).max(0.01)).powi(2)
        } else {
            0.05 * ((belt - y) / (belt - self.sill)).powi(2)
        };
        let swell: f32 = [self.front_axle, self.rear_axle]
            .into_iter()
            .map(|axle| {
                let away = Vec2::new(z - axle, (y - self.wheel_radius) * 0.95).length();
                smoothstep(self.arch_radius + 0.17, self.arch_radius + 0.06, away)
            })
            .fold(0.0, f32::max);
        self.half_width * plan - tuck + self.flare * swell
    }
}

/// Cross-sections of a single-seater's tub from nose to tail: place along Z,
/// half width, and lower and upper edge.
pub(crate) const TUB: [(f32, f32, f32, f32); 10] = [
    (-2.3, 0.06, 0.2, 0.29),
    (-1.9, 0.12, 0.17, 0.4),
    (-1.3, 0.2, 0.15, 0.52),
    (-0.6, 0.29, 0.13, 0.62),
    (-0.1, 0.34, 0.12, 0.64),
    (0.42, 0.34, 0.12, 0.68),
    (0.5, 0.24, 0.12, 0.98),
    (0.9, 0.22, 0.13, 0.86),
    (1.5, 0.16, 0.18, 0.6),
    (2.0, 0.1, 0.24, 0.42),
];
