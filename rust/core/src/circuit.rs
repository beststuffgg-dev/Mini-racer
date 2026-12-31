//! The shape of a closed circuit: straights joined by corners of one radius
//! each, so the road meets its own start exactly.

use glam::Vec2;

use crate::city::City;
use crate::rng::Rng;
use crate::track::{NoteKind, PaceNote, RADII, STEP};

/// Distance from the middle that corners are placed around.
const SIZE: f32 = 165.0;
const LAP: std::ops::Range<f32> = 850.0..1450.0;
/// The start needs a straight with room for the whole grid behind it.
const START_STRAIGHT: f32 = 85.0;
/// From the beginning of that straight to the line.
pub const TO_LINE: f32 = 62.0;

pub struct Circuit {
    /// Place and heading every [`STEP`] metres, starting on the longest
    /// straight. The last one is a step away from the first.
    pub path: Vec<(Vec2, f32)>,
    pub curvature: Vec<f32>,
    pub notes: Vec<PaceNote>,
    /// Centre, height and half length of each bump in the road.
    pub bumps: Vec<(f32, f32, f32)>,
    /// What it goes through, if that is a city.
    pub city: Option<City>,
}

/// What a circuit is like apart from its corners.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Smooth,
    /// Has jumps.
    Rough,
    /// Level.
    Street,
}

/// A straight and the corner after it.
struct Leg {
    from: Vec2,
    /// Radians clockwise from -Z seen from above.
    heading: f32,
    straight: f32,
    radius: f32,
    /// Positive turns right.
    turn: f32,
}

impl Leg {
    fn length(&self) -> f32 {
        self.straight + self.radius * self.turn.abs()
    }

    /// Place, change of heading and curvature `s` metres along.
    fn at(&self, s: f32) -> (Vec2, f32, f32) {
        let ahead = direction(self.heading);
        if s < self.straight {
            return (self.from + ahead * s, 0.0, 0.0);
        }
        let side = self.turn.signum();
        let turned = (s - self.straight) / self.radius;
        let corner = self.from + ahead * self.straight;
        let right = Vec2::new(-ahead.y, ahead.x) * side;
        let centre = corner + right * self.radius;
        let (sin, cos) = (libm::sinf(turned), libm::cosf(turned));
        let place = centre + (ahead * sin - right * cos) * self.radius;
        (place, side * turned, side / self.radius)
    }
}

fn direction(heading: f32) -> Vec2 {
    Vec2::new(libm::sinf(heading), -libm::cosf(heading))
}

/// A `rough` one has jumps. `None` when the corners do not fit; try again with the next numbers.
pub fn lay_out(rough: bool, rng: &mut Rng) -> Option<Circuit> {
    let count = 8 + rng.below(4);
    let way = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let corners: Vec<Vec2> = (0..count)
        .map(|i| {
            let share = (i as f32 + rng.range(-0.3, 0.3)) / count as f32;
            direction(way * share * std::f32::consts::TAU) * SIZE * rng.range(0.5, 1.15)
        })
        .collect();

    let style = if rough { Style::Rough } else { Style::Smooth };
    let legs = join(&corners, |_| rng.range(17.0, 75.0))?;
    draw(legs, style, rng).map(|(circuit, _)| circuit)
}

/// A circuit through the streets of a city.
pub fn lay_out_streets(rng: &mut Rng) -> Option<Circuit> {
    let plan = City::plan(rng)?;
    let corners: Vec<Vec2> = plan.corners.iter().map(|(at, _)| *at).collect();
    let legs = join(&corners, |i| plan.corners[i].1)?;
    let (mut circuit, stretch) = draw(legs, Style::Street, rng)?;
    circuit.city = Some(plan.city.scaled(stretch));
    Some(circuit)
}

/// Rounds off corners as far as there is room for the `radius` each wants.
fn join(corners: &[Vec2], mut radius: impl FnMut(usize) -> f32) -> Option<Vec<Leg>> {
    let count = corners.len();
    // How far from each corner's point the road starts to turn.
    let mut arcs = Vec::new();
    for i in 0..count {
        let (before, here, after) = (
            corners[(i + count - 1) % count],
            corners[i],
            corners[(i + 1) % count],
        );
        let (arriving, leaving) = (here - before, after - here);
        let turn = libm::atan2f(arriving.perp_dot(leaving), arriving.dot(leaving));
        let tangent = libm::tanf(turn.abs() / 2.0);
        let room = 0.46 * arriving.length().min(leaving.length()) / tangent;
        let radius = radius(i).min(room);
        if radius < 14.5 || turn.abs() > 2.7 {
            return None;
        }
        arcs.push((radius, turn, radius * tangent));
    }
    let legs = (0..count)
        .map(|i| {
            let (from, to) = (corners[i], corners[(i + 1) % count]);
            let (cut, (radius, turn, tangent)) = (arcs[i].2, arcs[(i + 1) % count]);
            let ahead = (to - from).normalize();
            Leg {
                from: from + ahead * cut,
                heading: libm::atan2f(ahead.x, -ahead.y),
                straight: (to - from).length() - cut - tangent,
                radius,
                turn,
            }
        })
        .collect();
    Some(legs)
}

/// Follows the legs step by step, from the longest straight on. Also gives how
/// much larger that made the circuit.
fn draw(mut legs: Vec<Leg>, style: Style, rng: &mut Rng) -> Option<(Circuit, f32)> {
    let longest = (0..legs.len())
        .max_by(|&a, &b| legs[a].straight.total_cmp(&legs[b].straight))
        .unwrap_or(0);
    legs.rotate_left(longest);
    let lap: f32 = legs.iter().map(Leg::length).sum();
    if !LAP.contains(&lap) || legs[0].straight < START_STRAIGHT {
        return None;
    }

    // Stretched a hair, so that a whole number of steps goes round.
    let steps = (lap / STEP).round() as usize;
    let stretch = steps as f32 * STEP / lap;
    let mut circuit = Circuit {
        path: Vec::with_capacity(steps),
        curvature: Vec::with_capacity(steps),
        notes: Vec::new(),
        bumps: Vec::new(),
        city: None,
    };
    let mut begin = 0.0;
    let mut heading = legs[0].heading;
    for leg in &legs {
        let end = begin + leg.length();
        while circuit.path.len() < steps {
            let s = circuit.path.len() as f32 * STEP / stretch;
            if s >= end {
                break;
            }
            let (place, turned, curvature) = leg.at(s - begin);
            circuit.path.push((place * stretch, heading + turned));
            circuit.curvature.push(curvature / stretch);
        }
        circuit.describe(leg, begin * stretch, stretch, style, rng);
        heading += leg.turn;
        begin = end;
    }
    Some((circuit, stretch))
}

impl Circuit {
    /// Adds a leg's pace note, and perhaps a crest on its straight.
    fn describe(&mut self, leg: &Leg, begin: f32, stretch: f32, style: Style, rng: &mut Rng) {
        let straight = leg.straight * stretch;
        let rough = style == Style::Rough;
        // Not under the grid.
        let (room, chance) = if rough { (52.0, 0.9) } else { (75.0, 0.5) };
        if style != Style::Street && begin > 0.0 && straight > room && rng.chance(chance) {
            let (height, half) = if rough {
                (rng.range(1.1, 1.6), rng.range(14.0, 18.0))
            } else {
                (rng.range(0.5, 1.1), rng.range(17.0, 22.0))
            };
            let centre = begin + straight * 0.5;
            self.bumps.push((centre, height, half));
            self.notes.push(PaceNote {
                kind: if rough {
                    NoteKind::Jump
                } else {
                    NoteKind::Crest
                },
                start: centre - half,
                end: centre,
            });
        }
        // Gentle bends need no warning.
        if leg.turn.abs() < 0.2 {
            return;
        }
        let nearest = (0..RADII.len())
            .min_by(|&a, &b| {
                let away = |i: usize| (libm::logf(RADII[i] / leg.radius)).abs();
                away(a).total_cmp(&away(b))
            })
            .unwrap_or(0);
        let number = nearest as u8 + 1;
        self.notes.push(PaceNote {
            kind: if leg.turn > 0.0 {
                NoteKind::Right(number)
            } else {
                NoteKind::Left(number)
            },
            start: begin + straight,
            end: begin + leg.length() * stretch,
        });
    }
}
