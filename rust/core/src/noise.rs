use crate::lerp;

/// 2D gradient noise, optionally repeating every `period` cells.
#[derive(Clone, Copy)]
pub struct Noise {
    seed: u32,
    period: Option<i32>,
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self { seed, period: None }
    }

    pub fn tiling(seed: u32, period: i32) -> Self {
        Self {
            seed,
            period: Some(period),
        }
    }

    /// Random bits for a lattice cell.
    pub fn hash(&self, x: i32, y: i32) -> u32 {
        let (x, y) = match self.period {
            Some(p) => (x.rem_euclid(p), y.rem_euclid(p)),
            None => (x, y),
        };
        let mut h = self.seed ^ (x as u32).wrapping_mul(0x8DA6_B343);
        h ^= (y as u32).wrapping_mul(0xD816_3841);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        h ^ (h >> 15)
    }

    fn corner(&self, x: i32, y: i32, dx: f32, dy: f32) -> f32 {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match self.hash(x, y) & 7 {
            0 => dx,
            1 => -dx,
            2 => dy,
            3 => -dy,
            4 => (dx + dy) * D,
            5 => (dx - dy) * D,
            6 => (dy - dx) * D,
            _ => -(dx + dy) * D,
        }
    }

    /// Roughly `-1.0..1.0`.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let (fx, fy) = (x.floor(), y.floor());
        let (ix, iy) = (fx as i32, fy as i32);
        let (dx, dy) = (x - fx, y - fy);
        let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (u, v) = (fade(dx), fade(dy));
        let top = lerp(
            self.corner(ix, iy, dx, dy),
            self.corner(ix + 1, iy, dx - 1.0, dy),
            u,
        );
        let bottom = lerp(
            self.corner(ix, iy + 1, dx, dy - 1.0),
            self.corner(ix + 1, iy + 1, dx - 1.0, dy - 1.0),
            u,
        );
        lerp(top, bottom, v) * 1.5
    }

    /// Several octaves added together. Roughly `-1.0..1.0`.
    pub fn fbm(&self, x: f32, y: f32, octaves: u32) -> f32 {
        let (mut sum, mut amplitude, mut total, mut scale) = (0.0, 1.0, 0.0, 1);
        for octave in 0..octaves {
            let layer = Noise {
                seed: self.seed.wrapping_add(octave.wrapping_mul(0x9E37_79B9)),
                period: self.period.map(|p| p * scale),
            };
            sum += layer.at(x * scale as f32, y * scale as f32) * amplitude;
            total += amplitude;
            amplitude *= 0.5;
            scale *= 2;
        }
        sum / total
    }
}
