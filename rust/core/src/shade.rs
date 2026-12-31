//! Shadows of trees, bushes and rocks on the ground, worked out once for the whole stage.
//! Real shadows only reach a short way from the camera; this map shows where
//! they will be beyond that, so that none appear out of nowhere.

use glam::{Vec2, Vec3, Vec3Swizzles};

use crate::rock::Rock;
use crate::scenery::{Scenery, Shrub, TREE_VARIANTS, Tree};
use crate::texture::Image;
use crate::track::Track;

/// Room around the road that the map covers.
const REACH: f32 = 100.0;
/// Spacing of the ground heights used for placing shadows.
const COARSE: f32 = 4.0;

/// One tree seen from the side: how much of the light each part stops.
pub struct Outline {
    cover: Vec<f32>,
    /// Half its width, and its height.
    extent: Vec2,
}

impl Outline {
    const WIDE: usize = 12;
    const TALL: usize = 24;

    /// `picture` is a tree's image as made by [`crate::texture::picture`].
    pub fn new(picture: &Image, extent: Vec2) -> Outline {
        let (w, h) = (picture.width / 2 / Self::WIDE, picture.height / Self::TALL);
        let cover = (0..Self::WIDE * Self::TALL)
            .map(|i| {
                let (x, y) = (i % Self::WIDE * w, i / Self::WIDE * h);
                let sum: f32 = (0..w * h)
                    .map(|k| picture.get(x + k % w, y + k / w)[3])
                    .sum();
                sum / (w * h) as f32
            })
            .collect();
        Outline { cover, extent }
    }

    /// `across` runs from -1 to 1 and `up` from 0 to 1.
    fn at(&self, across: f32, up: f32) -> f32 {
        let x = (across * 0.5 + 0.5) * Self::WIDE as f32;
        let y = (1.0 - up) * Self::TALL as f32;
        let (x, y) = (
            (x as usize).min(Self::WIDE - 1),
            (y as usize).min(Self::TALL - 1),
        );
        self.cover[y * Self::WIDE + x]
    }
}

/// Something that stands in the light.
pub struct Caster<'a> {
    foot: Vec3,
    /// Half its width, and its height.
    half: f32,
    tall: f32,
    /// Without one it is a solid half ball.
    outline: Option<&'a Outline>,
}

impl<'a> Caster<'a> {
    /// `outlines` holds every variant of every species, in order.
    fn tree(tree: &Tree, outlines: &'a [Outline]) -> Caster<'a> {
        let outline = &outlines[tree.species as usize * TREE_VARIANTS + tree.variant];
        Caster {
            foot: tree.plant.pos,
            half: outline.extent.x * tree.plant.scale,
            tall: outline.extent.y * tree.plant.scale,
            outline: Some(outline),
        }
    }

    /// Everything that is large enough for its shadow to be seen from afar.
    pub fn all(scenery: &Scenery, outlines: &'a [Outline]) -> Vec<Caster<'a>> {
        let lump = |foot: Vec3, half: f32, tall: f32| Caster {
            foot,
            half,
            tall,
            outline: None,
        };
        let trees = scenery.trees.iter().map(|t| Caster::tree(t, outlines));
        let bushes = scenery
            .shrubs
            .iter()
            .filter(|(kind, _)| *kind == Shrub::Bush)
            .map(|(_, p)| lump(p.pos, 0.85 * p.scale, 0.95 * p.scale));
        let rocks = scenery.rocks.iter().filter_map(|(kind, _, p)| match kind {
            Rock::Boulder => Some(lump(p.pos, 0.6 * p.scale, 0.75 * p.scale)),
            Rock::Slab => Some(lump(p.pos, 0.8 * p.scale, 0.4 * p.scale)),
            Rock::Stones => None,
        });
        trees.chain(bushes).chain(rocks).collect()
    }

    /// How much light it stops: `across` runs from -1 to 1, `up` from 0 to 1.
    fn stops(&self, across: f32, up: f32) -> f32 {
        match self.outline {
            Some(outline) => outline.at(across, up),
            None => (2.5 - 2.5 * (across * across + up * up)).clamp(0.0, 0.85),
        }
    }
}

/// One byte for each square metre: 255 is in the sun.
pub struct ShadeMap {
    pub corner: Vec2,
    pub width: usize,
    pub height: usize,
    pub light: Vec<u8>,
}

impl ShadeMap {
    pub fn cast(track: &Track, casters: &[Caster], to_sun: Vec3) -> ShadeMap {
        let (low, high) = track.bounds();
        let corner = (low - REACH).floor();
        let size = (high + REACH - corner).ceil();
        let (width, height) = (size.x as usize, size.y as usize);
        let across = (size.x / COARSE) as usize + 2;
        let down = (size.y / COARSE) as usize + 2;
        let ground: Vec<f32> = (0..across * down)
            .map(|i| {
                let at = corner + Vec2::new((i % across) as f32, (i / across) as f32) * COARSE;
                track.height(at.x, at.y)
            })
            .collect();
        let ground_at = |at: Vec2| {
            let at = (at - corner) / COARSE;
            let (x, z) = (at.x as usize, at.y as usize);
            let (tx, tz) = (at.x.fract(), at.y.fract());
            let row = |z: usize| {
                let i = z * across + x;
                ground[i] * (1.0 - tx) + ground[i + 1] * tx
            };
            row(z) * (1.0 - tz) + row(z + 1) * tz
        };

        let mut light = vec![255; width * height];
        let flat = to_sun.xz();
        let climb = to_sun.y / flat.length();
        let away = -flat.normalize();
        let side = away.perp();
        for caster in casters {
            let (half, tall) = (caster.half, caster.tall);
            let root = caster.foot.xz();
            // Longer than on level ground, in case the land falls away.
            let tip = root + away * tall / climb * 1.3;
            let from = (root.min(tip) - half - corner).max(Vec2::ZERO);
            let to = (root.max(tip) + half - corner).min(size - 1.0);
            for z in from.y as usize..to.y.max(0.0) as usize {
                for x in from.x as usize..to.x.max(0.0) as usize {
                    let at = corner + Vec2::new(x as f32, z as f32) + 0.5;
                    let out = at - root;
                    let (along, off) = (out.dot(away), out.dot(side) / half);
                    if along < 0.0 || off.abs() >= 1.0 {
                        continue;
                    }
                    // How high up the light to this spot passes.
                    let up = (ground_at(at) - caster.foot.y + along * climb) / tall;
                    if (0.0..1.0).contains(&up) {
                        let left = ((1.0 - caster.stops(off, up)) * 255.0) as u8;
                        let spot = &mut light[z * width + x];
                        *spot = (*spot).min(left);
                    }
                }
            }
        }
        ShadeMap {
            corner,
            width,
            height,
            light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::{Plant, Species};
    use crate::track::Season;

    #[test]
    fn shadow_falls_away_from_the_sun() {
        let track = Track::generate(1, Season::Summer);
        let root = track.at(400.0).pos;
        let tree = Tree {
            species: Species::Spruce,
            variant: 0,
            plant: Plant {
                pos: root,
                turn: 0.0,
                scale: 1.0,
            },
        };
        let solid = Outline {
            cover: vec![1.0; Outline::WIDE * Outline::TALL],
            extent: Vec2::new(2.0, 10.0),
        };
        let to_sun = Vec3::new(1.0, 1.0, 0.0).normalize();
        let map = ShadeMap::cast(&track, &[Caster::tree(&tree, &[solid])], to_sun);
        let light = |x: f32| {
            let at = root.xz() + Vec2::new(x, 0.0) - map.corner;
            map.light[at.y as usize * map.width + at.x as usize]
        };
        assert_eq!(light(-5.0), 0, "in the shade");
        assert_eq!(light(5.0), 255, "on the sunny side");
        assert_eq!(light(-30.0), 255, "past the end of the shadow");
    }
}
