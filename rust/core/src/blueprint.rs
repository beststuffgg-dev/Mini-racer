//! The drawing that a car is built from: its outlines, its windows and all that
//! is fitted to it.
//!
//! Everything is in metres. Places along the car count back from the tip of its
//! nose, heights from the ground, and widths from its middle.

use glam::Vec2;

use crate::car_model::Part;
use crate::car_shape::{Cabin, Rims};

/// Points joined by straight lines, from front to back or from low to high.
/// Beyond its ends a line goes on level.
pub type Line = &'static [(f32, f32)];

/// Where a line is at `at`. An empty one is at 0.
pub fn follow(line: Line, at: f32) -> f32 {
    let Some(&(first, start)) = line.first() else {
        return 0.0;
    };
    if at <= first {
        return start;
    }
    for pair in line.windows(2) {
        let [(from, low), (to, high)] = [pair[0], pair[1]];
        if at <= to {
            return low + (high - low) * (at - from) / (to - from).max(1e-4);
        }
    }
    line[line.len() - 1].1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    /// The colour of the car.
    Paint,
    /// Its second colour.
    Accent,
    Black,
    /// Bright metal.
    Chrome,
    /// Glass over a lit headlamp or tail lamp. Only these shine.
    HeadLamp,
    TailLamp,
    Glass,
    /// Anything else, such as an orange indicator.
    Plain([f32; 3]),
}

/// The side that something is seen from. It is laid on the body there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Points are (from the middle, height).
    Front,
    Rear,
    /// Points are (along, height). It goes on both sides of the car.
    Side,
    /// Points are (from the middle, along).
    Top,
}

/// Something fitted to the body. What lies wholly beside the middle, with all
/// its places from the middle above 0, is fitted on both sides.
#[derive(Clone, Copy, Debug)]
pub enum Detail {
    /// A flat piece that follows the body, standing out by `raise`.
    Plate {
        view: View,
        outline: Line,
        raise: f32,
        finish: Finish,
    },
    /// A round pane or lamp that follows the body, with a rim around it.
    Round {
        view: View,
        at: (f32, f32),
        radius: f32,
        raise: f32,
        /// 0 if it faces straight ahead, 1 if it lies flat on a sloping body.
        turned: f32,
        finish: Finish,
        rim: Finish,
    },
    /// A side view stretched across the car from one width to another. For
    /// spoilers, scoops, bumpers, wings, steps and racks.
    Slab {
        /// Points are (along, height).
        outline: Line,
        across: (f32, f32),
        finish: Finish,
    },
    /// A band wrapped round an end of the car.
    Bumper {
        /// `Front` or `Rear`.
        view: View,
        /// How far it stands out at each height, from low to high.
        profile: Line,
        /// How far it reaches along the sides.
        wrap: f32,
        finish: Finish,
    },
    /// Places are [from the middle, height, along], and so are sizes.
    Block {
        at: [f32; 3],
        size: [f32; 3],
        /// Radians that its front end is tipped down.
        tip: f32,
        finish: Finish,
    },
    /// Printed film over a window: a flat piece with its corners in order round
    /// the edge. It cannot be seen from inside.
    Film {
        corners: [[f32; 3]; 4],
        finish: Finish,
    },
    Tube {
        path: &'static [[f32; 3]],
        radius: f32,
        finish: Finish,
    },
    /// A closed cylinder between two places.
    Drum {
        from: [f32; 3],
        to: [f32; 3],
        radius: f32,
        finish: Finish,
    },
    /// The same thing so many times, each moved on by a step. For plates and
    /// round panes a step is (across the view, up the view, 0), and for the
    /// others it is a place.
    Row {
        count: u8,
        step: [f32; 3],
        of: &'static Detail,
    },
}

/// A shape painted on the body, without any thickness.
#[derive(Clone, Copy, Debug)]
pub struct Decal {
    /// `Side`, or `Top`.
    pub view: View,
    pub outline: Line,
    pub colour: [f32; 3],
}

/// The housing of the rev counter and the speedometer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cowl {
    /// A low curved one over both.
    Arch,
    /// A wide box with square corners.
    Box,
    /// A round housing for each.
    Twin,
    /// One long curve over them and the small dials beside them.
    Wide,
    /// None: the dials sit in the dashboard itself.
    Flush,
    /// The dials are in the middle of the car.
    Central,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seats {
    /// With headrests.
    High,
    /// Low backs without headrests.
    Low,
    /// One from door to door, without headrests.
    Bench,
    /// Hard racing shells.
    Shell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lever {
    Short,
    /// Long and thin, from the floor.
    Long,
    /// Behind the wheel.
    Column,
    /// A stout one of an automatic.
    Automatic,
    None,
}

/// A steering wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Helm {
    pub radius: f32,
    /// How thick the rim is.
    pub thick: f32,
    pub rim: [f32; 3],
    /// Where the spokes are, in degrees to the left from straight up.
    pub spokes: &'static [f32],
    /// How wide they are. Thin ones are bright metal.
    pub spoke: f32,
    /// Half the width of the pad in the middle.
    pub hub: f32,
    /// A square pad rather than a round one.
    pub square: bool,
}

/// Something let into the face of the dashboard. A place is how far to the
/// right of the car's middle it is (the driver sits on the left, at about
/// -0.36), and how far below the top of the dashboard. Faces go from about 0.09
/// to 0.24 down; below that the console leans away.
#[derive(Clone, Copy, Debug)]
pub enum Inlay {
    /// Slatted air vent, by width and height.
    Vent((f32, f32), (f32, f32)),
    RoundVent((f32, f32), f32),
    /// A small dial with a needle, by its radius.
    Dial((f32, f32), f32),
    /// A lit display.
    Screen((f32, f32), (f32, f32), [f32; 3]),
    /// A flat plate: a wooden panel, a glovebox lid, a radio.
    Plate((f32, f32), (f32, f32), [f32; 3]),
    /// Rows of knobs or switches: how many, and how far apart.
    Knobs((f32, f32), u8, f32),
    /// A handle for the passenger, by its width.
    Grip((f32, f32), f32),
}

/// What the inside is modelled on.
#[derive(Clone, Copy, Debug)]
pub struct Inside {
    pub cowl: Cowl,
    /// Radius of the two main dials, and how far apart their middles are.
    pub dials: (f32, f32),
    pub helm: Helm,
    pub seats: Seats,
    pub lever: Lever,
    /// Dashboard, pillars and door tops.
    pub dash: [f32; 3],
    /// The band across the face of the dashboard: paint, wood or plastic.
    pub band: [f32; 3],
    /// Roof and visors.
    pub lining: [f32; 3],
    pub seat: [f32; 3],
    pub leather: bool,
    /// Belts, piping, gear knob, and the cage of a racing car.
    pub bright: [f32; 3],
    /// A thin dashboard with an open shelf below it, as in small old cars.
    pub thin: bool,
    /// The block between the seats, with its height over the floor. 0 is none.
    pub tunnel: f32,
    pub inlays: &'static [Inlay],
}

impl Inside {
    pub const PLAIN: Inside = Inside {
        cowl: Cowl::Arch,
        dials: (0.056, 0.14),
        helm: Helm {
            radius: 0.18,
            thick: 0.0165,
            rim: [0.09, 0.09, 0.1],
            spokes: &[180.0, 79.0, -79.0],
            spoke: 0.042,
            hub: 0.055,
            square: false,
        },
        seats: Seats::High,
        lever: Lever::Short,
        dash: [0.22, 0.22, 0.235],
        band: [0.2, 0.2, 0.21],
        lining: [0.5, 0.49, 0.47],
        seat: [0.28, 0.28, 0.31],
        leather: false,
        bright: [0.6, 0.6, 0.62],
        thin: false,
        tunnel: 0.2,
        inlays: &[],
    };
}

#[derive(Clone, Copy, Debug)]
pub struct Blueprint {
    pub long: f32,
    pub wide: f32,
    pub high: f32,
    /// Places of the axles.
    pub axles: [f32; 2],
    /// Radius of a wheel and width of its tyre.
    pub wheel: [f32; 2],
    /// How far the outer faces of the tyres stand in from the car's full width.
    pub tuck: f32,
    /// Height of the sills.
    pub ride: f32,

    /// Along the middle: the bonnet, then the foot of the windows, then the lid
    /// of the boot. A height at each place.
    pub deck: Line,
    /// How far the wings and hips rise over that at the sides.
    pub haunch: Line,
    /// How much the middle of the bonnet and the boot is arched.
    pub crown: f32,
    /// Half width seen from above, at each place along the car.
    pub plan: Line,
    /// Cross-section of the sides: from the sill (0) to the top edge (1), how
    /// far they stand in from the plan.
    pub section: Line,
    /// Side view of the nose: how far back it stands at each height. It has to
    /// stay well ahead of the front wheels.
    pub nose: Line,
    /// Side view of the tail: how far forward it stands at each height.
    pub tail: Line,
    /// How far the front and rear corners are rounded back, seen from above.
    pub corners: [f32; 2],
    /// Height of the lower edge, where it is not the sill.
    pub under: Line,

    /// Radius of the wheel arches.
    pub arch: f32,
    /// How far they stand out, front and rear.
    pub flare: [f32; 2],
    /// Flares with hard edges, as if bolted on.
    pub boxy: bool,
    /// Arches with flat tops.
    pub square: bool,

    /// Places of the windscreen's foot and the rear window's foot.
    pub screens: [f32; 2],
    /// Height of the roof along its middle. It starts where the windscreen ends
    /// and ends where the rear window starts.
    pub roof: Line,
    /// Half width of the roof at each place.
    pub roof_plan: Line,
    /// Half width at the foot of the windows. Empty if they stand on the edge
    /// of the body.
    pub waist: Line,
    /// Glass of the side windows from front to back. Each has its corners as
    /// (along, height): low front, low rear, high rear, high front. All around
    /// it is paint: posts between them, and as wide a last post as is left.
    pub panes: &'static [[(f32, f32); 4]],
    /// Width of the frame around the windscreen and the rear window.
    pub frames: [f32; 2],
    /// Front edge of the front door, and where each door on one side ends.
    pub doors: Line1,

    pub cabin: Cabin,
    /// Only for `Cabin::Single`: cross-sections of the tub as (along, half
    /// width, lower edge, upper edge).
    pub tub: &'static [(f32, f32, f32, f32)],
    /// The same for a pod on each side of it, with the middle of the pod second:
    /// (along, middle, half width, lower edge, upper edge).
    pub pods: &'static [(f32, f32, f32, f32, f32)],
    pub mirrors: bool,
    pub rims: Rims,
    /// Wood and leather inside.
    pub classic: bool,
    /// A race number, with the place and height of its middle on the door. The
    /// car is also stripped inside.
    pub number: Option<(u8, f32, f32)>,
    pub paint: [f32; 3],
    pub accent: [f32; 3],
    /// From the middle and height of the headlamps, where their light starts.
    pub lamps: (f32, f32),
    /// What is fitted, and to which part. Parts come off in a crash, with all
    /// that is on them.
    pub details: &'static [(Part, Detail)],
    pub decals: &'static [Decal],
    pub inside: Inside,
}

/// Places along the car.
pub type Line1 = &'static [f32];

impl Blueprint {
    /// Where to start from. A car has to give its own outlines.
    pub const PLAIN: Blueprint = Blueprint {
        long: 4.0,
        wide: 1.7,
        high: 1.4,
        axles: [0.8, 3.3],
        wheel: [0.31, 0.2],
        tuck: 0.03,
        ride: 0.25,
        deck: &[(0.0, 0.7), (1.2, 0.92), (4.0, 0.95)],
        haunch: &[],
        crown: 0.03,
        plan: &[(0.0, 0.76), (0.5, 0.84), (3.4, 0.85), (4.0, 0.79)],
        section: &[
            (0.0, 0.05),
            (0.25, 0.015),
            (0.6, 0.0),
            (0.85, 0.02),
            (1.0, 0.06),
        ],
        nose: &[],
        tail: &[],
        corners: [0.08, 0.06],
        under: &[],
        arch: 0.38,
        flare: [0.015, 0.015],
        boxy: false,
        square: false,
        screens: [1.2, 3.8],
        roof: &[(1.8, 1.37), (2.4, 1.4), (3.3, 1.36)],
        roof_plan: &[(0.0, 0.58)],
        waist: &[],
        panes: &[],
        frames: [0.05, 0.07],
        doors: &[1.25, 2.4],
        cabin: Cabin::Closed,
        tub: &[],
        pods: &[],
        mirrors: true,
        rims: Rims::Spokes(8),
        classic: false,
        number: None,
        paint: [0.9, 0.9, 0.87],
        accent: [0.03, 0.03, 0.035],
        lamps: (0.6, 0.65),
        details: &[],
        decals: &[],
        inside: Inside::PLAIN,
    };

    /// The body and its windows as seen from the right, for drawings: metres
    /// ahead of the middle between the axles, and above the ground.
    pub(crate) fn side_view(&self) -> [Vec<Vec2>; 2] {
        let middle = (self.axles[0] + self.axles[1]) / 2.0;
        let place = |(along, height): (f32, f32)| Vec2::new(middle - along, height);
        let on_deck = |along: f32| (along, follow(self.deck, along));
        let mut body = vec![(follow(self.nose, self.ride), self.ride)];
        body.extend(self.nose.iter().rev().take(1).map(|&(y, back)| (back, y)));
        let (screen, back) = (self.screens[0], self.screens[1]);
        let between = |from: f32, to: f32| {
            self.deck
                .iter()
                .copied()
                .filter(move |p| p.0 > from && p.0 < to)
        };
        body.extend(between(0.05, screen));
        body.push(on_deck(screen));
        let top = self.roof[0];
        let glass = if self.cabin == Cabin::Closed || self.cabin == Cabin::Pickup {
            body.extend(self.roof);
            body.push(on_deck(back));
            let last = self.roof[self.roof.len() - 1];
            let (from, to) = self
                .panes
                .first()
                .zip(self.panes.last())
                .map_or((on_deck(screen), on_deck(back)), |(first, last)| {
                    (first[0], last[1])
                });
            vec![
                from,
                (top.0, top.1 - 0.06),
                (last.0 - 0.1, last.1 - 0.07),
                to,
            ]
        } else {
            body.extend([top, (top.0 + 0.06, top.1), on_deck(screen + 0.3)]);
            vec![
                on_deck(screen + 0.1),
                (top.0, top.1 - 0.05),
                on_deck(screen + 0.22),
            ]
        };
        let last = if self.cabin == Cabin::Open {
            screen + 0.3
        } else {
            back
        };
        body.extend(between(last, self.long - 0.03));
        body.push(on_deck(self.long));
        body.push((self.long, self.ride + 0.12));
        [body, glass].map(|line| line.into_iter().map(place).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_followed() {
        const LINE: Line = &[(1.0, 2.0), (2.0, 4.0), (2.0, 5.0), (3.0, 5.0)];
        assert_eq!(follow(LINE, 0.0), 2.0);
        assert_eq!(follow(LINE, 1.5), 3.0);
        assert_eq!(follow(LINE, 2.5), 5.0);
        assert_eq!(follow(LINE, 9.0), 5.0);
        assert_eq!(follow(&[], 1.0), 0.0);
    }
}
