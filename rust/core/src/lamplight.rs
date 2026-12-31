//! Light of the street lamps and shop windows on the ground, worked out once
//! for the whole city.

use glam::{Vec2, Vec3};

use crate::city::City;
use crate::city_model::{Front, LAMP_HEIGHT, LAMP_REACH};
use crate::scenery::Lamp;

pub const WARM: Vec3 = Vec3::new(1.0, 0.58, 0.25);
pub const COOL: Vec3 = Vec3::new(0.72, 0.86, 1.0);
const SHOP: Vec3 = Vec3::new(1.0, 0.8, 0.52);
/// Metres between the map's points.
const SPACING: f32 = 1.5;
/// Beyond this a lamp's light is too weak to see.
const REACH: f32 = 24.0;
/// Light that the brightest value in the map stands for. A lamp gives 1 right
/// below it.
pub const BRIGHTEST: f32 = 1.6;

impl Lamp {
    /// Where its light comes from.
    pub fn head(&self) -> Vec3 {
        let at = self.foot + self.out * LAMP_REACH;
        Vec3::new(at.x, LAMP_HEIGHT, at.y)
    }

    pub fn colour(&self) -> Vec3 {
        if self.warm { WARM } else { COOL }
    }
}

pub struct LampLight {
    pub corner: Vec2,
    /// Metres from one side of the map to the other.
    pub size: Vec2,
    pub width: usize,
    /// Red, green and blue of every point in turn.
    pub light: Vec<u8>,
}

impl LampLight {
    pub fn cast(city: &City, lamps: &[Lamp], fronts: &[Vec<Front>]) -> LampLight {
        let ends = |lines: &[f32]| (lines[0], lines[lines.len() - 1]);
        let ((left, right), (top, bottom)) = (ends(&city.streets[0]), ends(&city.streets[1]));
        let corner = Vec2::new(left, top) - 20.0;
        let across = ((Vec2::new(right, bottom) + 20.0 - corner) / SPACING).ceil();
        let (width, height) = (across.x as usize, across.y as usize);
        let mut light = vec![Vec3::ZERO; width * height];
        // Adds something's light to the points near it.
        let mut shine = |at: Vec2, reach: f32, strength: &dyn Fn(Vec2) -> Vec3| {
            let low = ((at - reach - corner) / SPACING)
                .max(Vec2::ZERO)
                .as_usizevec2();
            let high = ((at + reach - corner) / SPACING)
                .max(Vec2::ZERO)
                .as_usizevec2();
            for z in low.y..high.y.min(height) {
                for x in low.x..high.x.min(width) {
                    let point = corner + (Vec2::new(x as f32, z as f32) + 0.5) * SPACING;
                    light[z * width + x] += strength(point);
                }
            }
        };
        for lamp in lamps {
            let (head, colour) = (lamp.head(), lamp.colour());
            let at = Vec2::new(head.x, head.z);
            shine(at, REACH, &|point| {
                let away = point.distance_squared(at) / (LAMP_HEIGHT * LAMP_HEIGHT);
                let edge = 1.0 - (point.distance(at) / REACH).min(1.0).powi(2);
                colour * edge / ((1.0 + away) * (1.0 + away).sqrt())
            });
        }
        for front in fronts.iter().flatten().filter(|front| front.shop) {
            let middle = (front.from + front.to) / 2.0;
            let half = front.from.distance(front.to) / 2.0;
            let out = front.out();
            shine(middle, half + 7.0, &|point| {
                let from = point - middle;
                let beside = (from.dot(out.perp()).abs() - half).max(0.0);
                let away = Vec2::new(beside, from.dot(out)).length();
                SHOP * 0.55 * (1.0 - away / 7.0).max(0.0).powi(2)
            });
        }
        LampLight {
            corner,
            size: Vec2::new(width as f32, height as f32) * SPACING,
            width,
            light: light
                .iter()
                .flat_map(|light| {
                    (light / BRIGHTEST)
                        .to_array()
                        .map(|x| (x.min(1.0).sqrt() * 255.0) as u8)
                })
                .collect(),
        }
    }
}
