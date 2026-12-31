//! The smoked glass and gold that every panel and button is made of.

use godot::builtin::Side;
use godot::classes::{ImageTexture, StyleBoxEmpty, StyleBoxTexture, Theme};
use godot::prelude::*;
use racer_core::glam::Vec2;
use racer_core::glass::{Glass, MARGIN};

use crate::convert;

pub const DARK: Color = Color::from_rgb(0.09, 0.07, 0.055);
pub const INK: Color = Color::from_rgb(0.98, 0.95, 0.88);
pub const FAINT: Color = Color::from_rgb(0.76, 0.71, 0.63);
pub const ACCENT: Color = Color::from_rgb(1.0, 0.75, 0.3);
pub const DANGER: Color = Color::from_rgb(1.0, 0.36, 0.26);
pub const GOOD: Color = Color::from_rgb(0.42, 0.86, 0.5);

pub const SMOKE: [f32; 3] = [0.07, 0.055, 0.045];
pub const GOLD: [f32; 3] = [0.93, 0.62, 0.2];

/// A picture of glass and the size to draw it at.
#[derive(Clone)]
pub struct Pane {
    pub picture: Gd<ImageTexture>,
    pub size: Vector2,
}

/// See-through glass, `half` from its middle to where its round ends start.
pub fn glass(half: Vector2, radius: f32, tint: [f32; 3], body: f32) -> Glass {
    Glass {
        half: Vec2::new(half.x, half.y),
        radius,
        tint: tint.into(),
        body,
        rim: 0.0,
        shadow: 0.6,
    }
}

pub fn pane(glass: &Glass) -> Pane {
    let size = glass.size();
    let mut picture = convert::texture(&glass.picture());
    // Drawn with more pixels than it takes up, to stay sharp.
    picture.set_size_override(Vector2i::new(size.x as i32, size.y as i32));
    Pane {
        picture,
        size: Vector2::new(size.x, size.y),
    }
}

/// Glass that stretches to any size with its corners left as they are.
pub fn stretchy(radius: f32, tint: [f32; 3], body: f32) -> Glass {
    glass(Vector2::splat(4.0), radius, tint, body)
}

/// `inside` is the room between the edge and what it holds.
pub fn style(glass: &Glass, inside: Vector2) -> Gd<StyleBoxTexture> {
    let mut style = StyleBoxTexture::new_gd();
    style.set_texture(&pane(glass).picture);
    style.set_texture_margin_all(MARGIN + glass.radius);
    style.set_expand_margin_all(MARGIN);
    for (side, room) in [
        (Side::LEFT, inside.x),
        (Side::RIGHT, inside.x),
        (Side::TOP, inside.y),
        (Side::BOTTOM, inside.y),
    ] {
        style.set_content_margin(side, room);
    }
    style
}

/// Above and below the text of a button. Makes for 48 dp or more on a phone.
const ROOM: f32 = 24.0;
/// Between the edge of a groove and the choices in it.
const GROOVE: f32 = 5.0;
const CHOICE_ROOM: Vector2 = Vector2::new(10.0, ROOM);

/// Gives the menus their glass.
pub fn dress(theme: &mut Gd<Theme>) {
    let panel = stretchy(30.0, SMOKE, 0.84);
    theme.set_stylebox(
        "panel",
        "PanelContainer",
        &style(&panel, Vector2::new(30.0, 26.0)),
    );
    let pill = |tint, body| Glass {
        shadow: 0.22,
        ..stretchy(24.0, tint, body)
    };
    let warm = [0.3, 0.24, 0.18];
    let button = pill(warm, 0.5);
    // The groove that a row of choices sits in.
    let groove = pill([0.03, 0.025, 0.02], 0.7);
    theme.set_stylebox("panel", "Choices", &style(&groove, Vector2::splat(GROOVE)));
    let mut empty = StyleBoxEmpty::new_gd();
    for (side, room) in [
        (Side::LEFT, CHOICE_ROOM.x),
        (Side::RIGHT, CHOICE_ROOM.x),
        (Side::TOP, CHOICE_ROOM.y),
        (Side::BOTTOM, CHOICE_ROOM.y),
    ] {
        empty.set_content_margin(side, room);
    }
    for state in ["normal", "hover"] {
        theme.set_stylebox(state, "Choice", &empty);
    }
    // Cards draw themselves.
    for state in ["normal", "hover", "pressed", "hover_pressed", "disabled"] {
        theme.set_stylebox(state, "Card", &StyleBoxEmpty::new_gd());
    }
    let ringed = Glass {
        rim: 0.9,
        ..pill([0.34, 0.22, 0.08], 0.7)
    };
    for (kind, state, glass) in [
        ("Button", "normal", button),
        ("Button", "hover", pill([0.44, 0.35, 0.25], 0.65)),
        ("Button", "pressed", pill([0.03, 0.025, 0.02], 0.75)),
        ("Button", "disabled", pill([0.03, 0.025, 0.02], 0.45)),
        ("Choice", "pressed", ringed),
        ("Choice", "hover_pressed", ringed),
        ("Main", "normal", pill(GOLD, 0.95)),
        ("Main", "hover", pill([1.0, 0.75, 0.36], 0.96)),
        ("Main", "pressed", pill([0.78, 0.5, 0.15], 0.96)),
    ] {
        let inside = if kind == "Choice" {
            CHOICE_ROOM
        } else {
            Vector2::new(24.0, ROOM)
        };
        let style = style(&glass, inside);
        theme.set_stylebox(state, kind, &style);
    }
    for (state, rim) in [("normal", 0.0), ("focus", 0.9)] {
        let glass = Glass {
            rim,
            ..pill([0.03, 0.025, 0.02], 0.7)
        };
        let style = style(&glass, Vector2::new(18.0, ROOM));
        theme.set_stylebox(state, "LineEdit", &style);
    }
}
