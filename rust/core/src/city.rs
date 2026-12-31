//! A city of straight streets, and a race course round some of its blocks.

use std::collections::BTreeSet;

use glam::Vec2;

use crate::rng::Rng;

/// From the middle of a street to its kerb.
pub const HALF_STREET: f32 = 6.5;
/// Between the kerb and the buildings.
pub const PAVEMENT: f32 = 4.5;
/// From the middle of a street to the buildings.
const TO_WALL: f32 = HALF_STREET + PAVEMENT;
/// Blocks across the part that is raced through.
const RACED: usize = 4;
/// Rows of blocks round that part, to look at.
const AROUND: usize = 2;
const ACROSS: usize = RACED + 2 * AROUND;
/// How much of its corners every block lacks, measured along its sides.
const LEAST_CUT: f32 = 2.6;

/// The built part of the ground between four streets.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub centre: Vec2,
    pub half: Vec2,
    /// How much is cut off each corner, by [`corner`].
    pub cuts: [f32; 4],
}

/// Number of the corner that lies this way from the middle of a block.
pub fn corner(way: Vec2) -> usize {
    usize::from(way.x > 0.0) + 2 * usize::from(way.y > 0.0)
}

/// Which way from the middle of a block a corner lies.
pub fn towards(corner: usize) -> Vec2 {
    let sign = |bit: usize| if corner & bit != 0 { 1.0 } else { -1.0 };
    Vec2::new(sign(1), sign(2))
}

impl Block {
    /// How far outside the walls a spot is, negative inside, and the way out.
    pub fn outside(&self, at: Vec2) -> (f32, Vec2) {
        let from = at - self.centre;
        let sign = Vec2::new(1f32.copysign(from.x), 1f32.copysign(from.y));
        let past = from.abs() - self.half;
        let cut = self.cuts[corner(sign)];
        let slanted = (past.x + past.y + cut) * std::f32::consts::FRAC_1_SQRT_2;
        if slanted > past.x.max(past.y) {
            (slanted, sign * std::f32::consts::FRAC_1_SQRT_2)
        } else if past.x > past.y {
            (past.x, Vec2::new(sign.x, 0.0))
        } else {
            (past.y, Vec2::new(0.0, sign.y))
        }
    }

    /// The walls' corners, in order round the block, two at each cut.
    pub fn outline(&self) -> [Vec2; 8] {
        let at = |way: Vec2, inset: Vec2| self.centre + way * (self.half - inset);
        let mut outline = [Vec2::ZERO; 8];
        for (i, number) in [0, 1, 3, 2].into_iter().enumerate() {
            let (way, cut) = (towards(number), self.cuts[number]);
            let (along_z, along_x) = (Vec2::new(0.0, cut), Vec2::new(cut, 0.0));
            let first = if i % 2 == 0 { along_z } else { along_x };
            let second = if i % 2 == 0 { along_x } else { along_z };
            outline[2 * i] = at(way, first);
            outline[2 * i + 1] = at(way, second);
        }
        outline
    }
}

/// The middle of a street's mouth that is closed for the race, and the way
/// from there to the junction.
#[derive(Clone, Copy, Debug)]
pub struct Closure {
    pub at: Vec2,
    pub inward: Vec2,
}

#[derive(Clone, Debug)]
pub struct City {
    /// Middle of each street that runs along z, and along x.
    pub streets: [Vec<f32>; 2],
    pub blocks: Vec<Block>,
    pub closures: Vec<Closure>,
}

/// A city and the course through it, not yet drawn as a road.
pub struct Plan {
    pub city: City,
    /// Where the course's straights would meet, and how round each corner is.
    pub corners: Vec<(Vec2, f32)>,
}

type Node = (usize, usize);

impl City {
    /// `None` when the course does not work out; try again with the next numbers.
    pub fn plan(rng: &mut Rng) -> Option<Plan> {
        let mut streets = [(); 2].map(|()| {
            let mut at = 0.0;
            let mut lines = vec![0.0];
            for _ in 0..ACROSS {
                at += rng.range(74.0, 112.0);
                lines.push(at);
            }
            lines
        });
        for lines in &mut streets {
            let middle = (lines[0] + lines[ACROSS]) / 2.0;
            lines.iter_mut().for_each(|line| *line -= middle);
        }
        let place = |(x, z): Node| Vec2::new(streets[0][x], streets[1][z]);

        let mut route = go_round(&pick_blocks(rng))?;
        if rng.chance(0.5) {
            route.reverse();
        }
        let mut cuts = vec![[LEAST_CUT; 4]; ACROSS * ACROSS];
        let mut corners = Vec::new();
        let mut closures = Vec::new();
        let count = route.len();
        for (i, &here) in route.iter().enumerate() {
            let at = place(here);
            let from = (at - place(route[(i + count - 1) % count])).normalize();
            let to = (place(route[(i + 1) % count]) - at).normalize();
            for way in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                if way.dot(-from) < 0.5 && way.dot(to) < 0.5 {
                    closures.push(Closure {
                        at: at + way * (HALF_STREET + 2.5),
                        inward: -way,
                    });
                }
            }
            if from.dot(to) > 0.5 {
                continue;
            }
            // The block that the course bends round, and how far from the
            // junction its slanted wall has to be.
            let inside = to - from;
            let wall = if rng.chance(0.3) {
                let slant = rng.range(24.0, 34.0);
                corners.push((at - from * slant, rng.range(20.0, 30.0)));
                corners.push((at + to * slant, rng.range(20.0, 30.0)));
                slant * std::f32::consts::FRAC_1_SQRT_2 + TO_WALL
            } else {
                // Any wider, and the ends of the slanted wall reach the kerb.
                let radius = if rng.chance(0.4) {
                    rng.range(24.0, 31.0)
                } else {
                    rng.range(14.5, 18.5)
                };
                corners.push((at, radius));
                radius * std::f32::consts::SQRT_2 - (radius - TO_WALL)
            };
            let cut = wall * std::f32::consts::SQRT_2 - 2.0 * TO_WALL;
            let (x, z) = (
                here.0 - usize::from(inside.x < 0.0),
                here.1 - usize::from(inside.y < 0.0),
            );
            let cuts = &mut cuts[z * ACROSS + x][corner(-inside)];
            *cuts = cuts.max(cut);
        }

        let blocks = (0..ACROSS * ACROSS)
            .map(|i| {
                let (x, z) = (i % ACROSS, i / ACROSS);
                let (low, high) = (place((x, z)), place((x + 1, z + 1)));
                Block {
                    centre: (low + high) / 2.0,
                    half: (high - low) / 2.0 - TO_WALL,
                    cuts: cuts[i],
                }
            })
            .collect();
        Some(Plan {
            city: City {
                streets,
                blocks,
                closures,
            },
            corners,
        })
    }

    /// The same city a little larger or smaller.
    pub fn scaled(mut self, by: f32) -> City {
        self.streets.iter_mut().flatten().for_each(|x| *x *= by);
        for block in &mut self.blocks {
            block.centre *= by;
            block.half = (block.half + TO_WALL) * by - TO_WALL;
        }
        self.closures.iter_mut().for_each(|c| c.at *= by);
        self
    }

    /// Distance to the middle of the nearest street.
    pub fn to_street(&self, at: Vec2) -> f32 {
        let nearest = |lines: &[f32], x: f32| {
            let away = lines.iter().map(|line| (line - x).abs());
            away.fold(f32::MAX, f32::min)
        };
        nearest(&self.streets[0], at.x).min(nearest(&self.streets[1], at.y))
    }

    /// How far outside the nearest walls a spot is, and the way out.
    pub fn to_wall(&self, at: Vec2) -> (f32, Vec2) {
        // Blocks are in rows, with a street before each.
        let find = |lines: &[f32], x: f32| {
            let after = lines.partition_point(|line| *line <= x);
            after.clamp(1, ACROSS) - 1
        };
        let (x, z) = (find(&self.streets[0], at.x), find(&self.streets[1], at.y));
        self.blocks[z * ACROSS + x].outside(at)
    }

    /// Every piece of street between two junctions, as its ends.
    pub fn stretches(&self) -> impl Iterator<Item = (Vec2, Vec2)> {
        let [xs, zs] = &self.streets;
        let along_z = xs
            .iter()
            .flat_map(|&x| zs.windows(2).map(move |z| [(x, z[0]), (x, z[1])]));
        let along_x = zs
            .iter()
            .flat_map(|&z| xs.windows(2).map(move |x| [(x[0], z), (x[1], z)]));
        along_z
            .chain(along_x)
            .map(|[a, b]| (Vec2::from(a), Vec2::from(b)))
    }
}

/// Some blocks that hang together.
fn pick_blocks(rng: &mut Rng) -> BTreeSet<Node> {
    let within = AROUND..AROUND + RACED;
    let count = 3 + rng.below(4);
    let mut picked = BTreeSet::from([(AROUND + rng.below(RACED), AROUND + rng.below(RACED))]);
    while picked.len() < count {
        let near = rng.below(picked.len());
        let (x, z) = picked.iter().copied().nth(near).unwrap_or_default();
        let next = [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)][rng.below(4)];
        if within.contains(&next.0) && within.contains(&next.1) {
            picked.insert(next);
        }
    }
    picked
}

/// The junctions passed on the way round some blocks, or `None` when that way
/// is not a single loop.
fn go_round(blocks: &BTreeSet<Node>) -> Option<Vec<Node>> {
    let mut sides = Vec::new();
    for &(x, z) in blocks {
        let round = [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)];
        let beyond = [(x, z - 1), (x + 1, z), (x, z + 1), (x - 1, z)];
        for i in 0..4 {
            if !blocks.contains(&beyond[i]) {
                sides.push((round[i], round[(i + 1) % 4]));
            }
        }
    }
    let starts: BTreeSet<Node> = sides.iter().map(|(from, _)| *from).collect();
    if starts.len() < sides.len() {
        // It touches itself at a corner.
        return None;
    }
    let first = sides.first()?.0;
    let mut route = vec![first];
    loop {
        let here = *route.last()?;
        let next = sides.iter().find(|(from, _)| *from == here)?.1;
        if next == first {
            break;
        }
        route.push(next);
    }
    // Anything left over goes round a hole.
    (route.len() == sides.len()).then_some(route)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_push_out_the_nearest_way() {
        let block = Block {
            centre: Vec2::new(10.0, 20.0),
            half: Vec2::new(30.0, 40.0),
            cuts: [2.0, 2.0, 2.0, 10.0],
        };
        let (away, out) = block.outside(Vec2::new(45.0, 20.0));
        assert_eq!((away, out), (5.0, Vec2::X));
        let (away, out) = block.outside(Vec2::new(10.0, -19.0));
        assert_eq!((away, out), (-1.0, Vec2::NEG_Y));
        // On the slanted wall of the cut corner.
        let (away, out) = block.outside(Vec2::new(35.0, 55.0));
        assert!(away.abs() < 1e-5 && out.min_element() > 0.7, "{away} {out}");
        for spot in block.outline() {
            assert!(block.outside(spot).0.abs() < 1e-4);
        }
    }
}
