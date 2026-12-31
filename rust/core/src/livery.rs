//! The paint of a car: stripes, panel gaps, race number and mud.

use glam::{Vec2, Vec3};

use crate::blueprint::{Decal, View};
use crate::car_shape::{BodyShape, Stripes};
use crate::noise::Noise;
use crate::texture::Image;
use crate::{lerp, smoothstep};

/// Width and height of the livery texture.
pub(crate) const LIVERY: usize = 512;
/// Where the race number is kept: a corner that no panel shows.
pub(crate) const NUMBER_AT: Vec2 = Vec2::new(440.0, 443.0);
pub(crate) const NUMBER_SIZE: f32 = 66.0;

/// A spot on the livery with nothing but paint.
pub(crate) const PLAIN_UV: Vec2 = Vec2::new(0.006, 0.006);

/// Middle and half the height of the view from above.
const TOP_AT: f32 = 0.68;
const TOP_SIZE: f32 = 0.17;

/// Where a point lands on the livery texture: side view in the upper half,
/// top view in the lower half.
pub(crate) fn livery_uv(shape: &BodyShape, p: Vec3, from_above: bool) -> Vec2 {
    let along = (p.z - shape.front) / (shape.rear - shape.front);
    if from_above {
        Vec2::new(along, TOP_AT + p.x / (shape.half_width + 0.1) * TOP_SIZE)
    } else {
        Vec2::new(along, (1.0 - p.y / shape.roof_height) * 0.5)
    }
}

/// Digits 0 to 9 as rows of a 3 by 5 grid.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

fn draw_number(image: &mut Image, number: u8, x: usize, y: usize, scale: usize, colour: [f32; 3]) {
    // One digit alone stands in the middle.
    let (digits, x) = if number < 10 {
        (vec![number], x + 2 * scale)
    } else {
        (vec![number / 10, number % 10], x)
    };
    for (place, digit) in digits.into_iter().enumerate() {
        for (row, bits) in DIGITS[digit as usize].into_iter().enumerate() {
            for column in 0..3 {
                if bits >> (2 - column) & 1 == 1 {
                    image.fill_rect(
                        x + (place * 4 + column) * scale,
                        y + row * scale,
                        scale,
                        scale,
                        colour,
                    );
                }
            }
        }
    }
}

/// Paints a shape on the texture.
fn stick(image: &mut Image, shape: &BodyShape, decal: &Decal) {
    let from_above = decal.view == View::Top;
    let both = from_above && decal.outline.iter().all(|p| p.0 > 0.0);
    for side in if both { &[1.0, -1.0][..] } else { &[1.0] } {
        let corners: Vec<Vec2> = decal
            .outline
            .iter()
            .map(|&(a, b)| {
                let p = if from_above {
                    Vec3::new(a * side, 0.0, shape.front + b)
                } else {
                    Vec3::new(0.0, b, shape.front + a)
                };
                livery_uv(shape, p, from_above) * LIVERY as f32
            })
            .collect();
        let bound = |f: fn(f32, f32) -> f32, axis: usize| {
            let edge = corners.iter().map(|p| p[axis]).reduce(f).unwrap_or(0.0);
            edge.clamp(0.0, LIVERY as f32 - 1.0) as usize
        };
        for y in bound(f32::min, 1)..=bound(f32::max, 1) {
            for x in bound(f32::min, 0)..=bound(f32::max, 0) {
                if inside(&corners, Vec2::new(x as f32 + 0.5, y as f32 + 0.5)) {
                    let [r, g, b] = decal.colour;
                    image.set(x, y, [r, g, b, 1.0]);
                }
            }
        }
    }
}

fn inside(outline: &[Vec2], p: Vec2) -> bool {
    let next = outline.iter().cycle().skip(1);
    let crossed = outline.iter().zip(next).filter(|(a, b)| {
        (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y)
    });
    crossed.count() % 2 == 1
}

/// Low-resolution paint texture: stripes, panel gaps, race number and mud.
pub fn livery(shape: &BodyShape) -> Image {
    const W: usize = LIVERY;
    const H: usize = LIVERY;
    let length = shape.rear - shape.front;
    let column = |z: f32| ((z - shape.front) / length * W as f32) as usize;
    let row = |y: f32| ((1.0 - y / shape.roof_height) * 0.5 * H as f32) as usize;
    let second = [0.1, 0.13, 0.22];

    let mut image = Image::paint(W, H, |x, y| {
        let along = x as f32 / W as f32;
        let colour = if y < H / 2 {
            let height = (1.0 - y as f32 / (H / 2) as f32) * shape.roof_height;
            let band = |from: f32| match height - from {
                d if (0.0..0.13).contains(&d) => shape.accent,
                d if (-0.055..-0.02).contains(&d) => second,
                _ => shape.paint,
            };
            let lift = shape.sill - 0.27;
            match shape.style.stripes {
                Stripes::Sweep => band(lift + 0.42 + 0.26 * along + 0.1 * (along - 0.4).max(0.0)),
                Stripes::Sills => band(lift + 0.3),
                Stripes::Top => shape.paint,
                Stripes::TwoTone if height < lerp(shape.sill, shape.nose_height, 0.62) => {
                    shape.accent
                }
                Stripes::TwoTone => shape.paint,
                Stripes::None => shape.paint,
                Stripes::Line => {
                    let line = lerp(shape.sill, shape.nose_height, 0.8);
                    if (height - line).abs() < 0.018 {
                        shape.accent
                    } else {
                        shape.paint
                    }
                }
            }
        } else {
            // Top: twin stripes.
            let across = ((y as f32 / H as f32) - TOP_AT) / TOP_SIZE * (shape.half_width + 0.1);
            let bare = matches!(
                shape.style.stripes,
                Stripes::TwoTone | Stripes::Line | Stripes::None
            );
            match across.abs() {
                _ if bare => shape.paint,
                a if (0.07..0.24).contains(&a) => shape.accent,
                a if (0.27..0.3).contains(&a) => second,
                _ => shape.paint,
            }
        };
        [colour[0], colour[1], colour[2], 1.0]
    });

    for decal in shape.drawing.map_or(&[][..], |plan| plan.decals) {
        stick(&mut image, shape, decal);
    }

    // Door gaps and handles.
    let gap = [0.13, 0.13, 0.13];
    let middle = (shape.cowl_height + shape.tail_height) / 2.0;
    let (top, bottom) = (row(middle + 0.03), row(shape.sill + 0.06));
    let mut front = column(match shape.drawing {
        Some(plan) => shape.front + plan.doors[0],
        None => shape.screen_base + 0.12,
    });
    for door in shape.door_ends() {
        let rear = column(door + 0.02);
        for x in [front, rear] {
            image.fill_rect(x, top, 2, bottom - top, gap);
        }
        image.fill_rect(front, bottom, rear - front + 2, 2, gap);
        image.fill_rect(rear - 24, row(middle - 0.13), 15, 4, gap);
        front = rear;
    }

    // Race number.
    let (plate_x, plate_y) = (NUMBER_AT.x as usize, NUMBER_AT.y as usize);
    image.fill_rect(plate_x, plate_y, 66, 66, [0.96, 0.96, 0.94]);
    draw_number(
        &mut image,
        shape.style.number.unwrap_or(0),
        plate_x + 5,
        plate_y + 13,
        8,
        [0.05, 0.05, 0.06],
    );

    // Dried mud, thickest low down and behind the wheels.
    let noise = Noise::new(5);
    for y in 0..H / 2 {
        let height = (1.0 - y as f32 / (H / 2) as f32) * shape.roof_height;
        for x in 0..W {
            let z = shape.front + x as f32 / W as f32 * length;
            let behind = [shape.front_axle, shape.rear_axle]
                .into_iter()
                .map(|axle| smoothstep(0.95, 0.35, (z - axle - 0.15).abs()))
                .fold(0.0, f32::max);
            let splash = noise.fbm(x as f32 / 26.0, y as f32 / 16.0, 4) * 0.55 + 0.35;
            let mud = smoothstep(
                0.0,
                0.4,
                splash * (0.55 + 0.6 * behind) - (height - shape.sill + 0.02) * 1.15,
            ) * 0.85;
            let old = image.get(x, y);
            let brown = [0.40, 0.32, 0.23];
            image.set(
                x,
                y,
                [
                    lerp(old[0], brown[0], mud),
                    lerp(old[1], brown[1], mud),
                    lerp(old[2], brown[2], mud),
                    1.0,
                ],
            );
        }
    }
    image
}
