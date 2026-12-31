//! Procedural textures, and a small software renderer used to turn whole
//! trees into flat pictures for the distance.

use glam::{Vec2, Vec3};

use crate::mesh::Mesh;
use crate::noise::Noise;
use crate::rng::Rng;
use crate::track::Season;
use crate::{lerp, smoothstep};

#[derive(Clone)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width * height * 4],
        }
    }

    /// Builds an image from a function of pixel position giving red, green,
    /// blue and alpha in 0 to 1.
    pub fn paint(width: usize, height: usize, f: impl Fn(usize, usize) -> [f32; 4]) -> Self {
        let mut image = Self::new(width, height);
        for y in 0..height {
            for x in 0..width {
                image.set(x, y, f(x, y));
            }
        }
        image
    }

    pub fn set(&mut self, x: usize, y: usize, colour: [f32; 4]) {
        let i = (y * self.width + x) * 4;
        self.rgba[i..i + 4]
            .copy_from_slice(&colour.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8));
    }

    pub fn get(&self, x: usize, y: usize) -> [f32; 4] {
        let i = (y * self.width + x) * 4;
        [0, 1, 2, 3].map(|k| f32::from(self.rgba[i + k]) / 255.0)
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, colour: [f32; 3]) {
        for py in y..(y + h).min(self.height) {
            for px in x..(x + w).min(self.width) {
                self.set(px, py, [colour[0], colour[1], colour[2], 1.0]);
            }
        }
    }

    /// Drops the alpha channel, which ground and bark textures use for height.
    pub fn opaque(mut self) -> Self {
        self.rgba
            .iter_mut()
            .skip(3)
            .step_by(4)
            .for_each(|a| *a = 255);
        self
    }

    /// Joins images of the same size side by side.
    pub fn row(images: &[Image]) -> Self {
        let (width, height) = (images[0].width, images[0].height);
        Self::paint(width * images.len(), height, |x, y| {
            images[x / width].get(x % width, y)
        })
    }

    /// Spreads leaf colour into the clear pixels around it, so edges do not
    /// pick up a dark fringe when the texture is scaled down.
    fn bleed(&mut self) {
        let mut sum = [0.0; 3];
        let mut count = 0.0f32;
        for pixel in self.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 128) {
            (0..3).for_each(|k| sum[k] += f32::from(pixel[k]));
            count += 1.0;
        }
        for pixel in self
            .rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .filter(|p| p[3] < 8)
        {
            (0..3).for_each(|k| pixel[k] = (sum[k] / count.max(1.0)) as u8);
        }
    }

    /// Halves the size, averaging colour by coverage.
    fn halve(&self) -> Image {
        Image::paint(self.width / 2, self.height / 2, |x, y| {
            let mut out = [0.0; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = self.get(x * 2 + dx, y * 2 + dy);
                (0..3).for_each(|k| out[k] += p[k] * p[3]);
                out[3] += p[3];
            }
            let alpha = out[3].max(1e-4);
            [out[0] / alpha, out[1] / alpha, out[2] / alpha, out[3] / 4.0]
        })
    }
}

/// Colour (with height in alpha) and normal map of one ground material.
pub struct GroundTexture {
    pub colour: Image,
    pub normal: Image,
}

const GROUND_SIZE: usize = 512;

fn ground_texture(
    strength: f32,
    height: impl Fn(f32, f32) -> f32,
    colour: impl Fn(f32, f32, f32) -> [f32; 3],
) -> GroundTexture {
    let n = GROUND_SIZE;
    let at = |i: usize| i as f32 / n as f32;
    let heights: Vec<f32> = (0..n * n)
        .map(|i| height(at(i % n), at(i / n)).clamp(0.0, 1.0))
        .collect();
    let h = |x: usize, y: usize| heights[(y % n) * n + x % n];
    GroundTexture {
        colour: Image::paint(n, n, |x, y| {
            let [r, g, b] = colour(at(x), at(y), h(x, y));
            [r, g, b, h(x, y)]
        }),
        normal: Image::paint(n, n, |x, y| {
            let dx = h(x + n - 1, y) - h(x + 1, y);
            let dy = h(x, y + n - 1) - h(x, y + 1);
            let normal = Vec3::new(dx * strength, dy * strength, 1.0).normalize();
            [normal.x * 0.5 + 0.5, normal.y * 0.5 + 0.5, normal.z, 1.0]
        }),
    }
}

/// Distance into the nearest pebble (0 at its edge, 1 in the middle) and a
/// random value for that pebble.
fn pebbles(cells: Noise, count: i32, u: f32, v: f32) -> (f32, f32) {
    let (x, y) = (u * count as f32, v * count as f32);
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    let mut best = (0.0, 0.0);
    for dx in -1..=1 {
        for dy in -1..=1 {
            let hash = cells.hash(cx + dx, cy + dy);
            let part = |shift: u32| ((hash >> shift) & 255) as f32 / 255.0;
            let centre = Vec2::new(
                (cx + dx) as f32 + 0.2 + 0.6 * part(0),
                (cy + dy) as f32 + 0.2 + 0.6 * part(8),
            );
            let offset = Vec2::new(x, y) - centre;
            let turned = Vec2::from_angle(part(16) * 6.3).rotate(offset);
            let radius = 0.32 + 0.3 * part(24);
            let inside = 1.0 - (turned * Vec2::new(1.0, 1.35)).length() / radius;
            if inside > best.0 {
                best = (inside, part(4));
            }
        }
    }
    best
}

pub fn gravel() -> GroundTexture {
    let (large, small, dust) = (
        Noise::tiling(11, 22),
        Noise::tiling(12, 56),
        Noise::tiling(13, 6),
    );
    let stone = move |u: f32, v: f32| {
        let (a, tint_a) = pebbles(large, 22, u, v);
        let (b, tint_b) = pebbles(small, 56, u, v);
        let a = a.powf(0.5) * f32::from(tint_a > 0.45);
        let b = b.powf(0.5) * 0.6;
        if a > b { (a, tint_a) } else { (b, tint_b) }
    };
    ground_texture(
        2.6,
        move |u, v| 0.2 + 0.65 * stone(u, v).0 + 0.12 * dust.fbm(u * 6.0, v * 6.0, 5),
        move |u, v, h| {
            let (inside, tint) = stone(u, v);
            let sand = [0.53, 0.45, 0.35];
            let shade = 0.62 + 0.55 * tint;
            let rock = [0.6 * shade, 0.53 * shade, 0.44 * shade];
            let mix = smoothstep(0.1, 0.4, inside);
            let light = 0.72 + 0.4 * h + 0.14 * dust.fbm(u * 6.0, v * 6.0, 4);
            [0, 1, 2].map(|k| lerp(sand[k], rock[k], mix) * light)
        },
    )
}

pub fn tarmac() -> GroundTexture {
    let (stones, broad) = (Noise::tiling(21, 90), Noise::tiling(22, 5));
    ground_texture(
        1.5,
        move |u, v| {
            0.35 + 0.45 * pebbles(stones, 90, u, v).0 + 0.1 * broad.fbm(u * 5.0, v * 5.0, 5)
        },
        move |u, v, h| {
            let (_, tint) = pebbles(stones, 90, u, v);
            let grey = 0.2 + 0.09 * tint + 0.08 * h + 0.06 * broad.fbm(u * 5.0, v * 5.0, 5);
            [grey, grey * 0.99, grey * 0.97]
        },
    )
}

/// Large paving stones, a few of them sunk or cracked.
pub fn paving() -> GroundTexture {
    let (cells, rough) = (Noise::tiling(25, 8), Noise::tiling(26, 32));
    let stone = move |u: f32, v: f32| {
        let row = v * 8.0;
        let along = u * 4.0 + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
        let hash = cells.hash(along as i32 % 4, row as i32);
        let part = |by: u32| ((hash >> by) & 255) as f32 / 255.0;
        let (across, up) = (
            0.5 - (along.fract() - 0.5).abs(),
            0.5 - (row.fract() - 0.5).abs(),
        );
        let edge = smoothstep(0.012, 0.05, (across * 2.0).min(up));
        (edge, part(0), part(8))
    };
    ground_texture(
        2.2,
        move |u, v| {
            let (edge, sunk, _) = stone(u, v);
            edge * (0.62 + 0.14 * sunk) + 0.1 * rough.fbm(u * 32.0, v * 32.0, 3)
        },
        move |u, v, h| {
            let (edge, _, tint) = stone(u, v);
            let grey = (0.24 + 0.1 * tint + 0.1 * h) * (0.45 + 0.55 * edge);
            [grey, grey * 0.985, grey * 0.95]
        },
    )
}

/// Bricks laid in running bond: 8 long and 24 high.
pub fn bricks() -> GroundTexture {
    let (cells, rough) = (Noise::tiling(27, 24), Noise::tiling(28, 48));
    let brick = move |u: f32, v: f32| {
        let row = v * 24.0;
        let along = u * 8.0 + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
        let hash = cells.hash(along as i32 % 8, row as i32);
        let part = |by: u32| ((hash >> by) & 255) as f32 / 255.0;
        let (across, up) = (
            0.5 - (along.fract() - 0.5).abs(),
            0.5 - (row.fract() - 0.5).abs(),
        );
        let ragged = 0.03 * rough.at(u * 48.0, v * 48.0);
        let body = smoothstep(0.05, 0.13, (across * 3.0).min(up) + ragged);
        (body, part(0), part(8))
    };
    ground_texture(
        3.0,
        move |u, v| {
            let (body, proud, _) = brick(u, v);
            0.15 + body * (0.55 + 0.2 * proud) + 0.1 * rough.fbm(u * 48.0, v * 48.0, 3)
        },
        move |u, v, h| {
            // Light and dark ones; the wall's own colour comes on top.
            let (body, _, tint) = brick(u, v);
            let burnt = smoothstep(0.82, 0.95, tint);
            let clay = Vec3::new(0.62, 0.6, 0.58) * (0.75 + 0.4 * tint) * (1.0 - 0.45 * burnt);
            let mortar = Vec3::splat(0.5);
            let colour = mortar.lerp(clay, body) * (0.75 + 0.4 * h);
            colour.into()
        },
    )
}

/// Mown-looking meadow floor: many overlapping blades seen from above.
pub fn meadow() -> GroundTexture {
    let n = GROUND_SIZE;
    let mut rng = Rng::new(31);
    let mut blades = vec![(0.0f32, 0.0f32); n * n];
    for i in 0..16000 {
        let (mut x, mut y) = (rng.range(0.0, n as f32), rng.range(0.0, n as f32));
        let direction = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
        let (length, tint) = (rng.range(8.0, 22.0), rng.unit());
        let level = i as f32 / 16000.0;
        for step in 0..length as usize {
            let t = step as f32 / length;
            let spot = (y as usize % n) * n + x as usize % n;
            blades[spot] = (0.25 + 0.55 * level * (1.0 - 0.4 * t) + 0.15 * t, tint);
            blades[(spot + 1) % (n * n)] = blades[spot];
            x = (x + direction.x).rem_euclid(n as f32);
            y = (y + direction.y).rem_euclid(n as f32);
        }
    }
    let broad = Noise::tiling(32, 4);
    let at = move |u: f32, v: f32| {
        let (x, y) = ((u * n as f32) as usize, (v * n as f32) as usize);
        blades[(y % n) * n + x % n]
    };
    ground_texture(
        1.6,
        |u, v| at(u, v).0,
        |u, v, h| {
            let tint = at(u, v).1;
            let dry =
                smoothstep(0.1, 0.9, 0.5 + broad.fbm(u * 4.0, v * 4.0, 3)) * 0.45 + 0.2 * tint;
            let light = 0.45 + 0.75 * h;
            [
                lerp(0.21, 0.42, dry) * light,
                lerp(0.33, 0.40, dry) * light,
                lerp(0.10, 0.18, dry) * light,
            ]
        },
    )
}

pub fn bark() -> GroundTexture {
    let (ridges, fine) = (Noise::tiling(41, 8), Noise::tiling(42, 16));
    let height = move |u: f32, v: f32| {
        let wander = 0.35 * fine.fbm(u * 16.0, v * 16.0, 2);
        let ridge = ridges.fbm(u * 24.0 + wander, v * 4.0, 3).abs();
        0.95 - 1.5 * (0.4 - ridge).max(0.0) + 0.1 * fine.at(u * 48.0, v * 32.0)
    };
    ground_texture(3.0, height, move |u, v, h| {
        let moss = smoothstep(0.1, 0.7, fine.fbm(u * 16.0, v * 16.0, 3)) * 0.35;
        let light = 0.35 + 0.65 * h;
        [
            lerp(0.40, 0.33, moss) * light,
            lerp(0.33, 0.36, moss) * light,
            lerp(0.26, 0.2, moss) * light,
        ]
    })
}

/// Draws a line with round ends, keeping whatever is drawn last on top.
fn stroke(
    image: &mut Image,
    from: Vec2,
    to: Vec2,
    width: (f32, f32),
    colour: impl Fn(f32) -> [f32; 3],
) {
    let pad = width.0.max(width.1) + 1.0;
    let low = (from.min(to) - pad).max(Vec2::ZERO).as_uvec2();
    let high = (from.max(to) + pad).as_uvec2();
    let line = to - from;
    for y in low.y as usize..(high.y as usize).min(image.height) {
        for x in low.x as usize..(high.x as usize).min(image.width) {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - from;
            let t = (p.dot(line) / line.length_squared().max(1e-4)).clamp(0.0, 1.0);
            if (p - line * t).length() < lerp(width.0, width.1, t) {
                let [r, g, b] = colour(t);
                image.set(x, y, [r, g, b, 1.0]);
            }
        }
    }
}

/// One pointed leaf with a raised midrib and side veins.
fn leaf(image: &mut Image, base: Vec2, direction: Vec2, length: f32, colour: [f32; 3]) {
    let side = Vec2::new(-direction.y, direction.x);
    let reach = length as i32 + 2;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let p = Vec2::new(dx as f32, dy as f32);
            let (t, across) = (p.dot(direction) / length, p.dot(side) / length);
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let lobes = 1.0 + 0.16 * (t * 21.0).sin();
            let half =
                0.34 * (t * std::f32::consts::PI).sin().powf(0.75) * (1.15 - 0.4 * t) * lobes;
            if across.abs() > half {
                continue;
            }
            let (x, y) = ((base.x + p.x) as i32, (base.y + p.y) as i32);
            if x < 0 || y < 0 || x as usize >= image.width || y as usize >= image.height {
                continue;
            }
            let vein = ((t - across.abs() * 0.9) * 26.0).sin() > 0.86 || across.abs() < 0.022;
            // The two halves catch the light differently, like a folded leaf.
            let fold = if across > 0.0 { 1.1 } else { 0.88 };
            let light = fold * (0.8 + 0.3 * t) * if vein { 1.16 } else { 1.0 };
            image.set(
                x as usize,
                y as usize,
                [colour[0] * light, colour[1] * light, colour[2] * light, 1.0],
            );
        }
    }
}

/// Colours and sizes for the leaves of one kind of tree.
pub struct LeafLook {
    /// Leaves vary between these two colours.
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// Shortest and longest, as shares of the picture.
    pub size: (f32, f32),
    /// Leaves per twig in each of three layers.
    pub count: usize,
    /// Share of leaves that are flowers instead.
    pub blossom: f32,
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| lerp(a[k], b[k], t))
}

fn scaled(colour: [f32; 3], light: f32) -> [f32; 3] {
    colour.map(|c| c * light)
}

/// Five round petals about a darker middle.
fn flower(image: &mut Image, centre: Vec2, size: f32, turn: f32, petal: [f32; 3], eye: [f32; 3]) {
    for k in 0..5 {
        let out = Vec2::from_angle(turn + k as f32 * std::f32::consts::TAU / 5.0) * size;
        let light = 0.88 + 0.05 * k as f32;
        stroke(
            image,
            centre + out * 0.25,
            centre + out * 0.62,
            (size * 0.26, size * 0.4),
            |t| scaled(petal, light * lerp(0.84, 1.0, t)),
        );
    }
    stroke(
        image,
        centre,
        centre + 0.5,
        (size * 0.2, size * 0.2),
        |_| eye,
    );
}

/// A leafy twig growing from the bottom middle of the picture.
pub fn leafy_sprig(look: &LeafLook) -> Image {
    const S: f32 = 1024.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(52);
    let wood = |_| [0.27, 0.21, 0.14];
    let root = Vec2::new(S * 0.5, S * 0.99);
    let mut twigs = vec![(root, Vec2::new(S * 0.5, S * 0.3))];
    for i in 0..9 {
        let from = root.lerp(Vec2::new(S * 0.5, S * 0.3), 0.18 + 0.09 * i as f32);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let reach = S * rng.range(0.24, 0.36) * (1.0 - 0.03 * i as f32);
        let angle = rng.range(0.35, 0.95);
        twigs.push((
            from,
            from + Vec2::new(side * angle.cos(), -angle.sin()) * reach,
        ));
    }
    for &(from, to) in &twigs {
        stroke(&mut image, from, to, (7.0, 2.5), wood);
    }
    // Leaves deeper in the sprig are drawn first and darker.
    for layer in 0..3 {
        let light = 0.62 + 0.2 * layer as f32;
        for &(from, to) in &twigs {
            for _ in 0..look.count {
                let t = rng.range(0.2, 1.05);
                let ahead = (to - from).normalize();
                let turn = rng.range(-1.35, 1.35);
                let hue = rng.unit();
                let length = S * rng.range(look.size.0, look.size.1);
                let direction = Vec2::from_angle(turn).rotate(ahead);
                let at = from.lerp(to, t);
                if look.blossom > 0.0 && rng.chance(look.blossom) {
                    let petal = scaled(mix([0.97, 0.80, 0.85], [1.0, 0.95, 0.95], hue), light);
                    let eye = scaled([0.72, 0.32, 0.38], light);
                    let centre = at + direction * length * 0.7;
                    flower(&mut image, centre, length * 0.55, turn, petal, eye);
                } else {
                    let colour = scaled(mix(look.from, look.to, hue), light);
                    leaf(&mut image, at, direction, length, colour);
                }
            }
        }
    }
    let mut image = image.halve().halve();
    image.bleed();
    image
}

/// Pale, papery bark with dark dashes across it.
pub fn birch_bark() -> Image {
    let (marks, broad) = (Noise::tiling(43, 8), Noise::tiling(44, 4));
    Image::paint(256, 256, |x, y| {
        let (u, v) = (x as f32 / 256.0, y as f32 / 256.0);
        let dash = smoothstep(0.24, 0.4, marks.fbm(u * 8.0, v * 48.0, 2));
        let scar = smoothstep(0.36, 0.52, broad.fbm(u * 4.0, v * 12.0, 3));
        let light = 0.86 + 0.16 * broad.fbm(u * 8.0, v * 4.0, 3);
        let dark = (dash * 0.75).max(scar * 0.95);
        let [r, g, b] = mix([0.86, 0.83, 0.77], [0.1, 0.085, 0.075], dark);
        [r * light, g * light, b * light, 1.0]
    })
}

/// Leaves lying on the ground. Alpha is each leaf's place in the pile, so
/// showing only the highest values gives a thin scatter and showing all of
/// them a full carpet; 0 is bare ground.
pub fn fallen_leaves() -> Image {
    const S: i32 = 512;
    const COUNT: usize = 1500;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(45);
    let kinds = [
        ([0.42, 0.20, 0.06], [0.66, 0.34, 0.08]),
        ([0.72, 0.46, 0.07], [0.84, 0.62, 0.14]),
        ([0.46, 0.10, 0.05], [0.62, 0.20, 0.06]),
        ([0.24, 0.14, 0.08], [0.38, 0.23, 0.12]),
    ];
    for i in 0..COUNT {
        let (from, to) = kinds[rng.below(kinds.len())];
        let colour = scaled(mix(from, to, rng.unit()), rng.range(0.75, 1.05));
        let mut stamp = Image::new(44, 44);
        let direction = Vec2::from_angle(rng.range(0.0, std::f32::consts::TAU));
        let length = rng.range(20.0, 36.0);
        let base = Vec2::splat(22.0) - direction * length * 0.5;
        leaf(&mut stamp, base, direction, length, colour);
        let (left, top) = (rng.below(S as usize), rng.below(S as usize));
        let rank = 0.05 + 0.95 * (i + 1) as f32 / COUNT as f32;
        for y in 0..44 {
            for x in 0..44 {
                let [r, g, b, a] = stamp.get(x, y);
                if a > 0.5 {
                    let place = ((left + x) % S as usize, (top + y) % S as usize);
                    image.set(place.0, place.1, [r, g, b, rank]);
                }
            }
        }
    }
    image.bleed();
    image
}

/// One leaf on its own, to be coloured by whatever draws it.
pub fn single_leaf() -> Image {
    let mut image = Image::new(64, 64);
    let up = Vec2::NEG_Y;
    leaf(&mut image, Vec2::new(32.0, 62.0), up, 60.0, [0.8; 3]);
    image.bleed();
    image
}

/// A streak of falling rain.
pub fn raindrop() -> Image {
    Image::paint(8, 64, |x, y| {
        let across = 1.0 - ((x as f32 - 3.5) / 4.0).abs();
        let along = (y as f32 / 63.0 * std::f32::consts::PI).sin();
        [1.0, 1.0, 1.0, across * along]
    })
}

/// A flat spruce bough with rows of needles, growing up from the bottom.
pub fn spruce_sprig() -> Image {
    const S: f32 = 1024.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(61);
    let (root, tip) = (Vec2::new(S * 0.5, S * 0.995), Vec2::new(S * 0.5, S * 0.02));
    let mut twigs = Vec::new();
    for i in 0..24 {
        let t = 0.05 + 0.88 * i as f32 / 24.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let spread = (S * 0.47 * (1.0 - t).powf(0.7) * smoothstep(-0.15, 0.2, t)).max(S * 0.05);
        let from = root.lerp(tip, t);
        let reach = spread * rng.range(0.85, 1.05);
        twigs.push((
            from,
            from + Vec2::new(side * reach, -reach * rng.range(0.45, 0.7)),
        ));
    }
    twigs.push((root, tip));
    for &(from, to) in &twigs {
        stroke(&mut image, from, to, (6.0, 3.0), |_| [0.24, 0.17, 0.11]);
        let ahead = (to - from).normalize();
        let count = (from.distance(to) / 3.6) as usize;
        for k in 0..count {
            let t = k as f32 / count as f32;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let direction = Vec2::from_angle(side * rng.range(0.5, 1.0)).rotate(ahead);
            let start = from.lerp(to, t);
            let length = S * 0.043 * rng.range(0.75, 1.1) * (1.1 - 0.4 * t);
            let shade = rng.range(0.7, 1.1) * (0.8 + 0.35 * t);
            stroke(
                &mut image,
                start,
                start + direction * length,
                (3.4, 1.6),
                |n| {
                    let light = shade * (0.75 + 0.45 * n);
                    [0.17 * light, 0.33 * light, 0.18 * light]
                },
            );
        }
    }
    let mut image = image.halve().halve();
    image.bleed();
    image
}

/// Tufts of long needles at the ends of a twig.
pub fn pine_sprig() -> Image {
    const S: f32 = 1024.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(63);
    let root = Vec2::new(S * 0.5, S * 0.99);
    for i in 0..15 {
        let angle = -std::f32::consts::FRAC_PI_2 + rng.range(-1.1, 1.1);
        let start = root.lerp(Vec2::new(S * 0.5, S * 0.35), i as f32 / 15.0);
        let ahead = Vec2::from_angle(angle);
        let reach = S * rng.range(0.16, 0.38);
        let end = (start + ahead * reach).clamp(Vec2::splat(S * 0.13), Vec2::splat(S * 0.9));
        stroke(&mut image, root.lerp(start, 0.8), start, (8.0, 6.0), |_| {
            [0.3, 0.19, 0.12]
        });
        stroke(&mut image, start, end, (6.0, 3.0), |_| [0.32, 0.21, 0.13]);
        for k in 0..150 {
            let t = rng.range(0.35, 1.0);
            let from = start.lerp(end, t);
            let turn = rng.range(-1.25, 1.25);
            let direction = Vec2::from_angle(turn).rotate(ahead);
            let length = S * rng.range(0.07, 0.125);
            let light = rng.range(0.7, 1.05) * (0.72 + 0.35 * k as f32 / 150.0);
            stroke(
                &mut image,
                from,
                from + direction * length,
                (3.4, 1.8),
                |n| {
                    let light = light * (0.75 + 0.45 * n);
                    [0.25 * light, 0.4 * light, 0.22 * light]
                },
            );
        }
    }
    let mut image = image.halve().halve();
    image.bleed();
    image
}

/// Flaking orange bark.
pub fn pine_bark() -> Image {
    let bark = bark().colour;
    Image::paint(bark.width, bark.height, |x, y| {
        let [r, g, b, a] = bark.get(x, y);
        [r * 1.45, g * 0.98, b * 0.72, a]
    })
}

/// One arching frond, wide at the foot and running out to a point.
pub fn fern_frond() -> Image {
    const S: f32 = 512.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(64);
    let (root, tip) = (Vec2::new(S * 0.5, S), Vec2::new(S * 0.5, S * 0.02));
    stroke(&mut image, root, tip, (6.0, 2.0), |_| [0.3, 0.32, 0.12]);
    const PAIRS: usize = 22;
    for i in 0..PAIRS {
        let t = 0.1 + 0.88 * i as f32 / PAIRS as f32;
        let reach = S * 0.46 * (1.0 - t).powf(0.75) * smoothstep(0.0, 0.25, t) + 8.0;
        for side in [-1.0, 1.0] {
            let from = root.lerp(tip, t);
            let ahead = Vec2::new(side, -0.42).normalize();
            let light = rng.range(0.8, 1.1) * (0.75 + 0.35 * t);
            // Each side branch is a row of small leaflets.
            let count = (reach / 9.0) as usize + 1;
            for k in 0..=count {
                let u = k as f32 / count as f32;
                let at = from + ahead * reach * u;
                let size = 15.0 * (1.0 - 0.75 * u) * (1.0 - 0.4 * t);
                for half in [-1.0, 1.0] {
                    let direction = Vec2::from_angle(half * 1.15).rotate(ahead);
                    let glow = light * (0.85 + 0.25 * u);
                    stroke(&mut image, at, at + direction * size, (4.4, 1.6), |_| {
                        [0.26 * glow, 0.44 * glow, 0.12 * glow]
                    });
                }
            }
        }
    }
    let mut image = image.halve();
    image.bleed();
    image
}

/// Upright stems covered in tiny purple bells.
pub fn heather() -> Image {
    const S: f32 = 512.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(65);
    for i in 0..46 {
        let depth = i as f32 / 46.0;
        let foot = Vec2::new(S * rng.range(0.25, 0.75), S);
        let lean = (foot.x / S - 0.5) * rng.range(0.5, 1.3);
        let height = S * rng.range(0.5, 0.95);
        let head = foot + Vec2::new(lean * height, -height).clamp_length_max(S * 0.95);
        let light = 0.6 + 0.5 * depth;
        stroke(&mut image, foot, head, (4.0, 2.0), |_| {
            [0.24 * light, 0.2 * light, 0.12 * light]
        });
        for k in 0..34 {
            let t = k as f32 / 34.0;
            let at = foot.lerp(head, t);
            let out = Vec2::new(rng.range(-14.0, 14.0), rng.range(-12.0, 3.0));
            let colour = if t > 0.5 + 0.2 * rng.unit() {
                mix([0.56, 0.3, 0.52], [0.72, 0.46, 0.66], rng.unit())
            } else {
                mix([0.2, 0.3, 0.12], [0.3, 0.38, 0.16], rng.unit())
            };
            stroke(&mut image, at, at + out, (4.6, 3.6), |_| {
                scaled(colour, light)
            });
        }
    }
    let mut image = image.halve();
    image.bleed();
    image
}

/// Tall blades by the water, some with a brown head.
pub fn reeds() -> Image {
    const S: f32 = 512.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(66);
    for i in 0..34 {
        let depth = i as f32 / 34.0;
        let x = S * rng.range(0.12, 0.88);
        let height = S * rng.range(0.55, 0.97);
        let lean = rng.range(-0.1, 0.1) * S;
        let light = 0.6 + 0.45 * depth;
        let hue = rng.unit();
        let top = Vec2::new(x + lean, S - height);
        stroke(&mut image, Vec2::new(x, S), top, (4.6, 1.4), |t| {
            let light = light * (0.55 + 0.5 * t);
            scaled(mix([0.34, 0.46, 0.16], [0.56, 0.54, 0.26], hue), light)
        });
        if hue > 0.66 {
            let along = (Vec2::new(x, S) - top).normalize();
            stroke(
                &mut image,
                top + along * 18.0,
                top + along * 74.0,
                (7.5, 7.5),
                |_| scaled([0.34, 0.2, 0.1], light),
            );
        }
    }
    let mut image = image.halve();
    image.bleed();
    image
}

/// Rows of rounded stones. Red and green hold the slope, blue a random value
/// for each stone, and alpha the height.
pub fn cobbles() -> Image {
    const ROWS: usize = 12;
    let (cells, rough) = (Noise::tiling(23, 64), Noise::tiling(24, 24));
    let n = GROUND_SIZE;
    let stone = |x: usize, y: usize| {
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        let row = v * ROWS as f32;
        let shift = if (row as usize).is_multiple_of(2) {
            0.0
        } else {
            0.5
        };
        let along = u * 8.0 + shift;
        let hash = cells.hash((along as i32) % 8, row as i32);
        let part = |by: u32| ((hash >> by) & 255) as f32 / 255.0;
        let from_middle = Vec2::new(
            (along.fract() - 0.5) * 2.0 / (0.86 + 0.08 * part(0)),
            (row.fract() - 0.5) * 2.0 / (0.82 + 0.1 * part(8)),
        );
        // A box with very round corners.
        let out = (from_middle.x.abs().powi(4) + from_middle.y.abs().powi(4)).powf(0.25);
        let dome = (1.0 - out.powi(3)).clamp(0.0, 1.0).powf(0.6);
        let grain = 0.1 * rough.fbm(u * 24.0, v * 24.0, 3);
        (dome * (0.75 + 0.25 * part(16)) + grain, part(24))
    };
    let heights: Vec<(f32, f32)> = (0..n * n).map(|i| stone(i % n, i / n)).collect();
    let h = |x: usize, y: usize| heights[(y % n) * n + x % n].0;
    Image::paint(n, n, |x, y| {
        let slope = Vec3::new(
            (h(x + n - 1, y) - h(x + 1, y)) * 2.2,
            (h(x, y + n - 1) - h(x, y + 1)) * 2.2,
            1.0,
        )
        .normalize();
        [
            slope.x * 0.5 + 0.5,
            slope.y * 0.5 + 0.5,
            heights[y * n + x].1,
            h(x, y),
        ]
    })
}

/// Snow lying on a bough, thickest along the twigs.
pub fn snowy(sprig: &Image) -> Image {
    let noise = Noise::new(62);
    let (w, h) = (sprig.width, sprig.height);
    let cover = |x: i32, y: i32| {
        let inside = x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h;
        if inside {
            sprig.get(x as usize, y as usize)[3]
        } else {
            0.0
        }
    };
    Image::paint(w, h, |x, y| {
        let [r, g, b, a] = sprig.get(x, y);
        // How closely packed the needles are here.
        let mut packed = 0.0;
        for dx in -2..=2 {
            for dy in -2..=2 {
                packed += cover(x as i32 + dx * 2, y as i32 + dy * 2) / 25.0;
            }
        }
        let lumps = noise.fbm(x as f32 / 22.0, y as f32 / 22.0, 3);
        let snow = smoothstep(0.42, 0.8, packed + lumps * 0.45) * 0.92;
        let light = 0.82 + 0.16 * noise.at(x as f32 / 5.0, y as f32 / 5.0);
        [
            lerp(r * 0.8, 0.86 * light, snow),
            lerp(g * 0.8, 0.91 * light, snow),
            lerp(b * 0.95, 0.98 * light, snow),
            a,
        ]
    })
}

/// A leafless twig dividing again and again, with frost on its upper side.
pub fn bare_twig() -> Image {
    const S: f32 = 1024.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(52);
    let mut twigs = vec![(
        Vec2::new(S * 0.5, S * 0.995),
        -std::f32::consts::FRAC_PI_2,
        S * 0.24,
        10.0f32,
        0,
    )];
    while let Some((from, angle, length, width, level)) = twigs.pop() {
        let mut at = from;
        let mut heading = angle;
        for k in 0..4 {
            heading += rng.range(-0.16, 0.16);
            let next = at + Vec2::from_angle(heading) * length / 4.0;
            let (a, b) = (
                width * (1.0 - 0.1 * k as f32),
                width * (0.9 - 0.1 * k as f32),
            );
            let light = rng.range(0.8, 1.15);
            stroke(&mut image, at, next, (a, b), |_| {
                [0.2 * light, 0.155 * light, 0.125 * light]
            });
            let frost = Vec2::new(0.0, -a * 0.6);
            stroke(
                &mut image,
                at + frost,
                next + frost,
                (a * 0.6, b * 0.6),
                |_| [0.76, 0.81, 0.88],
            );
            at = next;
            if level < 4 && k > 0 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                twigs.push((
                    at,
                    heading + side * rng.range(0.45, 0.85),
                    length * rng.range(0.6, 0.8),
                    (width * 0.62).max(3.2),
                    level + 1,
                ));
            }
        }
    }
    let mut image = image.halve().halve();
    image.bleed();
    image
}

/// Wind-packed snow: soft lumps with a fine grain.
pub fn snow() -> GroundTexture {
    let (lumps, grain) = (Noise::tiling(101, 5), Noise::tiling(102, 128));
    ground_texture(
        5.0,
        move |u, v| {
            0.5 + 0.42 * lumps.fbm(u * 5.0, v * 5.0, 4) + 0.045 * grain.at(u * 128.0, v * 128.0)
        },
        |_, _, h| {
            let light = 0.84 + 0.14 * h;
            [light * 0.955, light * 0.98, light]
        },
    )
}

/// Lake ice seen from above: how white the cracks and bubbles are (red),
/// deeper cracks (green), and dusting snow (blue).
pub fn ice_marks() -> Image {
    let (cells, fine, broad) = (
        Noise::tiling(111, 5),
        Noise::tiling(112, 12),
        Noise::tiling(113, 4),
    );
    // Close to 1 along the border between two cells.
    let crack = |cells: Noise, count: i32, u: f32, v: f32, width: f32| {
        let wander = 0.22 * fine.fbm(u * 12.0, v * 12.0, 3);
        let p = Vec2::new(u, v) * count as f32 + wander;
        let (cx, cy) = (p.x.floor() as i32, p.y.floor() as i32);
        let (mut first, mut second) = (f32::MAX, f32::MAX);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let hash = cells.hash(cx + dx, cy + dy);
                let part = |shift: u32| ((hash >> shift) & 255) as f32 / 255.0;
                let centre = Vec2::new((cx + dx) as f32 + part(0), (cy + dy) as f32 + part(8));
                let d = p.distance(centre);
                if d < first {
                    second = first;
                    first = d;
                } else if d < second {
                    second = d;
                }
            }
        }
        smoothstep(width, 0.0, second - first)
    };
    Image::paint(512, 512, |x, y| {
        let (u, v) = (x as f32 / 512.0, y as f32 / 512.0);
        let bubbles = smoothstep(0.55, 0.8, pebbles(cells, 40, u, v).0)
            * smoothstep(0.1, 0.5, broad.fbm(u * 4.0, v * 4.0, 3));
        let sharp = crack(cells, 5, u, v, 0.028).max(crack(fine, 12, u, v, 0.03) * 0.45);
        [
            (sharp + bubbles * 0.5).min(1.0),
            crack(broad, 4, u, v, 0.12),
            0.5 + 0.62 * broad.fbm(u * 4.0, v * 4.0, 5),
            1.0,
        ]
    })
}

/// Film-like colour grading: what a screen colour turns into.
pub fn grade(season: Season, colour: Vec3) -> Vec3 {
    let light = colour.dot(Vec3::new(0.3, 0.59, 0.11));
    let (shadows, highlights, saturation) = match season {
        Season::Summer => (Vec3::new(0.98, 1.0, 1.02), Vec3::new(1.03, 1.0, 0.95), 1.05),
        Season::Spring => (
            Vec3::new(0.97, 1.0, 1.04),
            Vec3::new(1.01, 1.01, 0.97),
            1.06,
        ),
        Season::Autumn => (Vec3::new(1.0, 0.98, 0.98), Vec3::new(1.05, 1.0, 0.9), 1.0),
        Season::Winter => (Vec3::new(0.95, 1.0, 1.05), Vec3::new(1.05, 1.0, 0.94), 0.94),
    };
    let tint = shadows.lerp(highlights, smoothstep(0.15, 0.75, light));
    let rich = Vec3::splat(light).lerp(colour, saturation) * tint;
    // A gentle S curve.
    let curve = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        lerp(x, x * x * (3.0 - 2.0 * x), 0.25)
    };
    Vec3::new(curve(rich.x), curve(rich.y), curve(rich.z))
}

/// A clump of blades with a few seed heads.
pub fn grass_tuft() -> Image {
    tuft(false)
}

/// A clump of grass with wild flowers standing in it.
pub fn flower_tuft() -> Image {
    tuft(true)
}

fn tuft(flowers: bool) -> Image {
    const S: f32 = 512.0;
    let mut image = Image::new(S as usize, S as usize);
    let mut rng = Rng::new(71);
    for i in 0..85 {
        let depth = i as f32 / 85.0;
        let x = S * (0.5 + rng.range(-0.3, 0.3));
        let height = S * rng.range(0.4, 0.95) * (1.1 - 0.35 * depth);
        let lean = (x / S - 0.5) * rng.range(0.4, 1.3) * S * 0.75 + rng.range(-30.0, 30.0);
        let (hue, light) = (rng.unit(), 0.6 + 0.5 * depth);
        let mut last = Vec2::new(x, S);
        for k in 1..=7 {
            let t = k as f32 / 7.0;
            let next = Vec2::new(x + lean * t * t, S - height * (t - 0.12 * t * t));
            let width = |t: f32| 5.0 * (1.0 - t).powf(0.6) + 0.8;
            stroke(
                &mut image,
                last,
                next,
                (width(t - 1.0 / 7.0), width(t)),
                |u| {
                    let up = light * (0.5 + 0.6 * (t + (u - 1.0) / 7.0));
                    [
                        lerp(0.30, 0.52, hue) * up,
                        lerp(0.44, 0.50, hue) * up,
                        lerp(0.14, 0.22, hue) * up,
                    ]
                },
            );
            last = next;
        }
        if hue > 0.86 {
            stroke(
                &mut image,
                last,
                last + Vec2::new(lean * 0.05, -26.0),
                (6.0, 2.0),
                |_| [0.62, 0.53, 0.32],
            );
        }
    }
    if flowers {
        let kinds = [
            ([0.96, 0.95, 0.92], [0.9, 0.68, 0.1]),
            ([0.98, 0.82, 0.12], [0.8, 0.5, 0.06]),
            ([0.58, 0.42, 0.86], [0.95, 0.85, 0.4]),
        ];
        for i in 0..17 {
            let x = S * rng.range(0.2, 0.8);
            let foot = Vec2::new(S * 0.5 + (x - S * 0.5) * 0.7, S);
            let head = Vec2::new(x, S * rng.range(0.12, 0.6));
            stroke(&mut image, foot, head, (3.0, 2.4), |_| [0.26, 0.42, 0.12]);
            let (petal, eye) = kinds[i % kinds.len()];
            let size = rng.range(19.0, 27.0);
            flower(&mut image, head, size, rng.range(0.0, 1.2), petal, eye);
        }
    }
    let mut image = image.halve();
    image.bleed();
    image
}

/// Four unrelated repeating noises, one per channel, for shaders.
pub fn noise_map() -> Image {
    let layers = [1, 2, 3, 4].map(|seed| Noise::tiling(seed, 6));
    Image::paint(256, 256, |x, y| {
        let (u, v) = (x as f32 / 256.0 * 6.0, y as f32 / 256.0 * 6.0);
        layers.map(|noise| 0.5 + 0.62 * noise.fbm(u, v, 5))
    })
}

/// Black arrows on yellow for corner signs, pointing right.
pub fn arrow_board() -> Image {
    Image::paint(96, 48, |x, y| {
        let border = x < 3 || y < 3 || x > 92 || y > 44;
        let across = (y as f32 - 23.5).abs();
        let along = (x as f32 + across + 4.0) % 32.0;
        if border || along < 14.0 {
            [0.05, 0.05, 0.05, 1.0]
        } else {
            [0.98, 0.78, 0.1, 1.0]
        }
    })
}

/// Soft round puff for dust.
pub fn puff() -> Image {
    let noise = Noise::new(81);
    Image::paint(64, 64, |x, y| {
        let p = Vec2::new(x as f32 - 31.5, y as f32 - 31.5) / 32.0;
        let lumps = 0.28 * noise.fbm(x as f32 / 14.0, y as f32 / 14.0, 3);
        let alpha = smoothstep(1.0, 0.1, p.length() + lumps) * smoothstep(1.0, 0.8, p.length());
        [1.0, 1.0, 1.0, alpha * 0.75]
    })
}

/// Spider-web cracks for broken glass.
pub fn cracks() -> Image {
    let mut image = Image::paint(128, 128, |_, _| [0.09, 0.11, 0.13, 1.0]);
    let mut rng = Rng::new(91);
    let centre = Vec2::new(70.0, 58.0);
    let rays: Vec<f32> = (0..15)
        .map(|i| i as f32 * 0.419 + rng.range(-0.14, 0.14))
        .collect();
    let white = |_| [0.72, 0.77, 0.8];
    for (i, &angle) in rays.iter().enumerate() {
        let mut last = centre;
        for k in 1..7 {
            let radius = k as f32 * 15.0;
            let bent = angle + rng.range(-0.06, 0.06);
            let next = centre + Vec2::from_angle(bent) * radius;
            stroke(&mut image, last, next, (0.75, 0.75), white);
            if k < 5 && rng.chance(0.7) {
                let other = centre + Vec2::from_angle(rays[(i + 1) % rays.len()]) * radius * 0.96;
                stroke(&mut image, next, other, (0.6, 0.6), white);
            }
            last = next;
        }
    }
    image
}

/// Pictures of a mesh from the front and from the side, next to each other.
/// Used as the far-away version of a tree.
///
/// `extent` is the half width and height that each picture covers.
pub fn picture(parts: &[(&Mesh, &Image)], extent: Vec2, width: usize, height: usize) -> Image {
    let mut image = Image::new(width * 2, height);
    for view in 0..2 {
        let mut depths = vec![f32::MAX; width * height];
        let place = |p: Vec3| {
            let (across, depth) = if view == 0 { (p.x, -p.z) } else { (-p.z, -p.x) };
            Vec3::new(
                (across / extent.x * 0.5 + 0.5) * width as f32,
                (1.0 - p.y / extent.y) * height as f32,
                depth,
            )
        };
        for (mesh, skin) in parts {
            for face in mesh.indices.as_chunks::<3>().0 {
                let ids = [0, 1, 2].map(|k| face[k] as usize);
                let p = ids.map(|i| place(mesh.positions[i]));
                draw_triangle(&p, width, height, |x, y, w| {
                    let blend = |f: &dyn Fn(usize) -> f32| -> f32 {
                        (0..3).map(|k| f(ids[k]) * w[k]).sum()
                    };
                    let depth: f32 = (0..3).map(|k| p[k].z * w[k]).sum();
                    let spot = y * width + x;
                    if depth >= depths[spot] {
                        return;
                    }
                    let wrap =
                        |v: f32, n: usize| ((v.rem_euclid(1.0) * n as f32) as usize).min(n - 1);
                    let texel = skin.get(
                        wrap(blend(&|i| mesh.uvs[i].x), skin.width),
                        wrap(blend(&|i| mesh.uvs[i].y.min(0.9999)), skin.height),
                    );
                    if texel[3] < 0.4 {
                        return;
                    }
                    depths[spot] = depth;
                    let shade = [0, 1, 2].map(|c| texel[c] * blend(&|i| mesh.colours[i][c]));
                    image.set(view * width + x, y, [shade[0], shade[1], shade[2], 1.0]);
                });
            }
        }
    }
    image.bleed();
    image
}

/// Calls `f` with each covered pixel and its weights towards the corners.
fn draw_triangle(
    p: &[Vec3; 3],
    width: usize,
    height: usize,
    mut f: impl FnMut(usize, usize, [f32; 3]),
) {
    let edge = |a: Vec3, b: Vec3, x: f32, y: f32| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
    let area = edge(p[0], p[1], p[2].x, p[2].y);
    if area.abs() < 1e-3 {
        return;
    }
    let low = p[0].min(p[1]).min(p[2]).max(Vec3::ZERO);
    let high = p[0].max(p[1]).max(p[2]);
    for y in low.y as usize..(high.y.max(0.0) as usize + 1).min(height) {
        for x in low.x as usize..(high.x.max(0.0) as usize + 1).min(width) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w = [
                edge(p[1], p[2], px, py) / area,
                edge(p[2], p[0], px, py) / area,
                edge(p[0], p[1], px, py) / area,
            ];
            if w.iter().all(|w| *w >= 0.0) {
                f(x, y, w);
            }
        }
    }
}
