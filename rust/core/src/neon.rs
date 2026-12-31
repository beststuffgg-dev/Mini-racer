//! Shop names in neon tubes.

use glam::Vec2;

use crate::smoothstep;
use crate::texture::Image;

/// From top to bottom of the picture.
pub const WORDS: [&str; 16] = [
    "HOTEL", "BAR", "CAFE", "RADIO", "DINER", "CINEMA", "PIZZA", "ARCADE", "TYRES", "NOODLES",
    "MUSIC", "OPEN 24H", "RAMEN", "CLUB", "BOOKS", "TAXI",
];
const WIDTH: usize = 320;
const ROW: usize = 80;

/// Lines of tube that make up a letter, on a grid 4 wide and 6 high with its
/// origin at the top left.
fn strokes(letter: char) -> &'static [&'static [(u8, u8)]] {
    match letter {
        'A' => &[&[(0, 6), (0, 2), (2, 0), (4, 2), (4, 6)], &[(0, 4), (4, 4)]],
        'B' => &[
            &[(0, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)],
            &[(3, 3), (4, 4), (4, 5), (3, 6), (0, 6), (0, 0)],
        ],
        'C' => &[&[
            (4, 1),
            (3, 0),
            (1, 0),
            (0, 1),
            (0, 5),
            (1, 6),
            (3, 6),
            (4, 5),
        ]],
        'D' => &[&[(0, 0), (2, 0), (4, 2), (4, 4), (2, 6), (0, 6), (0, 0)]],
        'E' => &[&[(4, 0), (0, 0), (0, 6), (4, 6)], &[(0, 3), (3, 3)]],
        'F' => &[&[(4, 0), (0, 0), (0, 6)], &[(0, 3), (3, 3)]],
        'H' => &[&[(0, 0), (0, 6)], &[(4, 0), (4, 6)], &[(0, 3), (4, 3)]],
        'I' => &[&[(2, 0), (2, 6)]],
        'K' => &[&[(0, 0), (0, 6)], &[(4, 0), (0, 3), (4, 6)]],
        'L' => &[&[(0, 0), (0, 6), (4, 6)]],
        'M' => &[&[(0, 6), (0, 0), (2, 3), (4, 0), (4, 6)]],
        'N' => &[&[(0, 6), (0, 0), (4, 6), (4, 0)]],
        'O' => &[&[
            (1, 0),
            (3, 0),
            (4, 1),
            (4, 5),
            (3, 6),
            (1, 6),
            (0, 5),
            (0, 1),
            (1, 0),
        ]],
        'P' => &[&[(0, 6), (0, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)]],
        'R' => &[
            &[(0, 6), (0, 0), (3, 0), (4, 1), (4, 2), (3, 3), (0, 3)],
            &[(2, 3), (4, 6)],
        ],
        'S' => &[&[
            (4, 1),
            (3, 0),
            (1, 0),
            (0, 1),
            (0, 2),
            (1, 3),
            (3, 3),
            (4, 4),
            (4, 5),
            (3, 6),
            (1, 6),
            (0, 5),
        ]],
        'T' => &[&[(0, 0), (4, 0)], &[(2, 0), (2, 6)]],
        'U' => &[&[(0, 0), (0, 5), (1, 6), (3, 6), (4, 5), (4, 0)]],
        'X' => &[&[(0, 0), (4, 6)], &[(4, 0), (0, 6)]],
        'Y' => &[&[(0, 0), (2, 3), (4, 0)], &[(2, 3), (2, 6)]],
        'Z' => &[&[(0, 0), (4, 0), (0, 6), (4, 6)]],
        '2' => &[&[(0, 1), (1, 0), (3, 0), (4, 1), (4, 2), (0, 6), (4, 6)]],
        '4' => &[&[(3, 6), (3, 0), (0, 4), (4, 4)]],
        _ => &[],
    }
}

/// Every word below the last: the tubes in red, and their glow on the board
/// behind them in green.
pub fn lettering() -> Image {
    let rows: Vec<Vec<(Vec2, Vec2)>> = WORDS.iter().map(|word| tubes(word)).collect();
    Image::paint(WIDTH, ROW * WORDS.len(), |x, y| {
        let at = Vec2::new(x as f32, (y % ROW) as f32);
        let away = rows[y / ROW]
            .iter()
            .map(|&(from, to)| {
                let along = to - from;
                let t = ((at - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
                at.distance_squared(from + along * t)
            })
            .fold(f32::MAX, f32::min)
            .sqrt();
        // Nothing may spill into the next word.
        let edge = at.y.min(ROW as f32 - 1.0 - at.y).min(at.x);
        let edge = edge.min(WIDTH as f32 - 1.0 - at.x);
        let glow = (-away / 7.0).exp() * smoothstep(0.0, 8.0, edge);
        [smoothstep(3.4, 1.4, away), glow, 0.0, 1.0]
    })
}

fn tubes(word: &str) -> Vec<(Vec2, Vec2)> {
    let count = word.chars().count() as f32;
    // Letters are 4 wide with 2 between them.
    let unit = ((WIDTH as f32 - 36.0) / (6.0 * count - 2.0)).min((ROW as f32 - 30.0) / 6.0);
    let corner = Vec2::new(
        (WIDTH as f32 - unit * (6.0 * count - 2.0)) / 2.0,
        ROW as f32 / 2.0 - 3.0 * unit,
    );
    let mut tubes = Vec::new();
    for (i, letter) in word.chars().enumerate() {
        let at = |(x, y): (u8, u8)| {
            corner + Vec2::new(f32::from(x) + 6.0 * i as f32, f32::from(y)) * unit
        };
        for line in strokes(letter) {
            tubes.extend(line.windows(2).map(|ends| (at(ends[0]), at(ends[1]))));
        }
    }
    tubes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_can_be_drawn() {
        for letter in WORDS.iter().flat_map(|word| word.chars()) {
            assert!(letter == ' ' || !strokes(letter).is_empty(), "{letter}");
        }
    }
}
