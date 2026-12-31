//! Rows of stars, each with a few words.

use godot::classes::{Control, IControl};
use godot::prelude::*;

use crate::look;

/// What a star that is still to be had looks like.
const EMPTY: Color = Color::from_rgba(0.98, 0.95, 0.88, 0.2);
/// How deep the notches of a star go, as a share of its size.
const NOTCH: f32 = 0.45;
/// Space after a row and before its words, compared to a star.
const AFTER: f32 = 1.2;

pub struct Row {
    pub earned: usize,
    pub of: usize,
    pub says: String,
}

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct Stars {
    /// How wide a star is.
    #[export]
    #[init(val = 26.0)]
    star: f32,
    rows: Vec<Row>,
    base: Base<Control>,
}

#[godot_api]
impl IControl for Stars {
    /// One row after the other, from left to right.
    fn draw(&mut self) {
        let Some(font) = self.base().get_theme_default_font() else {
            return;
        };
        let rows = std::mem::take(&mut self.rows);
        let size = self.star;
        let letters = (size * 0.95) as i32;
        let middle = self.base().get_size().y / 2.0;
        let mut left = 0.0;
        let mut draw = self.base_mut();
        for row in &rows {
            for i in 0..row.of {
                let colour = if i < row.earned { look::ACCENT } else { EMPTY };
                let centre = Vector2::new(left + size / 2.0, middle);
                draw.draw_colored_polygon(&star(centre, size / 2.0), colour);
                left += size * 1.08;
            }
            if !row.says.is_empty() {
                left += size * 0.3;
                let at = Vector2::new(left, middle + size * 0.33);
                draw.draw_string_ex(&font, at, &row.says)
                    .font_size(letters)
                    .modulate(look::INK)
                    .done();
                let words = font.get_string_size_ex(&row.says).font_size(letters).done();
                left += words.x;
            }
            left += size * AFTER;
        }
        drop(draw);
        self.rows = rows;
    }
}

impl Stars {
    pub fn show_rows(&mut self, rows: Vec<Row>) {
        self.rows = rows;
        let height = self.star * 1.25;
        let mut control = self.base_mut();
        control.set_custom_minimum_size(Vector2::new(0.0, height));
        control.queue_redraw();
    }
}

fn star(centre: Vector2, reach: f32) -> PackedVector2Array {
    let corners = (0..10).map(|i| {
        let far = if i % 2 == 0 { reach } else { reach * NOTCH };
        let turn = i as f32 * std::f32::consts::PI / 5.0;
        centre + Vector2::new(turn.sin(), -turn.cos()) * far
    });
    corners.collect()
}
