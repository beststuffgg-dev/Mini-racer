//! Trees grown by code: a branching skeleton, bark tubes, and flat leaf cards.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use crate::mesh::{Colour, Mesh};
use crate::rng::Rng;
use crate::scenery::{Shrub, Species};
use crate::texture::{self, Image, LeafLook};
use crate::track::Season;
use crate::{lerp, smoothstep};

/// How much detail to build. Far trees use a flat picture instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    Near,
    Middle,
}

/// Bark and leaves are separate because they use different materials.
///
/// Vertex colour is a brightness for shading inside the crown; its alpha is
/// how far the wind moves that point.
pub struct TreeMesh {
    pub wood: Mesh,
    pub leaves: Mesh,
}

impl TreeMesh {
    /// Broadleaf trees are bare in winter; the same tree keeps the same limbs
    /// in every season.
    pub fn grow(species: Species, variant: usize, detail: Detail, season: Season) -> TreeMesh {
        let mut rng = Rng::new(1000 * (species as u64 + 1) + variant as u64);
        match species {
            Species::Spruce => spruce(&mut rng, detail),
            Species::Oak => broadleaf(&mut rng, detail, season, &OAK),
            Species::Birch => broadleaf(&mut rng, detail, season, &BIRCH),
            Species::Cherry => broadleaf(&mut rng, detail, season, &CHERRY),
            Species::Poplar => masted(&mut rng, detail, &POPLAR),
            Species::Pine => masted(&mut rng, detail, &PINE),
        }
    }

    /// Half width and height, for framing its picture.
    pub fn extent(&self) -> Vec2 {
        self.leaves.positions.iter().fold(Vec2::ZERO, |e, p| {
            e.max(Vec2::new(p.x.abs().max(p.z.abs()), p.y))
        }) * 1.02
    }
}

/// The picture on a species' leaf cards.
pub fn sprig(species: Species, season: Season) -> Image {
    match (species, season) {
        (Species::Spruce, Season::Winter) => texture::snowy(&texture::spruce_sprig()),
        (Species::Spruce, _) => texture::spruce_sprig(),
        (Species::Pine, Season::Winter) => texture::snowy(&texture::pine_sprig()),
        (Species::Pine, _) => texture::pine_sprig(),
        (_, Season::Winter) => texture::bare_twig(),
        _ => texture::leafy_sprig(&leaves(species, season)),
    }
}

/// How a broadleaf's leaves look outside winter.
fn leaves(species: Species, season: Season) -> LeafLook {
    let look = |from, to, size, count| LeafLook {
        from,
        to,
        size,
        count,
        blossom: 0.0,
    };
    match (species, season) {
        (Species::Birch, Season::Spring) => {
            look([0.42, 0.58, 0.14], [0.56, 0.68, 0.2], (0.034, 0.054), 26)
        }
        (Species::Birch, Season::Autumn) => {
            look([0.80, 0.52, 0.06], [0.93, 0.74, 0.16], (0.038, 0.06), 22)
        }
        (Species::Birch, _) => look([0.27, 0.44, 0.13], [0.42, 0.54, 0.18], (0.038, 0.06), 28),
        (Species::Cherry, Season::Spring) => LeafLook {
            blossom: 0.9,
            ..look([0.40, 0.50, 0.14], [0.52, 0.44, 0.16], (0.045, 0.065), 24)
        },
        (Species::Cherry, Season::Autumn) => {
            look([0.58, 0.10, 0.06], [0.80, 0.30, 0.07], (0.05, 0.08), 15)
        }
        (Species::Cherry, _) => look([0.17, 0.35, 0.10], [0.30, 0.44, 0.13], (0.05, 0.08), 18),
        (Species::Poplar, Season::Spring) => {
            look([0.38, 0.54, 0.16], [0.52, 0.62, 0.24], (0.04, 0.062), 22)
        }
        (Species::Poplar, Season::Autumn) => {
            look([0.78, 0.58, 0.08], [0.88, 0.70, 0.2], (0.045, 0.07), 18)
        }
        (Species::Poplar, _) => look([0.22, 0.38, 0.14], [0.36, 0.48, 0.2], (0.045, 0.07), 23),
        (_, Season::Spring) => look([0.36, 0.54, 0.10], [0.54, 0.64, 0.17], (0.055, 0.09), 13),
        (_, Season::Autumn) => look([0.52, 0.23, 0.05], [0.80, 0.47, 0.09], (0.062, 0.1), 12),
        _ => look([0.25, 0.42, 0.12], [0.42, 0.52, 0.15], (0.062, 0.1), 15),
    }
}

/// The bark of a species.
pub fn bark(species: Species) -> Image {
    match species {
        Species::Birch => texture::birch_bark(),
        Species::Pine => texture::pine_bark(),
        _ => texture::bark().colour,
    }
    .opaque()
}

/// Proportions of a broadleaf tree. Lengths are shares of its height, except
/// for the leaf cards, which are in metres.
struct Form {
    height: (f32, f32),
    trunk: (f32, f32),
    thickness: f32,
    /// Where side limbs start: 0 at a limb's foot, 3 at its tip.
    lowest: usize,
    /// How far side limbs lean away from the one they grow from.
    spread: (f32, f32),
    /// Pull upwards on new limbs; negative droops.
    lift: f32,
    card: (f32, f32),
}

const OAK: Form = Form {
    height: (8.5, 11.5),
    trunk: (0.3, 0.38),
    thickness: 0.026,
    lowest: 2,
    spread: (0.65, 1.1),
    lift: 0.12,
    card: (1.35, 1.9),
};
/// Tall and narrow, with a light crown.
const BIRCH: Form = Form {
    height: (9.5, 12.5),
    trunk: (0.46, 0.54),
    thickness: 0.016,
    lowest: 1,
    spread: (0.55, 0.95),
    lift: 0.2,
    card: (1.2, 1.65),
};
/// Low and wide.
const CHERRY: Form = Form {
    height: (5.6, 7.4),
    trunk: (0.26, 0.32),
    thickness: 0.028,
    lowest: 2,
    spread: (0.75, 1.2),
    lift: 0.08,
    card: (1.0, 1.4),
};

/// Proportions of a tree with one straight trunk to the top.
struct Mast {
    height: (f32, f32),
    thickness: f32,
    /// Where the boughs begin, as a share of the height.
    crown: f32,
    /// Longest bough, as a share of the height.
    reach: f32,
    boughs: usize,
    /// How steeply boughs climb, at the bottom and at the top, in radians.
    rise: (f32, f32),
    /// Clumps of leaves along each bough, and cards in each clump.
    clumps: usize,
    cards: usize,
    card: (f32, f32),
}

/// A tall bare trunk with open layers of needles at the top.
const PINE: Mast = Mast {
    height: (14.0, 18.5),
    thickness: 0.016,
    crown: 0.44,
    reach: 0.23,
    boughs: 19,
    rise: (0.05, 0.95),
    clumps: 2,
    cards: 5,
    card: (1.5, 2.1),
};
/// A narrow column.
const POPLAR: Mast = Mast {
    height: (14.0, 18.5),
    thickness: 0.013,
    crown: 0.1,
    reach: 0.14,
    boughs: 52,
    rise: (1.0, 1.35),
    clumps: 2,
    cards: 2,
    card: (1.25, 1.7),
};

fn shade(light: f32, sway: f32) -> Colour {
    [light, light, light, sway]
}

/// Textured card in two bent halves, from `base` along `ahead`.
fn card(
    mesh: &mut Mesh,
    base: Vec3,
    ahead: Vec3,
    side: Vec3,
    bend: Vec3,
    normal_at: impl Fn(Vec3) -> Vec3,
    colour_at: impl Fn(f32) -> Colour,
) {
    let mut row = [0; 3];
    for (k, t) in [0.0, 0.5, 1.0].into_iter().enumerate() {
        let middle = base + ahead * t + bend * t * t;
        let place = |s: f32| middle + side * s;
        let left = mesh.vertex(
            place(-0.5),
            normal_at(place(-0.5)),
            Vec2::new(0.0, 1.0 - t),
            colour_at(t),
        );
        mesh.vertex(
            place(0.5),
            normal_at(place(0.5)),
            Vec2::new(1.0, 1.0 - t),
            colour_at(t),
        );
        row[k] = left;
    }
    for pair in row.windows(2) {
        let (a, b, c, d) = (pair[0], pair[0] + 1, pair[1] + 1, pair[1]);
        mesh.indices.extend([a, c, b, a, d, c]);
    }
}

fn spruce(rng: &mut Rng, detail: Detail) -> TreeMesh {
    let near = detail == Detail::Near;
    let height = rng.range(12.5, 17.5);
    let radius = height * rng.range(0.15, 0.19);
    let lean = Vec3::new(rng.range(-0.3, 0.3), 0.0, rng.range(-0.3, 0.3));
    let trunk_at = |t: f32| Vec3::Y * height * t + lean * t * t;

    let mut wood = Mesh::default();
    let thickness = height * 0.016;
    let trunk: Vec<_> = [-0.02, 0.02, 0.25, 0.6, 0.97]
        .into_iter()
        .map(|t: f32| {
            let flare = if t < 0.01 { 1.35 } else { 1.0 };
            (trunk_at(t), thickness * flare * (1.0 - 0.93 * t.max(0.0)))
        })
        .collect();
    wood.tube(
        &trunk,
        if near { 8 } else { 4 },
        Vec2::new(1.0, 0.4),
        shade(0.8, 0.0),
    );

    let mut leaves = Mesh::default();
    let whorls = if near { 21 } else { 14 };
    let mut turn = rng.range(0.0, TAU);
    for w in 0..whorls {
        // Boughs start low, sparse and drooping, and finish as a spike.
        let t = lerp(0.1, 0.96, (w as f32 / (whorls - 1) as f32).powf(0.9));
        let shape = (1.0 - t).powf(0.8) * smoothstep(-0.05, 0.22, t);
        let count = match (near, t > 0.75) {
            (true, false) => 7,
            (true, true) => 5,
            (false, _) => 5,
        };
        for b in 0..count {
            turn += TAU / count as f32;
            let angle = turn + rng.range(-0.25, 0.25);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let length = (radius * 1.75 * shape + 0.45) * rng.range(0.8, 1.15);
            let base = trunk_at(t + rng.range(-0.012, 0.012)) + out * 0.05;
            let rise = lerp(-0.18, 0.75, smoothstep(0.35, 1.0, t));
            let ahead = (out + Vec3::Y * rise).normalize() * length;
            let bend = Vec3::NEG_Y * length * lerp(0.3, 0.08, t);
            let flat = out.cross(Vec3::Y).normalize();
            let width = length * if near { 0.8 } else { 1.3 } + 0.2;
            let axis = trunk_at(t);
            let normal = move |p: Vec3| {
                let around = (p - axis) * Vec3::new(1.0, 0.0, 1.0);
                (around / radius * 0.9 + Vec3::Y * 0.75).normalize()
            };
            // Dark against the trunk, lighter at the tips and the top.
            let colour = move |k: f32| {
                shade(
                    lerp(0.38, 1.0, k) * lerp(0.78, 1.08, t),
                    0.25 * k + 0.35 * t * t,
                )
            };
            // Two cards per bough, tipped like a shallow roof, so there is
            // something to see from every side.
            let tips: &[f32] = if near && b % 2 == 0 {
                &[0.45, -0.75]
            } else {
                &[0.35]
            };
            for &tip in tips {
                let tip = tip + rng.range(-0.15, 0.15);
                let side = Quat::from_axis_angle(ahead.normalize(), tip) * flat * width;
                card(&mut leaves, base, ahead, side, bend, normal, colour);
            }
        }
        turn += 0.6;
    }
    // Pointed top.
    for k in 0..2 {
        let side = Quat::from_rotation_y(k as f32 * 1.57) * Vec3::X * 0.5;
        card(
            &mut leaves,
            trunk_at(0.93),
            Vec3::Y * height * 0.09,
            side,
            Vec3::ZERO,
            |_| Vec3::Y,
            |_| shade(1.05, 0.4),
        );
    }
    TreeMesh { wood, leaves }
}

/// A limb being grown.
struct Limb {
    from: Vec3,
    direction: Vec3,
    length: f32,
    radius: f32,
    level: u32,
}

fn broadleaf(rng: &mut Rng, detail: Detail, season: Season, form: &Form) -> TreeMesh {
    let bare = season == Season::Winter;
    let near = detail == Detail::Near;
    let height = rng.range(form.height.0, form.height.1);
    let mut limbs = vec![Limb {
        from: Vec3::new(0.0, -0.2, 0.0),
        direction: Vec3::new(rng.range(-0.08, 0.08), 1.0, rng.range(-0.08, 0.08)).normalize(),
        length: height * rng.range(form.trunk.0, form.trunk.1),
        radius: height * form.thickness,
        level: 0,
    }];
    let mut wood = Mesh::default();
    let mut tips = Vec::new();

    while let Some(limb) = limbs.pop() {
        // Walk along the limb, wandering a little and growing towards light.
        const PIECES: usize = 3;
        let mut path = vec![(
            limb.from,
            limb.radius * if limb.level == 0 { 1.45 } else { 1.0 },
        )];
        let mut direction = limb.direction;
        let mut at = limb.from;
        for k in 1..=PIECES {
            let wander = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-0.4, 0.9),
                rng.range(-1.0, 1.0),
            );
            direction = (direction + wander * 0.16 + Vec3::Y * 0.05).normalize();
            at += direction * limb.length / PIECES as f32;
            path.push((at, limb.radius * (1.0 - 0.45 * k as f32 / PIECES as f32)));
            if limb.level >= 2 {
                tips.push((at, direction));
            }
        }
        // The finest twigs are hidden by leaves.
        if limb.level < if near { 3 } else { 2 } {
            let sides = [8, 5, 3][limb.level as usize];
            let sides = if near { sides } else { 3.max(sides / 2) };
            wood.tube(
                &path,
                sides,
                Vec2::new((3 - limb.level.min(2)) as f32 * 0.5, 0.45),
                shade(0.85 - 0.12 * limb.level as f32, 0.1 * limb.level as f32),
            );
        }
        if limb.level == 3 {
            continue;
        }

        let children = [5, 4, 2][limb.level as usize];
        let mut turn = rng.range(0.0, TAU);
        for c in 0..children {
            turn += 2.4 + rng.range(-0.3, 0.3);
            // One child carries on upwards; the rest spread out.
            let spread = if c == 0 {
                0.2
            } else {
                rng.range(form.spread.0, form.spread.1)
            };
            let across = direction.any_orthonormal_vector();
            let around = Quat::from_axis_angle(direction, turn) * across;
            let heading = (direction * spread.cos() + around * spread.sin() + Vec3::Y * form.lift)
                .normalize();
            let start = if c < 2 {
                at
            } else {
                path[form.lowest].0.lerp(at, rng.range(0.0, 0.9))
            };
            limbs.push(Limb {
                from: start,
                direction: heading,
                length: limb.length
                    * [0.82, 0.66, 0.62][limb.level as usize]
                    * rng.range(0.85, 1.15),
                radius: limb.radius * [0.5, 0.48, 0.5][limb.level as usize],
                level: limb.level + 1,
            });
        }
    }

    // The crown is shaded as one rounded shape around its middle.
    let count = tips.len() as f32;
    let centre = tips.iter().map(|(p, _)| *p).sum::<Vec3>() / count - Vec3::Y * height * 0.06;
    let size = tips
        .iter()
        .map(|(p, _)| p.distance(centre))
        .fold(0.0, f32::max);

    let mut leaves = Mesh::default();
    let (keep_every, grow) = if near { (1, 0.92) } else { (4, 1.5) };
    for (at, direction) in tips.into_iter().step_by(keep_every) {
        let depth = at.distance(centre) / size;
        let out = (at - centre).normalize_or(Vec3::Y);
        let length = rng.range(form.card.0, form.card.1) * grow;
        let light = if bare {
            // Nothing to cast shade inside a bare crown.
            0.95
        } else {
            lerp(0.42, 1.02, smoothstep(0.25, 0.95, depth))
                * lerp(0.72, 1.05, smoothstep(-0.5, 0.6, out.y))
        };
        let sway = 0.25 + 0.4 * depth;
        let turn = rng.range(0.0, PI);
        // Autumn crowns are thinning.
        let gone = rng.chance(0.3) && season == Season::Autumn;
        for k in 0..if gone { 1 } else { 2 } {
            let wander = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-0.5, 0.7),
                rng.range(-1.0, 1.0),
            );
            // Twigs carry on from their branch; leaves turn to the outside.
            let (along, scatter) = if bare { (1.6, 0.35) } else { (0.6, 0.65) };
            let ahead = (direction * along + out * 0.8 + wander * scatter).normalize() * length;
            let around = ahead.normalize().any_orthonormal_vector();
            let side = Quat::from_axis_angle(ahead.normalize(), turn + k as f32 * 1.57) * around;
            let base = at - ahead * if bare { 0.05 } else { 0.38 };
            card(
                &mut leaves,
                base,
                ahead,
                side * length,
                Vec3::NEG_Y * length * 0.14,
                |p| ((p - centre) / size + Vec3::Y * 0.25).normalize_or(Vec3::Y),
                |t| shade(light * lerp(0.82, 1.06, t), sway),
            );
        }
    }
    TreeMesh { wood, leaves }
}

fn masted(rng: &mut Rng, detail: Detail, form: &Mast) -> TreeMesh {
    let near = detail == Detail::Near;
    let height = rng.range(form.height.0, form.height.1);
    let lean = Vec3::new(rng.range(-0.5, 0.5), 0.0, rng.range(-0.5, 0.5));
    let kink = Vec3::new(rng.range(-0.25, 0.25), 0.0, rng.range(-0.25, 0.25));
    let trunk_at = |t: f32| Vec3::Y * height * t + lean * t * t + kink * (t * PI * 1.6).sin();
    let radius_at = |t: f32| height * form.thickness * (1.0 - 0.88 * t.max(0.0));

    let mut wood = Mesh::default();
    let trunk: Vec<_> = [-0.02, 0.03, 0.2, 0.4, 0.6, 0.8, 0.97]
        .into_iter()
        .map(|t: f32| {
            let flare = if t < 0.0 { 1.4 } else { 1.0 };
            (trunk_at(t), radius_at(t) * flare)
        })
        .collect();
    let sides = if near { 8 } else { 4 };
    wood.tube(&trunk, sides, Vec2::new(1.5, 0.45), shade(0.85, 0.0));

    let middle = trunk_at(lerp(form.crown, 1.0, 0.45));
    let size = Vec3::new(form.reach, (1.0 - form.crown) * 0.55, form.reach) * height;
    let mut leaves = Mesh::default();
    let mut turn = rng.range(0.0, TAU);
    // The last clump grows from the very top.
    for b in 0..=form.boughs {
        // Each bough has numbers of its own, so both detail levels agree.
        let mut rng = Rng::new(rng.next_u64());
        let up = b as f32 / form.boughs as f32;
        let t = lerp(form.crown, 0.97, up);
        turn += 2.4 + rng.range(-0.4, 0.4);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        // Widest a third of the way up the crown, and rounded off on top.
        let shape = smoothstep(-0.35, 0.3, up) * (1.0 - up.powi(3)).max(0.0).sqrt();
        let length = height * form.reach * shape * rng.range(0.72, 1.12) + 0.25;
        let rise = lerp(form.rise.0, form.rise.1, up) + rng.range(-0.12, 0.12);
        let ahead = out * rise.cos() + Vec3::Y * rise.sin();
        let base = trunk_at(t);
        // Boughs turn upwards towards their ends.
        let along = |k: f32| base + ahead * length * k + Vec3::Y * length * 0.18 * k * k;
        if near && b < form.boughs {
            let thick = radius_at(t) * 0.42;
            let path = [
                (base, thick),
                (along(0.5), thick * 0.7),
                (along(0.95), thick * 0.3),
            ];
            wood.tube(&path, 3, Vec2::new(0.5, 0.45), shade(0.75, 0.15));
        }

        // Far away, fewer and larger cards fill the same space.
        let (clumps, cards, grow) = match (near, form.clumps) {
            (true, clumps) => (clumps, form.cards, 1.0),
            (false, _) => (1, form.cards.div_ceil(2), 1.6),
        };
        for c in 0..clumps {
            let k = if clumps == 1 {
                0.6
            } else {
                lerp(0.42, 0.92, c as f32 / (clumps - 1) as f32)
            };
            let at = along(k);
            let from_middle = (at - middle) / size;
            let light = lerp(0.5, 1.0, smoothstep(0.1, 0.95, from_middle.length()))
                * lerp(0.75, 1.05, smoothstep(-0.8, 0.8, from_middle.y));
            for card_index in 0..cards {
                let around = card_index as f32 / cards as f32 * TAU + rng.range(-0.4, 0.4);
                let spread = Vec3::new(around.cos(), rng.range(-0.15, 0.55), around.sin());
                let heading = (ahead * 0.75 + spread * 0.8).normalize();
                let length = rng.range(form.card.0, form.card.1) * grow;
                let side = Quat::from_axis_angle(heading, rng.range(-0.6, 0.6))
                    * heading.cross(Vec3::Y).normalize_or(Vec3::X);
                card(
                    &mut leaves,
                    at - heading * length * 0.25,
                    heading * length,
                    side * length * 0.95,
                    Vec3::NEG_Y * length * 0.1,
                    |p| ((p - middle) / size + Vec3::Y * 0.3).normalize_or(Vec3::Y),
                    |t| shade(light * lerp(0.8, 1.06, t), 0.2 + 0.45 * up),
                );
            }
        }
    }
    TreeMesh { wood, leaves }
}

/// Crossed cards for one clump of grass, about a metre tall before scaling.
pub fn grass_clump() -> Mesh {
    let mut mesh = Mesh::default();
    for k in 0..2 {
        let turn = Quat::from_rotation_y(k as f32 * 1.7 + 0.3);
        let side = turn * Vec3::X * 1.0;
        let first = mesh.positions.len() as u32;
        for (y, light, sway) in [(0.0, 0.55, 0.0), (0.62, 1.05, 1.0)] {
            for s in [-0.5, 0.5] {
                mesh.vertex(
                    side * s + Vec3::Y * y,
                    Vec3::Y,
                    Vec2::new(s + 0.5, if y == 0.0 { 1.0 } else { 0.0 }),
                    shade(light, sway),
                );
            }
        }
        mesh.indices
            .extend([first, first + 3, first + 1, first, first + 2, first + 3]);
    }
    mesh
}

/// A low plant about its real size. From further away it has fewer, wider
/// leaves.
pub fn shrub(kind: Shrub, season: Season, detail: Detail) -> Mesh {
    let mut rng = Rng::new(90 + kind as u64);
    let mut mesh = Mesh::default();
    let (cards, length, width, rise, bend) = match kind {
        Shrub::Bush if season == Season::Winter => (9, 1.15, 1.1, (0.7, 1.3), 0.05),
        Shrub::Bush => (11, 1.05, 1.15, (0.35, 1.35), 0.12),
        Shrub::Fern => (8, 1.15, 0.55, (0.7, 1.05), 0.5),
        Shrub::Heather => (7, 0.6, 0.95, (0.75, 1.35), 0.1),
        Shrub::Reed => (3, 1.7, 1.0, (1.45, 1.55), 0.06),
    };
    let (cards, width) = match detail {
        Detail::Near => (cards, width),
        Detail::Middle => (3, width * 1.6),
    };
    for k in 0..cards {
        let angle = k as f32 / cards as f32 * TAU + rng.range(-0.25, 0.25);
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        let up: f32 = rng.range(rise.0, rise.1);
        let ahead = (out * up.cos() + Vec3::Y * up.sin()) * length * rng.range(0.85, 1.1);
        let flat = out.cross(Vec3::Y);
        // Bushes are lit as one round shape; the others mostly from above.
        let round = if kind == Shrub::Bush { 1.0 } else { 0.35 };
        card(
            &mut mesh,
            out * 0.04,
            ahead,
            flat * width,
            Vec3::NEG_Y * length * bend,
            |p| (p * round + Vec3::Y * 0.6).normalize(),
            |t| shade(lerp(0.45, 1.05, t), 0.7 * t),
        );
    }
    mesh
}

/// The picture on a low plant's cards.
pub fn shrub_picture(kind: Shrub, season: Season) -> Image {
    let look = |from, to| LeafLook {
        from,
        to,
        size: (0.05, 0.08),
        count: 17,
        blossom: 0.0,
    };
    match (kind, season) {
        (Shrub::Bush, Season::Winter) => texture::bare_twig(),
        (Shrub::Bush, Season::Spring) => {
            texture::leafy_sprig(&look([0.34, 0.5, 0.12], [0.5, 0.6, 0.2]))
        }
        (Shrub::Bush, Season::Autumn) => {
            texture::leafy_sprig(&look([0.55, 0.16, 0.06], [0.72, 0.42, 0.1]))
        }
        (Shrub::Bush, Season::Summer) => {
            texture::leafy_sprig(&look([0.2, 0.36, 0.1], [0.34, 0.46, 0.14]))
        }
        (Shrub::Fern, _) => texture::fern_frond(),
        (Shrub::Heather, _) => texture::heather(),
        (Shrub::Reed, _) => texture::reeds(),
    }
}

/// Two crossed upright cards showing the picture of a whole tree.
pub fn picture_cards(extent: Vec2) -> Mesh {
    let mut mesh = Mesh::default();
    for (k, side) in [Vec3::X, Vec3::NEG_Z].into_iter().enumerate() {
        let first = mesh.positions.len() as u32;
        for (y, v) in [(0.0, 1.0), (1.0, 0.0)] {
            for s in [-1.0, 1.0f32] {
                let out = side * s * extent.x;
                mesh.vertex(
                    out + Vec3::Y * y * extent.y,
                    (side * s * 0.6 + Vec3::Y * 0.7).normalize(),
                    Vec2::new((k as f32 + s * 0.5 + 0.5) * 0.5, v),
                    shade(1.0, 0.3 * y),
                );
            }
        }
        mesh.indices
            .extend([first, first + 3, first + 1, first, first + 2, first + 3]);
    }
    mesh
}
