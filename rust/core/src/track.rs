//! Rally stage generation, and the ground surface everything stands on.

use std::collections::HashMap;
use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use crate::circuit;
use crate::city::{City, HALF_STREET};
use crate::drag;
use crate::field::RIVALS;
pub use crate::ground::{Ground, Paving, Season, Surface};
use crate::noise::Noise;
use crate::rng::Rng;
use crate::{lerp, smoothstep};

/// Raise this whenever a change alters the track a seed produces.
pub const GENERATOR_VERSION: u32 = 2;
/// Picks the numbers the road's course is made from. Surfaces were added since,
/// without moving any road.
const LAYOUT: u32 = 1;
const CIRCUIT_LAYOUT: u32 = 2;
/// Times round a circuit in one race.
pub const LAPS: u32 = 3;

/// Distance between track points.
pub const STEP: f32 = 2.0;
/// Beyond this distance from the road the ground is untouched hillside.
pub const ROAD_REACH: f32 = 24.0;

const STAGE_LENGTH: f32 = 3000.0;
const START_S: f32 = 30.0;
const RUN_OFF: f32 = 90.0;
const GRID_CELL: f32 = ROAD_REACH;
const MAX_ATTEMPTS: u32 = 200;
/// Width of the bank between a lake and the land around it.
const SHORE: f32 = 13.0;

/// Corner radius for pace note severities 1 (hairpin) to 6 (almost straight).
pub const RADII: [f32; 6] = [13.0, 21.0, 33.0, 52.0, 82.0, 130.0];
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
    pub paving: Paving,
    /// How far the edges are laid with kerbs, 0 or 1.
    pub kerb: f32,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Course {
    /// From one place to another, alone.
    #[default]
    Stage,
    /// Laps against others, on tarmac.
    Circuit,
    /// The same on loose ground, with jumps.
    Offroad,
    /// Round the blocks of a city, on wet streets.
    Street,
    /// A quarter of a mile straight on, against one other.
    Drag,
}

impl Course {
    pub const ALL: [Course; 5] = [
        Course::Stage,
        Course::Circuit,
        Course::Offroad,
        Course::Street,
        Course::Drag,
    ];

    /// Whether it comes back to where it began, to be driven in laps.
    pub fn goes_round(self) -> bool {
        !matches!(self, Course::Stage | Course::Drag)
    }

    /// Whether it is at night unless something else is asked for.
    pub fn is_nocturnal(self) -> bool {
        self == Course::Street
    }

    /// How high the hills are, as a share of the usual.
    fn relief(self) -> f32 {
        if self == Course::Drag { 0.2 } else { 1.0 }
    }

    /// How many others there are to race against.
    pub fn rivals(self) -> usize {
        match self {
            Course::Stage => 0,
            Course::Drag => 1,
            Course::Circuit | Course::Offroad | Course::Street => RIVALS,
        }
    }
}

/// Everything that decides what a race is like, apart from the car.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub course: Course,
    pub seed: u32,
    pub season: Season,
    pub night: bool,
}

impl Event {
    /// At the time of day that is usual for this kind of race.
    pub fn new(course: Course, seed: u32, season: Season) -> Event {
        Event {
            course,
            seed,
            season,
            night: course.is_nocturnal(),
        }
    }

    pub fn at_usual_time(self) -> bool {
        self.night == self.course.is_nocturnal()
    }

    /// Whether cars need their lamps. Winter days are over early.
    pub fn dark(self) -> bool {
        self.night || (self.season == Season::Winter && self.course != Course::Street)
    }

    /// The season whose dust, water or snow the tyres throw up. City streets
    /// are always wet.
    pub fn spray(self) -> Season {
        if self.course == Course::Street {
            Season::Spring
        } else {
            self.season
        }
    }
}

/// A lake beside the road.
#[derive(Clone, Copy, Debug)]
pub struct Lake {
    pub centre: Vec2,
    pub radius: f32,
    /// Height of the water or ice.
    pub level: f32,
    /// Varies the outline.
    phase: f32,
}

impl Lake {
    /// Distance from the centre to the shore in a direction.
    pub fn shore(&self, angle: f32) -> f32 {
        let wave = 0.09 * libm::sinf(2.0 * angle + self.phase)
            + 0.05 * libm::sinf(3.0 * angle + self.phase * 2.3)
            + 0.025 * libm::sinf(7.0 * angle + self.phase * 0.7);
        self.radius * (1.0 + wave)
    }

    /// Distance outside the shore; negative on the lake.
    pub fn outside(&self, x: f32, z: f32) -> f32 {
        let from = Vec2::new(x, z) - self.centre;
        from.length() - self.shore(libm::atan2f(from.y, from.x))
    }
}

pub struct Track {
    pub seed: u32,
    pub course: Course,
    pub season: Season,
    pub lake: Option<Lake>,
    /// Set when it runs through streets.
    pub city: Option<City>,
    pub points: Vec<TrackPoint>,
    pub notes: Vec<PaceNote>,
    pub start: f32,
    /// On a circuit, after all laps.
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
    /// Generates a stage. The same seed always gives the same road, whatever
    /// the season.
    pub fn generate(seed: u32, season: Season) -> Track {
        let mut rng = Rng::stream(seed, LAYOUT);
        let hills = Noise::new(rng.next_u64() as u32);

        for _ in 0..MAX_ATTEMPTS {
            let layout = lay_out(&mut rng);
            let path = trace_path(&layout.curvature);
            if comes_too_close(&path, false) {
                continue;
            }
            return Track::build(Course::Stage, seed, season, hills, layout, path, &mut rng);
        }
        // Tests cover thousands of seeds without getting near the limit.
        unreachable!("no valid stage found for seed {seed}");
    }

    pub fn of(event: Event) -> Track {
        match event.course {
            Course::Stage => Track::generate(event.seed, event.season),
            Course::Drag => Track::strip(event.seed, event.season),
            Course::Circuit | Course::Offroad | Course::Street => {
                Track::circuit(event.course, event.seed, event.season)
            }
        }
    }

    /// A straight road for a drag race.
    pub fn strip(seed: u32, season: Season) -> Track {
        // It takes a while to stop from full speed.
        const SLOWING_DOWN: f32 = 380.0;
        let mut rng = Rng::stream(seed, CIRCUIT_LAYOUT + Course::Drag as u32);
        let hills = Noise::new(rng.next_u64() as u32);
        let count = ((START_S + drag::LENGTH + SLOWING_DOWN) / STEP) as usize;
        let layout = Layout {
            curvature: vec![0.0; count],
            notes: Vec::new(),
            bumps: Vec::new(),
        };
        let path = trace_path(&layout.curvature);
        Track::build(Course::Drag, seed, season, hills, layout, path, &mut rng)
    }

    /// Generates a closed loop, for a kind of race that goes round.
    pub fn circuit(course: Course, seed: u32, season: Season) -> Track {
        let mut rng = Rng::stream(seed, CIRCUIT_LAYOUT + course as u32);
        let hills = Noise::new(rng.next_u64() as u32);
        loop {
            let circuit = match course {
                Course::Street => circuit::lay_out_streets(&mut rng),
                _ => circuit::lay_out(course == Course::Offroad, &mut rng),
            };
            let Some(circuit) = circuit else {
                continue;
            };
            if comes_too_close(&circuit.path, true) {
                continue;
            }
            let layout = Layout {
                curvature: blur_round(&blur_round(&circuit.curvature, 3), 2),
                notes: circuit.notes,
                bumps: circuit.bumps,
            };
            let mut track =
                Track::build(course, seed, season, hills, layout, circuit.path, &mut rng);
            if circuit.city.is_some() {
                track.level(circuit.city);
            }
            return track;
        }
    }

    /// Turns the land into a city, which is flat.
    fn level(&mut self, city: Option<City>) {
        for point in &mut self.points {
            point.pos.y = 0.0;
            point.bank = 0.0;
            point.half_width = HALF_STREET;
        }
        self.city = city;
        self.lake = None;
    }

    fn build(
        course: Course,
        seed: u32,
        season: Season,
        hills: Noise,
        layout: Layout,
        path: Vec<(Vec2, f32)>,
        rng: &mut Rng,
    ) -> Track {
        let closed = course.goes_round();
        let blur = if closed { blur_round } else { blur };
        let count = path.len();
        let natural: Vec<f32> = path
            .iter()
            .map(|(p, _)| course.relief() * hill_height(&hills, p.x, p.y))
            .collect();
        let mut heights = blur(&blur(&natural, 14), 10);
        if course == Course::Drag {
            // As good as flat, so that times can be compared.
            heights = blur(&blur(&heights, 120), 120);
        }
        for &(centre, height, half_length) in &layout.bumps {
            for (i, h) in heights.iter_mut().enumerate() {
                let x = (i as f32 * STEP - centre) / half_length;
                if x.abs() < 1.0 {
                    *h += height * 0.5 * (1.0 + libm::cosf(PI * x));
                }
            }
        }

        let paving = if course == Course::Offroad {
            paint_loose(&path, seed)
        } else if course != Course::Stage {
            // Under snow, what is sealed is icy; a whole lap of that is no fun.
            let tarmac = if season == Season::Winter { 0.25 } else { 1.0 };
            vec![
                Paving {
                    tarmac,
                    ..Paving::default()
                };
                count
            ]
        } else {
            paint_surfaces(count, seed, rng)
        };
        let bends: Vec<f32> = layout
            .curvature
            .iter()
            .map(|k| f32::from(u8::from(course == Course::Circuit && k.abs() > 0.009)))
            .collect();
        let kerbs = blur(&bends, 2);
        let width_noise = Noise::new(rng.next_u64() as u32);
        let points: Vec<TrackPoint> = (0..count)
            .map(|i| {
                let (p, heading) = path[i];
                let curvature = layout.curvature[i];
                TrackPoint {
                    pos: Vec3::new(p.x, heights[i], p.y),
                    heading,
                    curvature,
                    half_width: match course {
                        Course::Stage => {
                            4.1 + 0.4 * width_noise.at(i as f32 * 0.03, 0.5)
                                + (curvature.abs() * 12.0).min(0.8)
                        }
                        Course::Drag => 6.4,
                        Course::Circuit | Course::Offroad | Course::Street => 5.6,
                    },
                    bank: (curvature * 1.3).clamp(-0.06, 0.06),
                    paving: paving[i],
                    kerb: kerbs[i],
                }
            })
            .collect();

        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, point) in points.iter().enumerate() {
            grid.entry(cell(point.pos.x, point.pos.z))
                .or_default()
                .push(i as u32);
        }

        let (start, finish) = if closed {
            let laps = (count as u32 * LAPS) as f32 * STEP;
            (circuit::TO_LINE, circuit::TO_LINE + laps)
        } else if course == Course::Drag {
            (START_S, START_S + drag::LENGTH)
        } else {
            (START_S, (count - 1) as f32 * STEP - RUN_OFF)
        };
        let mut track = Track {
            seed,
            course,
            season,
            lake: None,
            city: None,
            notes: layout.notes,
            start,
            finish,
            points,
            hills,
            grid,
        };
        track.lake = track.find_lake();
        track
    }

    /// Looks for the flattest place beside the road that a lake fits in.
    fn find_lake(&self) -> Option<Lake> {
        const TRIES: u32 = 160;
        let mut rng = Rng::stream(self.seed, 0x1A4E);
        let mut best: Option<(f32, Lake)> = None;
        for _ in 0..TRIES {
            let s = self.start + self.length() * rng.range(0.08, 0.9);
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let radius = rng.range(42.0, 66.0);
            let phase = rng.range(0.0, 2.0 * PI);
            let point = self.at(s);
            // The widest part of the outline plus the bank, clear of the road.
            let reach = radius * 1.12 + SHORE + 3.0;
            let centre = flat(point.pos + point.right() * side * (reach + 5.0));
            if self
                .points
                .iter()
                .any(|p| flat(p.pos).distance(centre) < reach + 3.0)
            {
                continue;
            }
            let ring: Vec<f32> = (0..16)
                .map(|k| {
                    let a = k as f32 / 8.0 * PI;
                    let at = centre + Vec2::new(libm::cosf(a), libm::sinf(a)) * reach;
                    self.height(at.x, at.y)
                })
                .collect();
            let low = ring.iter().copied().fold(f32::MAX, f32::min);
            let high = ring.iter().copied().fold(f32::MIN, f32::max);
            let level = low.min(point.pos.y - 0.8) - 0.5;
            let score = (high - low) + 1.5 * (point.pos.y - level) - radius * 0.04;
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                let lake = Lake {
                    centre,
                    radius,
                    level,
                    phase,
                };
                best = Some((score, lake));
            }
        }
        best.map(|(_, lake)| lake)
    }

    /// The middle of the road, with whatever lies on it.
    pub fn road_surface(&self, point: &TrackPoint) -> Surface {
        let mut ground = Ground {
            height: point.pos.y,
            distance: 0.0,
            half_width: point.half_width,
            paving: point.paving,
            kerb: 0.0,
            cover: 0.0,
            lake: 0.0,
            season: self.season,
            city: self.city.is_some(),
        };
        ground.cover = self.cover(&ground, point.pos.x, point.pos.z);
        ground.surface()
    }

    pub fn length(&self) -> f32 {
        self.finish - self.start
    }

    /// Length of one lap, or `None` for a road that does not come back.
    pub fn lap(&self) -> Option<f32> {
        self.course
            .goes_round()
            .then_some(self.points.len() as f32 * STEP)
    }

    /// The distance that [`locate`](Self::locate) gave, counted on from
    /// `progress` over all the laps so far.
    pub fn carry_on(&self, progress: f32, s: f32) -> f32 {
        self.lap().map_or(s, |lap| {
            let ahead = (s - progress).rem_euclid(lap);
            progress
                + if ahead > lap / 2.0 {
                    ahead - lap
                } else {
                    ahead
                }
        })
    }

    /// Pace notes that have not passed yet, nearest first, up to `reach`
    /// metres ahead. Their distances count on over the laps.
    pub fn notes_ahead(&self, progress: f32, reach: f32) -> impl Iterator<Item = PaceNote> {
        let lap = self.lap().unwrap_or(0.0);
        let now = if lap > 0.0 {
            (progress / lap).floor() * lap
        } else {
            0.0
        };
        let rounds = if lap > 0.0 { 2 } else { 1 };
        (0..rounds)
            .flat_map(move |round| {
                let past = now + lap * round as f32;
                self.notes.iter().map(move |note| PaceNote {
                    start: note.start + past,
                    end: note.end + past,
                    ..*note
                })
            })
            .filter(move |note| note.end > progress && note.start < progress + reach)
    }

    /// Track centre at distance `s` along the road. Circuits go on for ever.
    pub fn at(&self, s: f32) -> TrackPoint {
        let count = self.points.len();
        let (i, next, t) = if let Some(lap) = self.lap() {
            let x = s.rem_euclid(lap) / STEP;
            let i = (x as usize).min(count - 1);
            (i, (i + 1) % count, x - i as f32)
        } else {
            let x = (s / STEP).clamp(0.0, (count - 1) as f32);
            let i = (x as usize).min(count - 2);
            (i, i + 1, x - i as f32)
        };
        let (a, b) = (&self.points[i], &self.points[next]);
        // The heading at the end of a lap differs by whole turns.
        let turns = ((a.heading - b.heading) / (2.0 * PI)).round();
        TrackPoint {
            pos: a.pos.lerp(b.pos, t),
            heading: lerp(a.heading, b.heading + turns * 2.0 * PI, t),
            curvature: lerp(a.curvature, b.curvature, t),
            half_width: lerp(a.half_width, b.half_width, t),
            bank: lerp(a.bank, b.bank, t),
            paving: a.paving.lerp(b.paving, t),
            kerb: lerp(a.kerb, b.kerb, t),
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
        let count = self.points.len();
        let pieces = if self.course.goes_round() {
            [Some((nearest + count - 1) % count), Some(nearest)]
        } else {
            [
                nearest.checked_sub(1),
                Some(nearest).filter(|i| i + 1 < count),
            ]
        };
        let (_, s, side) = pieces
            .into_iter()
            .flatten()
            .map(|i| {
                let a = flat(self.points[i].pos);
                let ab = flat(self.points[(i + 1) % count].pos) - a;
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
        let mut ground = self.land(x, z);
        ground.cover = self.cover(&ground, x, z);
        if let Some(lake) = &self.lake {
            let reach = lake.radius * 1.17 + SHORE;
            if lake.centre.distance_squared(Vec2::new(x, z)) < reach * reach {
                let outside = lake.outside(x, z);
                let bank = smoothstep(0.0, SHORE, outside);
                let bed = lake.level + 0.12 - 1.9 * smoothstep(1.5, -14.0, outside);
                ground.height = lerp(bed, ground.height, bank);
                ground.lake = smoothstep(0.0, -5.0, outside);
                if self.season == Season::Winter && outside < 0.0 {
                    ground.height = ground.height.max(lake.level);
                }
            }
        }
        ground
    }

    /// Puddles on the road in spring; drifts of leaves in autumn.
    fn cover(&self, ground: &Ground, x: f32, z: f32) -> f32 {
        let (edge, distance) = (ground.half_width, ground.distance);
        match self.season {
            Season::Spring => {
                let hollow = self.hills.at(x / 5.5 + 300.0, z / 5.5);
                smoothstep(0.2, 0.42, hollow) * smoothstep(edge + 0.2, edge - 0.9, distance)
            }
            Season::Autumn => {
                // Traffic blows leaves to the sides of the road.
                let swept = smoothstep(edge + 0.6, edge - 1.6, distance);
                let drift = self.hills.fbm(x / 13.0 + 300.0, z / 13.0, 2);
                0.95 * smoothstep(-0.3, 0.4, drift - 0.2 * swept)
            }
            Season::Summer | Season::Winter => 0.0,
        }
    }

    /// The ground as it is without the lake.
    fn land(&self, x: f32, z: f32) -> Ground {
        if let Some(city) = &self.city {
            let at = Vec2::new(x, z);
            let course = self.locate(x, z).map_or(ROAD_REACH, |(_, side)| side.abs());
            return Ground {
                height: 0.0,
                distance: course.min(city.to_street(at)),
                half_width: HALF_STREET,
                paving: Paving {
                    tarmac: 1.0,
                    ..Paving::default()
                },
                kerb: 0.0,
                cover: 0.0,
                lake: 0.0,
                season: self.season,
                city: true,
            };
        }
        let hill = self.course.relief() * hill_height(&self.hills, x, z);
        let wild = Ground {
            height: hill + self.undergrowth(x, z),
            distance: ROAD_REACH,
            half_width: 4.0,
            paving: Paving::default(),
            kerb: 0.0,
            cover: 0.0,
            lake: 0.0,
            season: self.season,
            city: false,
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
        // A ditch, or in winter the bank left by the snow plough.
        let edge_height = match self.season {
            Season::Winter => 0.42,
            _ => -0.22,
        };
        let away = smoothstep(edge + 1.5, 20.0, distance);
        Ground {
            height: lerp(road, hill, away) + edge_height * ditch + self.undergrowth(x, z) * away,
            distance,
            half_width: edge,
            paving: point.paving,
            kerb: point.kerb,
            cover: 0.0,
            lake: 0.0,
            season: self.season,
            city: false,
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

/// Moving average of something that goes round.
fn blur_round(values: &[f32], radius: usize) -> Vec<f32> {
    let count = values.len();
    let around = 2 * radius + 1;
    (0..count)
        .map(|i| {
            let window = (0..around).map(|k| values[(i + count + k - radius) % count]);
            window.sum::<f32>() / around as f32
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
fn comes_too_close(path: &[(Vec2, f32)], closed: bool) -> bool {
    const STRIDE: usize = 2;
    const SAME_CORNER: usize = 30;
    const SEPARATE: usize = 100;
    (0..path.len()).step_by(STRIDE).any(|i| {
        (i + SAME_CORNER..path.len()).step_by(STRIDE).any(|j| {
            let mut apart = j - i;
            if closed {
                apart = apart.min(path.len() - apart);
                if apart < SAME_CORNER {
                    return false;
                }
            }
            let limit: f32 = if apart < SEPARATE { 23.0 } else { 34.0 };
            path[i].0.distance_squared(path[j].0) < limit * limit
        })
    })
}

/// Splits the stage into sections of different surfaces with soft joins.
/// Gravel, dirt and sand by turns, for a road that may go round.
fn paint_loose(path: &[(Vec2, f32)], seed: u32) -> Vec<Paving> {
    let patches = Noise::new(seed ^ 0x5A2D);
    path.iter()
        .map(|(place, _)| {
            let kind = patches.at(place.x / 85.0, place.y / 85.0);
            Paving {
                dirt: smoothstep(0.02, 0.16, kind),
                sand: smoothstep(-0.12, -0.26, kind),
                ..Paving::default()
            }
        })
        .collect()
}

fn paint_surfaces(count: usize, seed: u32, rng: &mut Rng) -> Vec<Paving> {
    // Picks between similar surfaces apart from the rest, so that the road's
    // course does not depend on it.
    let mut kinds = Rng::stream(seed, 0x5A2D);
    let mut shares = [(); 4].map(|()| vec![0.0; count]);
    let mut i = (rng.range(250.0, 500.0) / STEP) as usize;
    while i < count {
        let length = (rng.range(180.0, 420.0) / STEP) as usize;
        let hard = rng.chance(0.45);
        let rarer = kinds.chance(0.42);
        let end = (i + length).min(count);
        shares[usize::from(!hard) * 2 + usize::from(rarer)][i..end].fill(1.0);
        i = end + (rng.range(250.0, 600.0) / STEP) as usize;
    }
    let [tarmac, cobbles, dirt, sand] = shares;
    let hard = [blur(&tarmac, 2), blur(&cobbles, 2)];
    let loose = [blur(&dirt, 5), blur(&sand, 5)];
    (0..count)
        .map(|i| Paving {
            tarmac: hard[0][i],
            cobbles: hard[1][i],
            dirt: loose[0][i],
            sand: loose[1][i],
        })
        .collect()
}
