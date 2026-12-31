//! The measurements that a car's body is built from.

use glam::{Vec2, Vec3};

/// In the views from on and in a car, nothing closer to the eye than this is
/// drawn. More would cut into the car, and less would make far things flicker.
pub const NEAREST: f32 = 0.05;

use crate::blueprint::{Blueprint, Line, follow};
use crate::{lerp, smoothstep};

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
    pub rims: Rims,
    pub classic: bool,
    /// Its race number, on the cars that have one.
    pub number: Option<u8>,
}

/// Shape of a car. All cars are described by data like this.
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
    pub style: Style,
    /// What the body is drawn from.
    pub drawing: &'static Blueprint,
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
            style: Style {
                cabin: plan.cabin,
                rims: plan.rims,
                classic: plan.classic,
                number: plan.number.map(|number| number.0),
            },
            drawing: plan,
        }
    }

    /// Where each door on one side ends, along Z.
    pub(crate) fn door_ends(&self) -> Vec<f32> {
        let ends = self.drawing.doors[1..].iter();
        ends.map(|z| self.front + z).collect()
    }

    /// Moves a point of the body back from the ends, as far as the side view of
    /// the nose or tail and the rounded corners tell.
    pub(crate) fn round_off(&self, p: Vec3) -> Vec3 {
        let plan = self.drawing;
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
        let y = lerp(deck, edge, smoothstep(0.3, 0.64, across.abs()))
            + self.drawing.crown * (1.0 - across * across);
        Vec3::new(across * self.side(z, edge), y, z)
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
        let (x, y) = self.drawing.lamps;
        let at = self.round_off(Vec3::new(x, y, self.front)) - Vec3::Z * 0.05;
        [at.with_x(-x), at]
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
        let deck = self.deck(z) + follow(self.drawing.haunch, z - self.front);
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
        follow(self.drawing.deck, z - self.front)
    }

    /// The body and its windows as seen from the right, for drawings: metres
    /// ahead of the middle, and above the ground.
    pub fn side_view(&self) -> [Vec<Vec2>; 2] {
        if self.style.cabin != Cabin::Single {
            return self.drawing.side_view();
        }
        let tub = self.drawing.tub;
        let at = |along: f32, y: f32| Vec2::new(-self.front - along, y);
        let top = tub.iter().map(|&(along, _, _, high)| at(along, high));
        let bottom = tub.iter().rev().map(|&(along, _, low, _)| at(along, low));
        let seat = [(-0.12, 0.6), (0.0, 0.74), (0.3, 0.8), (0.36, 0.6)];
        let seat = seat.map(|(z, y)| Vec2::new(-z, y));
        [top.chain(bottom).collect(), seat.to_vec()]
    }

    /// Lower edge of the side, cut away around the wheels.
    pub(crate) fn skirt(&self, z: f32) -> f32 {
        let sill = match self.drawing.under {
            [] => self.sill,
            line => follow(line, z - self.front),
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
        if self.drawing.square { 5.0 } else { 2.0 }
    }

    /// A point on the edge of an arch, back and up from its middle. The angle
    /// goes from 0 at the front to a half turn.
    pub(crate) fn arch_at(&self, angle: f32) -> Vec2 {
        let bend = |share: f32| share.signum() * share.abs().powf(2.0 / self.arch_power());
        let (sin, cos) = angle.sin_cos();
        Vec2::new(-bend(cos), bend(sin.max(0.0))) * self.arch_radius
    }

    /// Half width of the body: its outline from above, less what the sides
    /// lean in at this height.
    pub(crate) fn side(&self, z: f32, y: f32) -> f32 {
        let (low, high) = (self.sill, self.shoulder(z));
        let up = ((y - low) / (high - low).max(0.05)).clamp(0.0, 1.0);
        follow(self.drawing.plan, z - self.front) - follow(self.drawing.section, up)
    }
}
