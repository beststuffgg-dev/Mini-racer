//! Pictures of smoked glass for the interface: a disc or a box with round
//! corners, with a lit rim, a clear middle and a soft shadow below.

use glam::{Vec2, Vec3};

use crate::smoothstep;
use crate::texture::Image;

/// Room around the shape for its shadow, in interface units.
pub const MARGIN: f32 = 26.0;
/// Pixels per interface unit, to stay sharp on dense screens.
const SCALE: f32 = 2.0;

/// Where the light comes from; screen coordinates, so up is negative.
const LIGHT: Vec2 = Vec2::new(-0.5, -0.866);

#[derive(Clone, Copy)]
pub struct Glass {
    /// From the middle of the shape to where its round corners start.
    pub half: Vec2,
    pub radius: f32,
    pub tint: Vec3,
    /// How much of what is behind the middle is hidden, 0 to 1.
    pub body: f32,
    /// How brightly the whole rim is lit, on top of the light it catches.
    pub rim: f32,
    /// How dark its shadow is.
    pub shadow: f32,
}

impl Glass {
    /// Size of the picture in interface units.
    pub fn size(&self) -> Vec2 {
        (self.half.abs() + self.radius + MARGIN) * 2.0
    }

    /// Distance to the edge, negative inside, and which way is out.
    fn edge(&self, at: Vec2) -> (f32, Vec2) {
        let half = self.half.abs();
        let out = at - at.clamp(-half, half);
        (out.length() - self.radius, out.normalize_or(Vec2::NEG_Y))
    }

    fn at(&self, at: Vec2) -> [f32; 4] {
        let (depth, out) = self.edge(at);
        // Light catches the rim facing it, and leaves through the far one.
        let facing = out.dot(LIGHT);
        let caught = facing.max(0.0).powi(2) + 0.55 * (-facing).max(0.0).powi(3);
        let line = smoothstep(-2.6, -1.4, depth);
        let bend = smoothstep(-0.42 * self.radius, 0.0, depth);
        let sheen = smoothstep(0.2, 1.0, -at.y / (self.half.y.abs() + self.radius));

        let warm = Vec3::new(1.0, 0.84, 0.55);
        let mut light = 0.05 + 0.1 * sheen + 0.5 * bend.powi(2) * caught;
        light += line * (0.3 + 0.7 * caught).max(self.rim);
        let light = light.min(1.0);
        let body = self.body + (1.0 - self.body) * 0.28 * bend;
        let colour = self.tint.lerp(warm, light);
        let cover = body + (1.0 - body) * light;

        let inside = smoothstep(0.6, -0.6, depth);
        let (below, _) = self.edge(at - Vec2::new(0.0, 7.0));
        let shadow = self.shadow * smoothstep(MARGIN - 8.0, -10.0, below).powi(2);
        // The glass lies over its own shadow, which only shows outside it.
        let alpha = inside * cover + (1.0 - inside) * shadow;
        let colour = colour * (inside * cover / alpha.max(1e-4));
        [colour.x, colour.y, colour.z, alpha]
    }

    pub fn picture(&self) -> Image {
        let size = self.size();
        let pixels = (size * SCALE).ceil();
        Image::paint(pixels.x as usize, pixels.y as usize, |x, y| {
            self.at((Vec2::new(x as f32, y as f32) + 0.5) / SCALE - size / 2.0)
        })
    }
}
