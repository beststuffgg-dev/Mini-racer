//! Where trees, grass and signs stand.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use crate::city::{City, HALF_STREET};
use crate::noise::Noise;
use crate::rng::Rng;
use crate::rock::{self, Rock};
use crate::smoothstep;
use crate::track::{Course, NoteKind, STEP, Season, Track};

/// How far from the road trees are placed.
pub const FOREST_DEPTH: f32 = 90.0;
pub const TREE_VARIANTS: usize = 3;
/// How far from the road the woods carry on behind those, just to look at.
const BACKDROP_DEPTH: f32 = 300.0;
const BACKDROP_SPACING: f32 = 8.0;

const TREE_SPACING: f32 = 5.0;
const TREE_CLEARANCE: f32 = 2.6;
const GRASS_SPACING: f32 = 1.1;
const GRASS_REACH: f32 = 15.0;
/// Larger, sparser tufts further out, up to where the car can stray.
const ROUGH_SPACING: f32 = 2.4;
const ROUGH_REACH: f32 = 62.0;
const SHRUB_REACH: f32 = 42.0;
const SHRUB_SPACING: f32 = 2.1;
const ROCK_REACH: f32 = 46.0;
const ROCK_SPACING: f32 = 2.6;
const OBSTACLE_CELL: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Spruce,
    Oak,
    Birch,
    Cherry,
    Pine,
    Poplar,
}

impl Species {
    pub const ALL: [Species; 6] = [
        Species::Spruce,
        Species::Oak,
        Species::Birch,
        Species::Cherry,
        Species::Pine,
        Species::Poplar,
    ];

    /// Has needles, which it keeps in winter.
    pub fn evergreen(self) -> bool {
        matches!(self, Species::Spruce | Species::Pine)
    }
}

/// Low plants. They bend out of the way, but bushes hold a car back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shrub {
    Bush,
    Fern,
    Heather,
    /// Stands in shallow water.
    Reed,
}

impl Shrub {
    pub const ALL: [Shrub; 4] = [Shrub::Bush, Shrub::Fern, Shrub::Heather, Shrub::Reed];
}

#[derive(Clone, Copy, Debug)]
pub struct Plant {
    pub pos: Vec3,
    pub turn: f32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub species: Species,
    pub variant: usize,
    pub plant: Plant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// Arrows on the outside of a tight corner.
    Left,
    Right,
    /// Closes a street.
    Barrier,
}

/// Something light that stands beside the road.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub pos: Vec3,
    /// Direction the board faces, as a turn about Y.
    pub turn: f32,
    pub board: Board,
}

/// A street lamp, leaning out over the road.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub foot: Vec2,
    /// Which way its arm points.
    pub out: Vec2,
    /// Old lamps are orange.
    pub warm: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObstacleKind {
    /// Stops the car.
    Solid,
    /// Slows the car once and is flattened; holds its number among the shrubs.
    Bush(usize),
    /// Breaks off when hit; holds the sign's index.
    Sign(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub centre: Vec2,
    pub radius: f32,
    pub kind: ObstacleKind,
}

pub struct Scenery {
    pub trees: Vec<Tree>,
    /// Trees too far from the road to ever reach. Nothing can hit them.
    pub backdrop: Vec<Tree>,
    pub grass: Vec<Plant>,
    pub flowers: Vec<Plant>,
    pub shrubs: Vec<(Shrub, Plant)>,
    /// Each with the number of its shape.
    pub rocks: Vec<(Rock, usize, Plant)>,
    pub signs: Vec<Sign>,
    pub lamps: Vec<Lamp>,
    obstacles: Vec<Obstacle>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    density: Noise,
    /// Where one kind of tree gives way to another.
    stands: Noise,
}

impl Scenery {
    pub fn generate(track: &Track) -> Scenery {
        let mut rng = Rng::stream(track.seed, 0x7EE5);
        let mut scenery = Scenery {
            trees: Vec::new(),
            backdrop: Vec::new(),
            grass: Vec::new(),
            flowers: Vec::new(),
            shrubs: Vec::new(),
            rocks: Vec::new(),
            signs: Vec::new(),
            lamps: Vec::new(),
            obstacles: Vec::new(),
            grid: HashMap::new(),
            density: Noise::new(rng.next_u64() as u32),
            stands: Noise::new(track.seed ^ 0x51A9),
        };
        scenery.place_signs(track);
        if let Some(city) = &track.city {
            scenery.furnish(track, city, &mut rng);
            return scenery;
        }
        scenery.plant_trees(track, &mut rng);
        scenery.plant_grass(track, &mut rng);
        scenery.plant_rough(track, &mut rng);
        scenery.plant_backdrop(track, &mut rng);
        scenery.plant_shrubs(track);
        scenery.plant_reeds(track);
        scenery.strew_rocks(track);
        scenery
    }

    /// How wooded a spot is: 0 is a clearing, 1 is thick forest.
    pub fn forest(&self, x: f32, z: f32) -> f32 {
        smoothstep(-0.35, 0.15, self.density.fbm(x / 120.0, z / 120.0, 2))
    }

    /// The same plants with nothing to run into.
    pub fn without_obstacles(mut self) -> Self {
        self.obstacles.clear();
        self.grid.clear();
        self
    }

    /// Pines and poplars grow in stands of their own, in place of others.
    fn local_kind(&self, usual: Species, x: f32, z: f32) -> Species {
        let stand = self.stands.at(x / 170.0, z / 170.0);
        match usual {
            Species::Spruce if stand > 0.08 => Species::Pine,
            Species::Birch if stand < -0.1 => Species::Poplar,
            _ => usual,
        }
    }

    pub fn obstacles_near(&self, x: f32, z: f32) -> impl Iterator<Item = &Obstacle> {
        let (cx, cz) = cell(x, z);
        (-1..=1)
            .flat_map(move |dx| (-1..=1).map(move |dz| (cx + dx, cz + dz)))
            .filter_map(|key| self.grid.get(&key))
            .flatten()
            .map(|&i| &self.obstacles[i as usize])
    }

    fn add_obstacle(&mut self, obstacle: Obstacle) {
        let index = self.obstacles.len() as u32;
        self.obstacles.push(obstacle);
        self.grid
            .entry(cell(obstacle.centre.x, obstacle.centre.y))
            .or_default()
            .push(index);
    }

    fn place_signs(&mut self, track: &Track) {
        for note in &track.notes {
            let (board, outside) = match note.kind {
                NoteKind::Right(1..=3) => (Board::Right, -1.0),
                NoteKind::Left(1..=3) => (Board::Left, 1.0),
                _ => continue,
            };
            for t in [0.4, 0.7] {
                let point = track.at(note.start + (note.end - note.start) * t);
                let pos = point.pos + point.right() * outside * (point.half_width + 1.9);
                let pos = pos.with_y(track.height(pos.x, pos.z));
                let approach = track.at(note.start - 25.0).pos;
                let to_driver = approach - pos;
                self.add_sign(Sign {
                    pos,
                    turn: libm::atan2f(to_driver.x, to_driver.z),
                    board,
                });
            }
        }
    }

    fn add_sign(&mut self, sign: Sign) {
        self.add_obstacle(Obstacle {
            centre: Vec2::new(sign.pos.x, sign.pos.z),
            radius: match sign.board {
                Board::Left | Board::Right => 0.35,
                Board::Barrier => 0.9,
            },
            kind: ObstacleKind::Sign(self.signs.len()),
        });
        self.signs.push(sign);
    }

    /// Puts barriers, lamps and trees in the streets.
    fn furnish(&mut self, track: &Track, city: &City, rng: &mut Rng) {
        const APART: f32 = 26.0;
        for closure in &city.closures {
            for i in 0..5 {
                let across = closure.inward.perp() * (i as f32 - 2.0) * 2.5;
                let at = closure.at + across;
                self.add_sign(Sign {
                    pos: Vec3::new(at.x, 0.0, at.y),
                    turn: libm::atan2f(closure.inward.x, closure.inward.y) + rng.range(-0.12, 0.12),
                    board: Board::Barrier,
                });
            }
        }
        for (from, to) in city.stretches() {
            let ahead = (to - from).normalize();
            let length = from.distance(to);
            // Clear of the junctions at both ends.
            let count = ((length - 32.0) / APART) as usize + 1;
            let first = (length - (count - 1) as f32 * APART) / 2.0;
            let (warm, leafy) = (rng.chance(0.55), rng.chance(0.4));
            let species = [Species::Cherry, Species::Birch, Species::Oak][rng.below(3)];
            for i in 0..2 * count - 1 {
                let middle = from + ahead * (first + i as f32 * APART / 2.0);
                let side = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
                let out = ahead.perp() * side;
                let (roll, turn) = (rng.unit(), rng.range(0.0, std::f32::consts::TAU));
                let (variant, size) = (rng.below(TREE_VARIANTS), rng.unit());
                let tree = i % 2 == 1;
                let foot = middle - out * (HALF_STREET + if tree { 1.3 } else { 0.7 });
                let road = track.locate(foot.x, foot.y);
                if road.is_some_and(|(_, side)| side.abs() < HALF_STREET + 0.5) {
                    // The race cuts the corner here.
                    continue;
                }
                if tree {
                    if leafy && roll < 0.75 {
                        self.plant_street_tree(foot, species, variant, turn, 0.5 + 0.16 * size);
                    }
                    continue;
                }
                self.lamps.push(Lamp { foot, out, warm });
                self.add_obstacle(Obstacle {
                    centre: foot,
                    radius: 0.14,
                    kind: ObstacleKind::Solid,
                });
            }
        }
    }

    fn plant_street_tree(
        &mut self,
        at: Vec2,
        species: Species,
        variant: usize,
        turn: f32,
        scale: f32,
    ) {
        self.trees.push(Tree {
            species,
            variant,
            plant: Plant {
                pos: Vec3::new(at.x, -0.05, at.y),
                turn,
                scale,
            },
        });
        self.add_obstacle(Obstacle {
            centre: at,
            radius: 0.24 * scale,
            kind: ObstacleKind::Solid,
        });
    }

    fn plant_trees(&mut self, track: &Track, rng: &mut Rng) {
        let mix = Noise::new(rng.next_u64() as u32);
        // Racing side by side needs somewhere to go wrong.
        let clearance = match track.course {
            Course::Stage => TREE_CLEARANCE,
            _ => TREE_CLEARANCE + 4.0,
        };
        for (spot, _) in spots_near_road(track, FOREST_DEPTH, TREE_SPACING) {
            let x = spot.x + rng.range(-0.45, 0.45) * TREE_SPACING;
            let z = spot.y + rng.range(-0.45, 0.45) * TREE_SPACING;
            let roll = rng.unit();
            let (variant, turn, size) = (
                rng.below(TREE_VARIANTS),
                rng.range(0.0, std::f32::consts::TAU),
                rng.unit(),
            );
            let forest = self.forest(x, z);
            let ground = track.ground(x, z);
            // Keep the roadside of the lake open enough to see it.
            let shore = track.lake.map_or(f32::MAX, |lake| lake.outside(x, z));
            if roll > 0.03 + 0.55 * forest * smoothstep(1.0, 16.0, shore)
                || shore < 2.0
                || ground.distance < ground.half_width + clearance
                || self
                    .obstacles_near(x, z)
                    .any(|o| o.centre.distance(Vec2::new(x, z)) < 2.2)
            {
                continue;
            }
            let oaks = smoothstep(-0.25, 0.3, mix.at(x / 80.0, z / 80.0));
            // Birches like the lake and cherries the light of the wood's edge.
            let birches = 0.12 + 0.5 * smoothstep(40.0, 8.0, shore);
            let cherries = 0.05 + 0.3 * (1.0 - forest);
            let species = if rng.chance(cherries) {
                Species::Cherry
            } else if rng.chance(birches) {
                Species::Birch
            } else if rng.chance(0.12 + 0.6 * oaks) {
                Species::Oak
            } else {
                Species::Spruce
            };
            let species = self.local_kind(species, x, z);
            let scale = 0.7 + 0.55 * size;
            self.trees.push(Tree {
                species,
                variant,
                plant: Plant {
                    pos: Vec3::new(x, ground.height - 0.08, z),
                    turn,
                    scale,
                },
            });
            self.add_obstacle(Obstacle {
                centre: Vec2::new(x, z),
                radius: 0.24 * scale,
                kind: ObstacleKind::Solid,
            });
        }
    }

    fn plant_grass(&mut self, track: &Track, rng: &mut Rng) {
        for (spot, _) in spots_near_road(track, GRASS_REACH, GRASS_SPACING) {
            let x = spot.x + rng.range(-0.5, 0.5) * GRASS_SPACING;
            let z = spot.y + rng.range(-0.5, 0.5) * GRASS_SPACING;
            let (roll, turn, size) = (
                rng.unit(),
                rng.range(0.0, std::f32::consts::TAU),
                rng.unit(),
            );
            let ground = track.ground(x, z);
            let from_edge = ground.distance - ground.half_width;
            if from_edge < 0.35 || ground.distance >= GRASS_REACH || ground.lake > 0.0 {
                continue;
            }
            let patches = 0.55 + 0.45 * self.density.at(x / 7.0, z / 7.0);
            let shade = 1.0 - 0.65 * self.forest(x, z) * smoothstep(3.0, 9.0, from_edge);
            // Only the tallest stalks stand out of the snow.
            let showing = match track.season {
                Season::Spring | Season::Summer => 1.0,
                Season::Autumn => 0.8,
                Season::Winter => 0.16 * smoothstep(1.6, 3.5, from_edge),
            };
            if roll > patches * shade * showing {
                continue;
            }
            // Flowers grow in drifts out in the light.
            let meadow = smoothstep(0.0, 0.5, self.density.at(z / 11.0 + 50.0, x / 11.0)) * shade;
            let blooms = match track.season {
                Season::Spring => 0.5 * meadow,
                Season::Summer => 0.12 * meadow,
                Season::Autumn | Season::Winter => 0.0,
            };
            let plants = if (turn * 97.0).fract() < blooms {
                &mut self.flowers
            } else {
                &mut self.grass
            };
            plants.push(Plant {
                pos: Vec3::new(x, ground.height - 0.03, z),
                turn,
                // Shorter right beside the road.
                scale: (0.55 + 0.75 * size) * (0.55 + 0.45 * smoothstep(0.3, 2.5, from_edge)),
            });
        }
    }

    /// Grass beyond the verge, thinning out where only the woods are left.
    fn plant_rough(&mut self, track: &Track, rng: &mut Rng) {
        let growing = match track.season {
            Season::Spring | Season::Summer => 0.75,
            Season::Autumn => 0.6,
            Season::Winter => 0.12,
        };
        for (spot, away) in spots_near_road(track, ROUGH_REACH, ROUGH_SPACING) {
            let x = spot.x + rng.range(-0.5, 0.5) * ROUGH_SPACING;
            let z = spot.y + rng.range(-0.5, 0.5) * ROUGH_SPACING;
            let (roll, turn, size) = (
                rng.unit(),
                rng.range(0.0, std::f32::consts::TAU),
                rng.unit(),
            );
            let share = smoothstep(GRASS_REACH - 3.0, GRASS_REACH + 2.0, away)
                * smoothstep(ROUGH_REACH, ROUGH_REACH - 20.0, away);
            if roll > growing * share * (1.0 - 0.6 * self.forest(x, z)) {
                continue;
            }
            let ground = track.ground(x, z);
            if ground.lake > 0.0 || ground.distance < GRASS_REACH {
                continue;
            }
            self.grass.push(Plant {
                pos: Vec3::new(x, ground.height - 0.05, z),
                turn,
                scale: 1.0 + 0.8 * size,
            });
        }
    }

    fn plant_backdrop(&mut self, track: &Track, rng: &mut Rng) {
        for (spot, away) in spots_near_road(track, BACKDROP_DEPTH, BACKDROP_SPACING) {
            let x = spot.x + rng.range(-0.45, 0.45) * BACKDROP_SPACING;
            let z = spot.y + rng.range(-0.45, 0.45) * BACKDROP_SPACING;
            let (roll, kind, size) = (rng.unit(), rng.unit(), rng.unit());
            let (variant, turn) = (
                rng.below(TREE_VARIANTS),
                rng.range(0.0, std::f32::consts::TAU),
            );
            if away < FOREST_DEPTH || roll > 0.05 + 0.75 * self.forest(x, z) {
                continue;
            }
            if track.lake.is_some_and(|lake| lake.outside(x, z) < 3.0) {
                continue;
            }
            self.backdrop.push(Tree {
                species: self.local_kind(
                    match kind {
                        k if k < 0.55 => Species::Spruce,
                        k if k < 0.85 => Species::Oak,
                        _ => Species::Birch,
                    },
                    x,
                    z,
                ),
                variant,
                plant: Plant {
                    pos: Vec3::new(x, track.height(x, z) - 0.3, z),
                    turn,
                    scale: 0.85 + 0.55 * size,
                },
            });
        }
    }

    /// Bushes at the wood's edge, ferns below the trees, heather in the open.
    fn plant_shrubs(&mut self, track: &Track) {
        let mut rng = Rng::stream(track.seed, 0x5B2B);
        for (spot, _) in spots_near_road(track, SHRUB_REACH, SHRUB_SPACING) {
            let x = spot.x + rng.range(-0.5, 0.5) * SHRUB_SPACING;
            let z = spot.y + rng.range(-0.5, 0.5) * SHRUB_SPACING;
            let (roll, turn, size) = (
                rng.unit(),
                rng.range(0.0, std::f32::consts::TAU),
                rng.unit(),
            );
            let ground = track.ground(x, z);
            let from_edge = ground.distance - ground.half_width;
            if from_edge < 1.3 || ground.lake > 0.0 {
                continue;
            }
            let forest = self.forest(x, z);
            let bushes = 0.2 * smoothstep(0.1, 0.4, forest) * smoothstep(1.0, 0.6, forest);
            let bushes = (0.03 + bushes) * smoothstep(2.2, 5.0, from_edge);
            // Both of these grow in patches.
            let patch = self.stands.at(x / 16.0, z / 16.0 + 40.0);
            let ferns = 0.9 * smoothstep(0.5, 0.9, forest) * smoothstep(-0.05, 0.12, patch);
            let heather = 0.95 * smoothstep(0.55, 0.15, forest) * smoothstep(0.02, 0.14, -patch);
            // Snow buries everything small.
            let small = f32::from(u8::from(track.season != Season::Winter));
            let shrub = match roll {
                r if r < bushes => Shrub::Bush,
                r if r < bushes + ferns * small => Shrub::Fern,
                r if r < bushes + (ferns + heather) * small => Shrub::Heather,
                _ => continue,
            };
            let scale = 0.8 + 0.8 * size;
            if shrub == Shrub::Bush {
                self.add_obstacle(Obstacle {
                    centre: Vec2::new(x, z),
                    radius: 0.6 * scale,
                    kind: ObstacleKind::Bush(self.shrubs.len()),
                });
            }
            let pos = Vec3::new(x, ground.height - 0.05, z);
            self.shrubs.push((shrub, Plant { pos, turn, scale }));
        }
    }

    /// Rocks lie in fields of their own, where the soil is thin. Stones reach up
    /// to the road.
    fn strew_rocks(&mut self, track: &Track) {
        let mut rng = Rng::stream(track.seed, 0x50C4);
        // As for the trees.
        let clearance = match track.course {
            Course::Stage => TREE_CLEARANCE,
            _ => TREE_CLEARANCE + 4.0,
        };
        for (spot, _) in spots_near_road(track, ROCK_REACH, ROCK_SPACING) {
            let x = spot.x + rng.range(-0.5, 0.5) * ROCK_SPACING;
            let z = spot.y + rng.range(-0.5, 0.5) * ROCK_SPACING;
            let (roll, size) = (rng.unit(), rng.unit());
            let turn = rng.range(0.0, std::f32::consts::TAU);
            let variant = rng.below(rock::VARIANTS);
            let field = smoothstep(0.0, 0.3, self.stands.at(x / 34.0 + 7.0, z / 34.0));
            let large = 0.012 + 0.13 * field;
            if roll > large + 0.05 + 0.3 * field {
                continue;
            }
            let ground = track.ground(x, z);
            let from_edge = ground.distance - ground.half_width;
            if ground.lake > 0.0 || from_edge < 0.5 {
                continue;
            }
            let kind = match roll {
                r if r > large => Rock::Stones,
                r if r > large * 0.6 => Rock::Slab,
                _ => Rock::Boulder,
            };
            if kind == Rock::Stones && from_edge > 15.0 {
                // Nobody would see them.
                continue;
            }
            // Most are small, and the largest lie further out.
            let scale = match kind {
                Rock::Stones => 0.8 + 0.7 * size,
                _ => 0.7 + (0.8 + 2.0 * smoothstep(4.0, 16.0, from_edge)) * size * size,
            };
            let place = Vec2::new(x, z);
            if kind != Rock::Stones
                && (from_edge < clearance + scale
                    || self
                        .obstacles_near(x, z)
                        .any(|o| o.centre.distance(place) < o.radius + scale))
            {
                continue;
            }
            let along = Vec2::new(libm::cosf(turn), -libm::sinf(turn));
            for (out, radius) in kind.footprint() {
                self.add_obstacle(Obstacle {
                    centre: place + along * *out * scale,
                    radius: radius * scale,
                    kind: ObstacleKind::Solid,
                });
            }
            let pos = Vec3::new(x, ground.height, z);
            self.rocks.push((kind, variant, Plant { pos, turn, scale }));
        }
    }

    /// Reeds along parts of the shore.
    fn plant_reeds(&mut self, track: &Track) {
        let Some(lake) = track.lake else {
            return;
        };
        let mut rng = Rng::stream(track.seed, 0x4EED);
        for _ in 0..(lake.radius * 34.0) as usize {
            let angle = rng.range(0.0, std::f32::consts::TAU);
            let out = Vec2::new(libm::cosf(angle), libm::sinf(angle));
            let at = lake.centre + out * (lake.shore(angle) + rng.range(-4.5, 0.6));
            let (turn, size) = (rng.range(0.0, std::f32::consts::TAU), rng.unit());
            if self.stands.at(at.x / 13.0 + 90.0, at.y / 13.0) < -0.02 {
                continue;
            }
            let pos = Vec3::new(at.x, track.height(at.x, at.y).max(lake.level - 0.5), at.y);
            let scale = 0.8 + 0.5 * size;
            self.shrubs.push((Shrub::Reed, Plant { pos, turn, scale }));
        }
    }
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    (
        (x / OBSTACLE_CELL).floor() as i32,
        (z / OBSTACLE_CELL).floor() as i32,
    )
}

/// Grid positions within `reach` of the road, in a fixed order, each with its
/// rough distance to the road.
fn spots_near_road(track: &Track, reach: f32, spacing: f32) -> Vec<(Vec2, f32)> {
    let cells = (reach / spacing).ceil() as i32;
    let every = (spacing.max(4.0) / STEP) as usize;
    let on_grid = |p: Vec3| {
        let spot = (p / spacing).round().as_ivec3();
        (spot.x, spot.z)
    };
    let (mut low, mut high) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
    for point in &track.points {
        let (x, z) = on_grid(point.pos);
        low = (low.0.min(x - cells), low.1.min(z - cells));
        high = (high.0.max(x + cells), high.1.max(z + cells));
    }
    // Squared distance to the road for every spot of the grid.
    let deep = (high.1 - low.1 + 1) as usize;
    let mut nearest = vec![i32::MAX; (high.0 - low.0 + 1) as usize * deep];
    for point in track.points.iter().step_by(every) {
        let (cx, cz) = on_grid(point.pos);
        for dx in -cells..=cells {
            for dz in -cells..=cells {
                let away = dx * dx + dz * dz;
                if away <= cells * cells {
                    let i = (cx + dx - low.0) as usize * deep + (cz + dz - low.1) as usize;
                    nearest[i] = nearest[i].min(away);
                }
            }
        }
    }
    nearest
        .iter()
        .enumerate()
        .filter(|(_, away)| **away < i32::MAX)
        .map(|(i, away)| {
            let (x, z) = (low.0 + (i / deep) as i32, low.1 + (i % deep) as i32);
            (
                Vec2::new(x as f32, z as f32) * spacing,
                (*away as f32).sqrt() * spacing,
            )
        })
        .collect()
}
