//! Where trees, grass and signs stand.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use crate::noise::Noise;
use crate::rng::Rng;
use crate::smoothstep;
use crate::track::{NoteKind, STEP, Season, Track};

/// How far from the road trees are placed.
pub const FOREST_DEPTH: f32 = 90.0;
pub const TREE_VARIANTS: usize = 3;

const TREE_SPACING: f32 = 5.0;
const TREE_CLEARANCE: f32 = 2.6;
const GRASS_SPACING: f32 = 1.1;
const GRASS_REACH: f32 = 15.0;
const OBSTACLE_CELL: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Species {
    Spruce,
    Oak,
    Birch,
    Cherry,
}

impl Species {
    pub const ALL: [Species; 4] = [
        Species::Spruce,
        Species::Oak,
        Species::Birch,
        Species::Cherry,
    ];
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

/// Arrow board on the outside of a tight corner.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub pos: Vec3,
    /// Direction the board faces, as a turn about Y.
    pub turn: f32,
    pub points_right: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObstacleKind {
    /// Stops the car.
    Solid,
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
    pub grass: Vec<Plant>,
    pub flowers: Vec<Plant>,
    pub signs: Vec<Sign>,
    obstacles: Vec<Obstacle>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    density: Noise,
}

impl Scenery {
    pub fn generate(track: &Track) -> Scenery {
        let mut rng = Rng::stream(track.seed, 0x7EE5);
        let mut scenery = Scenery {
            trees: Vec::new(),
            grass: Vec::new(),
            flowers: Vec::new(),
            signs: Vec::new(),
            obstacles: Vec::new(),
            grid: HashMap::new(),
            density: Noise::new(rng.next_u64() as u32),
        };
        scenery.place_signs(track);
        scenery.plant_trees(track, &mut rng);
        scenery.plant_grass(track, &mut rng);
        scenery
    }

    /// How wooded a spot is: 0 is a clearing, 1 is thick forest.
    pub fn forest(&self, x: f32, z: f32) -> f32 {
        smoothstep(-0.35, 0.15, self.density.fbm(x / 120.0, z / 120.0, 2))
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
            let (points_right, outside) = match note.kind {
                NoteKind::Right(1..=3) => (true, -1.0),
                NoteKind::Left(1..=3) => (false, 1.0),
                _ => continue,
            };
            for t in [0.4, 0.7] {
                let point = track.at(note.start + (note.end - note.start) * t);
                let pos = point.pos + point.right() * outside * (point.half_width + 1.9);
                let pos = pos.with_y(track.height(pos.x, pos.z));
                let approach = track.at(note.start - 25.0).pos;
                let to_driver = approach - pos;
                self.add_obstacle(Obstacle {
                    centre: Vec2::new(pos.x, pos.z),
                    radius: 0.35,
                    kind: ObstacleKind::Sign(self.signs.len()),
                });
                self.signs.push(Sign {
                    pos,
                    turn: libm::atan2f(to_driver.x, to_driver.z),
                    points_right,
                });
            }
        }
    }

    fn plant_trees(&mut self, track: &Track, rng: &mut Rng) {
        let mix = Noise::new(rng.next_u64() as u32);
        for spot in spots_near_road(track, FOREST_DEPTH, TREE_SPACING) {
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
                || ground.distance < ground.half_width + TREE_CLEARANCE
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
        for spot in spots_near_road(track, GRASS_REACH, GRASS_SPACING) {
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
}

fn cell(x: f32, z: f32) -> (i32, i32) {
    (
        (x / OBSTACLE_CELL).floor() as i32,
        (z / OBSTACLE_CELL).floor() as i32,
    )
}

/// Grid positions within `reach` of the road, in a fixed order.
fn spots_near_road(track: &Track, reach: f32, spacing: f32) -> Vec<Vec2> {
    let cells = (reach / spacing).ceil() as i32;
    let mut spots = std::collections::BTreeSet::new();
    let every = ((spacing.max(4.0)) / STEP) as usize;
    for point in track.points.iter().step_by(every) {
        let (cx, cz) = (
            (point.pos.x / spacing).round() as i32,
            (point.pos.z / spacing).round() as i32,
        );
        for dx in -cells..=cells {
            for dz in -cells..=cells {
                if dx * dx + dz * dz <= cells * cells {
                    spots.insert((cx + dx, cz + dz));
                }
            }
        }
    }
    spots
        .into_iter()
        .map(|(x, z)| Vec2::new(x as f32, z as f32) * spacing)
        .collect()
}
