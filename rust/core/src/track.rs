//! Rally stage generation, and the ground surface everything stands on.

use std::collections::HashMap;
use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use crate::noise::Noise;
use crate::rng::Rng;
use crate::{lerp, smoothstep};

/// Raise this whenever a change alters the track a seed produces.
pub const GENERATOR_VERSION: u32 = 1;

/// Distance between track points.
pub const STEP: f32 = 2.0;
/// Beyond this distance from the road the ground is untouched hillside.
pub const ROAD_REACH: f32 = 24.0;

const STAGE_LENGTH: f32 = 3000.0;
const START_S: f32 = 30.0;
const RUN_OFF: f32 = 90.0;
const GRID_CELL: f32 = ROAD_REACH;
const MAX_ATTEMPTS: u32 = 200;

/// Corner radius for pace note severities 1 (hairpin) to 6 (almost straight).
const RADII: [f32; 6] = [13.0, 21.0, 33.0, 52.0, 82.0, 130.0];
/// How far each severity turns, in degrees.
const ANGLES: [(f32, f32); 6] = [
    (115.0, 150.0),
    (70.0, 115.0),
    (50.0, 95.0),
    (35.0, 75.0),
    (25.0, 55.0),
    (15.0, 40.0),
];
const SEVERITY_WEIGHTS: [f32; 6] = [0.07, 0.13, 0.2, 0.25, 0.2, 0.15];
/// The road may not turn further than this from its starting direction, which
/// keeps a stage from looping back over itself.
const MAX_HEADING: f32 = 110.0 * PI / 180.0;

#[derive(Clone, Copy, Debug)]
pub struct TrackPoint {
    pub pos: Vec3,
    /// Clockwise from -Z seen from above.
    pub heading: f32,
    /// Positive turns right.
    pub curvature: f32,
    pub half_width: f32,
    /// Sideways slope; positive drops to the right.
    pub bank: f32,
    /// Surface mix: what is left after tarmac and dirt is gravel.
    pub tarmac: f32,
    pub dirt: f32,
}

impl TrackPoint {
    pub fn forward(&self) -> Vec3 {
        Vec3::new(libm::sinf(self.heading), 0.0, -libm::cosf(self.heading))
    }

    pub fn right(&self) -> Vec3 {
        Vec3::new(libm::cosf(self.heading), 0.0, libm::sinf(self.heading))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoteKind {
    /// Severity 1 to 6.
    Left(u8),
    Right(u8),
    Crest,
    Jump,
}

#[derive(Clone, Copy, Debug)]
pub struct PaceNote {
    pub kind: NoteKind,
    pub start: f32,
    pub end: f32,
}

/// How tyres behave on a surface.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    pub grip: f32,
    /// Sideways slip (tangent of the slip angle) at which grip peaks.
    pub peak_slip: f32,
    /// Share of peak grip left in a full slide.
    pub slide: f32,
    pub rolling: f32,
    /// Height of small bumps.
    pub bumps: f32,
    /// How much dust it throws up, 0 to 1.
    pub dust: f32,
}

pub const GRAVEL: Surface = Surface {
    grip: 1.0,
    peak_slip: 0.2,
    slide: 0.92,
    rolling: 0.022,
    bumps: 0.012,
    dust: 1.0,
};
pub const DIRT: Surface = Surface {
    grip: 0.9,
    peak_slip: 0.23,
    slide: 0.93,
    rolling: 0.03,
    bumps: 0.02,
    dust: 0.7,
};
pub const TARMAC: Surface = Surface {
    grip: 1.35,
    peak_slip: 0.13,
    slide: 0.84,
    rolling: 0.013,
    bumps: 0.002,
    dust: 0.0,
};
pub const GRASS: Surface = Surface {
    grip: 0.68,
    peak_slip: 0.26,
    slide: 0.92,
    rolling: 0.07,
    bumps: 0.035,
    dust: 0.25,
};

impl Surface {
    fn mix(self, other: Surface, t: f32) -> Surface {
        Surface {
            grip: lerp(self.grip, other.grip, t),
            peak_slip: lerp(self.peak_slip, other.peak_slip, t),
            slide: lerp(self.slide, other.slide, t),
            rolling: lerp(self.rolling, other.rolling, t),
            bumps: lerp(self.bumps, other.bumps, t),
            dust: lerp(self.dust, other.dust, t),
        }
    }
}

/// Everything known about the ground at one spot.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub height: f32,
    /// Distance from the road's centre line, at most [`ROAD_REACH`].
    pub distance: f32,
    pub half_width: f32,
    pub tarmac: f32,
    pub dirt: f32,
}

impl Ground {
    pub fn surface(&self) -> Surface {
        let road = GRAVEL.mix(DIRT, self.dirt).mix(TARMAC, self.tarmac);
        let edge = self.half_width;
        road.mix(GRASS, smoothstep(edge - 0.2, edge + 0.6, self.distance))
    }
}

pub struct Track {
    pub seed: u32,
    pub points: Vec<TrackPoint>,
    pub notes: Vec<PaceNote>,
    pub start: f32,
    pub finish: f32,
    hills: Noise,
    grid: HashMap<(i32, i32), Vec<u32>>,
}

struct Layout {
    curvature: Vec<f32>,
    notes: Vec<PaceNote>,
    /// Centre, height and half length of each bump in the road.
    bumps: Vec<(f32, f32, f32)>,
}

impl Track {
    /// Generates a stage. The same seed always gives the same stage.
    pub fn generate(seed: u32) -> Track {
        let mut rng = Rng::stream(seed, GENERATOR_VERSION);
        let hills = Noise::new(rng.next_u64() as u32);

        for _ in 0..MAX_ATTEMPTS {
            let layout = lay_out(&mut rng);
            let path = trace_path(&layout.curvature);
            if comes_too_close(&path) {
                continue;
            }
            return Track::build(seed, hills, layout, path, &mut rng);
        }
        // Tests cover thousands of seeds without getting near the limit.
        unreachable!("no valid stage found for seed {seed}");
    }

    fn build(
        seed: u32,
        hills: Noise,
        layout: Layout,
        path: Vec<(Vec2, f32)>,
        rng: &mut Rng,
    ) -> Track {
        let count = path.len();
        let natural: Vec<f32> = path
            .iter()
            .map(|(p, _)| hill_height(&hills, p.x, p.y))
            .collect();
        let mut heights = blur(&blur(&natural, 14), 10);
        for &(centre, height, half_length) in &layout.bumps {
            for (i, h) in heights.iter_mut().enumerate() {
                let x = (i as f32 * STEP - centre) / half_length;
                if x.abs() < 1.0 {
                    *h += height * 0.5 * (1.0 + libm::cosf(PI * x));
                }
            }
        }

        let (tarmac, dirt) = paint_surfaces(count, rng);
        let width_noise = Noise::new(rng.next_u64() as u32);
        let points: Vec<TrackPoint> = (0..count)
            .map(|i| {
                let (p, heading) = path[i];
                let curvature = layout.curvature[i];
                TrackPoint {
                    pos: Vec3::new(p.x, heights[i], p.y),
                    heading,
                    curvature,
                    half_width: 4.1
                        + 0.4 * width_noise.at(i as f32 * 0.03, 0.5)
                        + (curvature.abs() * 12.0).min(0.8),
                    bank: (curvature * 1.3).clamp(-0.06, 0.06),
                    tarmac: tarmac[i],
                    dirt: dirt[i],
                }
            })
            .collect();

        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, point) in points.iter().enumerate() {
            grid.entry(cell(point.pos.x, point.pos.z))
                .or_default()
                .push(i as u32);
        }

        Track {
            seed,
            notes: layout.notes,
            start: START_S,
            finish: (count - 1) as f32 * STEP - RUN_OFF,
            points,
            hills,
            grid,
        }
    }

    pub fn length(&self) -> f32 {
        self.finish - self.start
    }

    /// Track centre at distance `s` along the road.
    pub fn at(&self, s: f32) -> TrackPoint {
        let x = (s / STEP).clamp(0.0, (self.points.len() - 1) as f32);
        let i = (x as usize).min(self.points.len() - 2);
        let t = x - i as f32;
        let (a, b) = (&self.points[i], &self.points[i + 1]);
        TrackPoint {
            pos: a.pos.lerp(b.pos, t),
            heading: lerp(a.heading, b.heading, t),
            curvature: lerp(a.curvature, b.curvature, t),
            half_width: lerp(a.half_width, b.half_width, t),
            bank: lerp(a.bank, b.bank, t),
            tarmac: lerp(a.tarmac, b.tarmac, t),
            dirt: lerp(a.dirt, b.dirt, t),
        }
    }

    fn nearby(&self, x: f32, z: f32) -> impl Iterator<Item = usize> + '_ {
        let (cx, cz) = cell(x, z);
        (-1..=1)
            .flat_map(move |dx| (-1..=1).map(move |dz| (cx + dx, cz + dz)))
            .filter_map(|key| self.grid.get(&key))
            .flatten()
            .map(|&i| i as usize)
    }

    /// Distance along the road and sideways offset (positive is right), or
    /// `None` when the road is out of reach.
    pub fn locate(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let nearest = self.nearby(x, z).min_by(|&a, &b| {
            let distance = |i: usize| flat_distance_squared(self.points[i].pos, x, z);
            distance(a).total_cmp(&distance(b))
        })?;
        self.project(nearest, x, z)
    }

    fn project(&self, nearest: usize, x: f32, z: f32) -> Option<(f32, f32)> {
        let here = Vec2::new(x, z);
        let from = nearest.saturating_sub(1);
        let to = (nearest + 1).min(self.points.len() - 1);
        let (_, s, side) = (from..to)
            .map(|i| {
                let a = flat(self.points[i].pos);
                let ab = flat(self.points[i + 1].pos) - a;
                let t = ((here - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                let offset = here - (a + ab * t);
                let side = offset.length().copysign(ab.perp_dot(offset));
                (offset.length_squared(), (i as f32 + t) * STEP, side)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        (side.abs() < ROAD_REACH).then_some((s, side))
    }

    /// Ground height and surface at a spot.
    pub fn ground(&self, x: f32, z: f32) -> Ground {
        let hill = hill_height(&self.hills, x, z);
        let wild = Ground {
            height: hill + self.undergrowth(x, z),
            distance: ROAD_REACH,
            half_width: 4.0,
            tarmac: 0.0,
            dirt: 0.0,
        };

        // Height averaged over every nearby piece of road. This stays smooth
        // where two pieces are equally close, such as inside a hairpin.
        let (mut sum, mut total) = (0.0, 0.0);
        let mut nearest = (f32::MAX, 0);
        for i in self.nearby(x, z) {
            let d2 = flat_distance_squared(self.points[i].pos, x, z);
            if d2 < nearest.0 {
                nearest = (d2, i);
            }
            let weight = 1.0 / (d2 + 4.0).powi(3);
            sum += self.points[i].pos.y * weight;
            total += weight;
        }
        if total == 0.0 {
            return wild;
        }
        let Some((s, side)) = self.project(nearest.1, x, z) else {
            return wild;
        };

        let point = self.at(s);
        let distance = side.abs();
        let edge = point.half_width;
        let on_road = point.pos.y - point.bank * side.clamp(-edge - 1.0, edge + 1.0);
        let road = lerp(
            on_road,
            sum / total,
            smoothstep(edge + 0.5, edge + 6.0, distance),
        );
        let ditch = smoothstep(edge + 0.3, edge + 2.8, distance)
            * smoothstep(edge + 6.0, edge + 2.8, distance);
        let away = smoothstep(edge + 1.5, 20.0, distance);
        Ground {
            height: lerp(road, hill, away) - 0.22 * ditch + self.undergrowth(x, z) * away,
            distance,
            half_width: edge,
            tarmac: point.tarmac,
            dirt: point.dirt,
        }
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.ground(x, z).height
    }

    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        const E: f32 = 0.4;
        let dx = self.height(x + E, z) - self.height(x - E, z);
        let dz = self.height(x, z + E) - self.height(x, z - E);
        Vec3::new(-dx, 2.0 * E, -dz).normalize()
    }

    /// Small lumps in ground nobody has levelled.
    fn undergrowth(&self, x: f32, z: f32) -> f32 {
        0.35 * self.hills.at(x * 0.11 + 40.0, z * 0.11)
    }

    /// Smallest and largest x and z of the road.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        self.points.iter().fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(low, high), p| (low.min(flat(p.pos)), high.max(flat(p.pos))),
        )
    }
}

fn hill_height(hills: &Noise, x: f32, z: f32) -> f32 {
    34.0 * hills.at(x / 430.0, z / 430.0) + 5.0 * hills.at(x / 95.0 + 9.0, z / 95.0)
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

fn flat_distance_squared(p: Vec3, x: f32, z: f32) -> f32 {
    (p.x - x).powi(2) + (p.z - z).powi(2)
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    (
        (x / GRID_CELL).floor() as i32,
        (z / GRID_CELL).floor() as i32,
    )
}

/// Moving average; near the ends it averages what is there.
fn blur(values: &[f32], radius: usize) -> Vec<f32> {
    (0..values.len())
        .map(|i| {
            let window = &values[i.saturating_sub(radius)..(i + radius + 1).min(values.len())];
            window.iter().sum::<f32>() / window.len() as f32
        })
        .collect()
}

fn pick_severity(rng: &mut Rng) -> usize {
    let mut roll = rng.unit();
    for (i, weight) in SEVERITY_WEIGHTS.iter().enumerate() {
        roll -= weight;
        if roll < 0.0 {
            return i;
        }
    }
    SEVERITY_WEIGHTS.len() - 1
}

/// Alternates straights and corners until the stage is long enough.
fn lay_out(rng: &mut Rng) -> Layout {
    let mut curvature = vec![0.0; ((START_S + 80.0) / STEP) as usize];
    let mut notes = Vec::new();
    let mut bumps = Vec::new();
    let mut heading = 0.0f32;

    while (curvature.len() as f32) * STEP < START_S + STAGE_LENGTH {
        let severity = pick_severity(rng);
        let (from, to) = ANGLES[severity];
        let mut angle = rng.range(from, to).to_radians();
        // Lean towards turning back to the main direction.
        let homeward = 0.5 - 0.4 * heading / MAX_HEADING;
        let mut direction = if rng.chance(homeward) { 1.0 } else { -1.0 };
        if (heading + direction * angle).abs() > MAX_HEADING {
            direction = -direction;
            angle = angle.min(MAX_HEADING + heading.abs());
        }
        heading += direction * angle;

        let radius = RADII[severity] * rng.range(0.92, 1.12);
        let steps = ((angle * radius / STEP).round() as usize).max(2);
        let start = curvature.len() as f32 * STEP;
        curvature.extend(std::iter::repeat_n(
            direction * angle / (steps as f32 * STEP),
            steps,
        ));
        let end = curvature.len() as f32 * STEP;
        let number = severity as u8 + 1;
        notes.push(PaceNote {
            kind: if direction > 0.0 {
                NoteKind::Right(number)
            } else {
                NoteKind::Left(number)
            },
            start,
            end,
        });

        let straight = 22.0 + rng.unit().powf(1.7) * 150.0;
        if straight > 75.0 && rng.chance(0.6) {
            let height = rng.range(0.6, 1.5);
            let half_length = rng.range(15.0, 20.0);
            let centre = end + straight * 0.5;
            bumps.push((centre, height, half_length));
            notes.push(PaceNote {
                kind: if height > 1.0 {
                    NoteKind::Jump
                } else {
                    NoteKind::Crest
                },
                start: centre - half_length,
                end: centre,
            });
        }
        curvature.extend(std::iter::repeat_n(0.0, (straight / STEP) as usize));
    }
    curvature.extend(std::iter::repeat_n(0.0, (RUN_OFF / STEP) as usize));

    Layout {
        // Ease in and out of corners.
        curvature: blur(&blur(&curvature, 3), 2),
        notes,
        bumps,
    }
}

fn trace_path(curvature: &[f32]) -> Vec<(Vec2, f32)> {
    let (mut position, mut heading) = (Vec2::ZERO, 0.0);
    curvature
        .iter()
        .map(|k| {
            let here = (position, heading);
            let middle = heading + k * STEP * 0.5;
            position += Vec2::new(libm::sinf(middle), -libm::cosf(middle)) * STEP;
            heading += k * STEP;
            here
        })
        .collect()
}

/// Whether separate parts of the road overlap or nearly touch.
fn comes_too_close(path: &[(Vec2, f32)]) -> bool {
    const STRIDE: usize = 2;
    const SAME_CORNER: usize = 30;
    const SEPARATE: usize = 100;
    (0..path.len()).step_by(STRIDE).any(|i| {
        (i + SAME_CORNER..path.len()).step_by(STRIDE).any(|j| {
            let limit: f32 = if j - i < SEPARATE { 23.0 } else { 34.0 };
            path[i].0.distance_squared(path[j].0) < limit * limit
        })
    })
}

/// Splits the stage into gravel, dirt and tarmac sections with soft joins.
fn paint_surfaces(count: usize, rng: &mut Rng) -> (Vec<f32>, Vec<f32>) {
    let (mut tarmac, mut dirt) = (vec![0.0; count], vec![0.0; count]);
    let mut i = (rng.range(250.0, 500.0) / STEP) as usize;
    while i < count {
        let length = (rng.range(180.0, 420.0) / STEP) as usize;
        let section = if rng.chance(0.45) {
            &mut tarmac
        } else {
            &mut dirt
        };
        let end = (i + length).min(count);
        section[i..end].fill(1.0);
        i = end + (rng.range(250.0, 600.0) / STEP) as usize;
    }
    (blur(&tarmac, 2), blur(&dirt, 5))
}
