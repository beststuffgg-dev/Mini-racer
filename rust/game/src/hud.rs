//! Everything drawn over the race: pace notes, clock, speed and touch buttons.

use std::f32::consts::{FRAC_PI_2, PI};

use godot::classes::{Control, Font, IControl, ImageTexture, ResourceLoader, StyleBoxFlat};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use racer_core::glam::Vec2;
use racer_core::glass::Glass;
use racer_core::track::{NoteKind, PaceNote};

use crate::controls::{ButtonSpot, Slider, TouchButton};
use crate::convert;
use crate::records::format_time;

const PANEL: Color = Color::from_rgba(0.075, 0.06, 0.05, 0.8);
const DARK: Color = Color::from_rgb(0.09, 0.07, 0.055);
const INK: Color = Color::from_rgb(0.98, 0.95, 0.88);
const FAINT: Color = Color::from_rgb(0.76, 0.71, 0.63);
const ACCENT: Color = Color::from_rgb(1.0, 0.75, 0.3);
const DANGER: Color = Color::from_rgb(1.0, 0.36, 0.26);
const GOOD: Color = Color::from_rgb(0.42, 0.86, 0.5);

pub fn font() -> Option<Gd<Font>> {
    ResourceLoader::singleton()
        .load("res://fonts/BarlowCondensed-SemiBold.woff2")?
        .try_cast::<Font>()
        .ok()
}

/// What to show this frame.
#[derive(Default)]
pub struct HudState {
    pub visible: bool,
    pub notes: Vec<PaceNote>,
    /// Distance along the stage.
    pub progress: f32,
    pub start: f32,
    pub finish: f32,
    pub time: f32,
    pub best: Option<f32>,
    /// Difference to the best time at the last split, while it is shown.
    pub split: Option<f32>,
    pub speed_kmh: f32,
    pub gear: i32,
    /// Engine speed as a share of its limit.
    pub revs: f32,
    /// Name and percentage of each broken part.
    pub damage: Vec<(&'static str, f32)>,
    pub message: String,
    pub buttons: Vec<(ButtonSpot, bool)>,
    /// Steering and pedal, when touch is in use.
    pub sliders: Option<[Slider; 2]>,
    /// Space to keep clear of camera cut-outs at the left and right.
    pub inset: f32,
}

/// Pictures the touch controls are put together from.
struct GlassParts {
    steer_bar: Pane,
    pedal_bar: Pane,
    knob: Pane,
    /// The same, under a thumb.
    knob_held: Pane,
    panel: Gd<StyleBoxFlat>,
}

/// A picture of glass and the size to draw it at.
#[derive(Clone)]
struct Pane {
    picture: Gd<ImageTexture>,
    size: Vector2,
}

impl GlassParts {
    fn new() -> Self {
        let pane = |half: Vector2, radius, tint: [f32; 3], body| {
            let glass = Glass {
                half: Vec2::new(half.x, half.y),
                radius,
                tint: tint.into(),
                body,
            };
            Pane {
                picture: convert::texture(&glass.picture()),
                size: Vector2::new(glass.size().x, glass.size().y),
            }
        };
        let smoke = [0.07, 0.055, 0.045];
        let bar = |travel| pane(travel, Slider::THICKNESS, smoke, 0.3);
        let mut panel = StyleBoxFlat::new_gd();
        panel.set_bg_color(PANEL);
        panel.set_corner_radius_all(14);
        panel.set_border_width_all(1);
        panel.set_border_color(Color { a: 0.28, ..ACCENT });
        Self {
            steer_bar: bar(Slider::STEER_TRAVEL),
            pedal_bar: bar(Slider::PEDAL_TRAVEL),
            knob: pane(Vector2::ZERO, Slider::PUCK, smoke, 0.5),
            knob_held: pane(Vector2::ZERO, Slider::PUCK, [0.93, 0.62, 0.2], 0.94),
            panel,
        }
    }
}

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct Hud {
    pub state: HudState,
    font: Option<Gd<Font>>,
    #[init(val = OnReady::manual())]
    glass: OnReady<GlassParts>,
    base: Base<Control>,
}

#[godot_api]
impl IControl for Hud {
    fn ready(&mut self) {
        self.font = font();
        self.glass.init(GlassParts::new());
    }

    fn draw(&mut self) {
        if !self.state.visible {
            return;
        }
        let state = std::mem::take(&mut self.state);
        let size = self.base().get_size();
        self.draw_clock(&state);
        self.draw_notes(&state, size);
        self.draw_speed(&state, size);
        self.draw_progress(&state, size);
        for (spot, held) in &state.buttons {
            self.draw_button(spot, *held);
        }
        if let Some([steer, pedal]) = &state.sliders {
            let (steer_bar, pedal_bar) =
                (self.glass.steer_bar.clone(), self.glass.pedal_bar.clone());
            self.draw_slider(steer, &steer_bar);
            self.draw_slider(pedal, &pedal_bar);
        }
        if !state.message.is_empty() {
            let at = Vector2::new(size.x / 2.0, size.y * 0.42);
            self.text(
                &state.message,
                at + Vector2::new(3.0, 4.0),
                150,
                Color::from_rgba(0.0, 0.0, 0.0, 0.45),
                CENTRE,
            );
            self.text(&state.message, at, 150, ACCENT, CENTRE);
        }
        self.state = state;
    }
}

const LEFT: HorizontalAlignment = HorizontalAlignment::LEFT;
const CENTRE: HorizontalAlignment = HorizontalAlignment::CENTER;
const RIGHT: HorizontalAlignment = HorizontalAlignment::RIGHT;

impl Hud {
    pub fn show(&mut self, state: HudState) {
        self.state = state;
        self.base_mut().queue_redraw();
    }

    /// Text with its baseline at `at`, which is its left, middle or right.
    fn text(
        &mut self,
        text: &str,
        at: Vector2,
        size: i32,
        colour: Color,
        align: HorizontalAlignment,
    ) {
        let Some(font) = self.font.clone() else {
            return;
        };
        let width = font.get_string_size_ex(text).font_size(size).done().x;
        let shift = match align {
            CENTRE => width / 2.0,
            RIGHT => width,
            _ => 0.0,
        };
        self.base_mut()
            .draw_string_ex(&font, at - Vector2::new(shift, 0.0), text)
            .font_size(size)
            .modulate(colour)
            .done();
    }

    fn panel(&mut self, at: Vector2, size: Vector2) {
        let panel = self.glass.panel.clone();
        self.base_mut().draw_style_box(&panel, Rect2::new(at, size));
    }

    fn draw_clock(&mut self, state: &HudState) {
        let left = 28.0 + state.inset;
        self.panel(Vector2::new(left, 24.0), Vector2::new(196.0, 100.0));
        self.text(
            &format_time(state.time),
            Vector2::new(left + 16.0, 78.0),
            58,
            INK,
            LEFT,
        );
        let best = state.best.map_or("No best time yet".into(), |t| {
            format!("Best {}", format_time(t))
        });
        self.text(&best, Vector2::new(left + 16.0, 111.0), 26, FAINT, LEFT);
        if let Some(split) = state.split {
            let (colour, sign) = if split <= 0.0 {
                (GOOD, "-")
            } else {
                (DANGER, "+")
            };
            self.panel(Vector2::new(left, 128.0), Vector2::new(196.0, 50.0));
            let text = format!("Split {sign}{:.1}", split.abs());
            self.text(&text, Vector2::new(left + 16.0, 165.0), 36, colour, LEFT);
        }
    }

    /// The strip of corners to come, nearest first.
    fn draw_notes(&mut self, state: &HudState, size: Vector2) {
        const CELL: f32 = 112.0;
        const HEIGHT: f32 = 124.0;
        let coming: Vec<PaceNote> = state
            .notes
            .iter()
            .filter(|n| n.end > state.progress + 2.0 && n.start < state.progress + 420.0)
            .take(4)
            .copied()
            .collect();
        if coming.is_empty() {
            return;
        }
        let width = CELL * 4.0 + 24.0;
        let left = (size.x - width) / 2.0;
        self.panel(Vector2::new(left, 24.0), Vector2::new(width, HEIGHT));

        for (i, note) in coming.iter().enumerate() {
            let x = left + if i == 0 { 0.0 } else { 24.0 + CELL * i as f32 };
            let cell = if i == 0 { CELL + 24.0 } else { CELL };
            let away = (note.start - state.progress).max(0.0);
            let colour = match note.kind {
                NoteKind::Left(1..=2) | NoteKind::Right(1..=2) => DANGER,
                NoteKind::Left(3) | NoteKind::Right(3) | NoteKind::Jump => ACCENT,
                _ => INK,
            };
            if i == 0 {
                let bar = Rect2::new(Vector2::new(x + 16.0, 30.0), Vector2::new(cell - 32.0, 4.0));
                self.base_mut().draw_rect(bar, colour);
            }
            let scale = if i == 0 { 1.0 } else { 0.78 };
            let middle = Vector2::new(x + cell / 2.0, 78.0);
            self.draw_note(note.kind, middle, scale, colour);
            let distance = if away < 5.0 {
                "Now".into()
            } else {
                format!("{:.0} m", (away / 10.0).ceil() * 10.0)
            };
            let faint = if i == 0 { INK } else { FAINT };
            self.text(&distance, Vector2::new(middle.x, 138.0), 25, faint, CENTRE);
        }
    }

    fn draw_note(&mut self, kind: NoteKind, middle: Vector2, scale: f32, colour: Color) {
        let (number, side) = match kind {
            NoteKind::Left(n) => (n, -1.0),
            NoteKind::Right(n) => (n, 1.0),
            NoteKind::Crest | NoteKind::Jump => {
                let mut hill = PackedVector2Array::new();
                for i in 0..=12 {
                    let t = i as f32 / 12.0 * 2.0 - 1.0;
                    let y = 8.0 - 26.0 * (0.5 + 0.5 * (t * PI).cos());
                    hill.push(middle + Vector2::new(t * 40.0, y) * scale);
                }
                self.base_mut()
                    .draw_polyline_ex(&hill, colour)
                    .width(6.0 * scale)
                    .antialiased(true)
                    .done();
                let word = if kind == NoteKind::Jump {
                    "Jump"
                } else {
                    "Crest"
                };
                let at = middle + Vector2::new(0.0, 34.0 * scale);
                self.text(word, at, (28.0 * scale) as i32, colour, CENTRE);
                return;
            }
        };
        // An arrow bending as sharply as the corner does.
        let bend = [150.0f32, 105.0, 78.0, 54.0, 36.0, 20.0][number as usize - 1].to_radians();
        let radius = 34.0 / bend.max(0.7);
        let origin = middle + Vector2::new(side * -26.0, 30.0) * scale;
        let mut path = PackedVector2Array::new();
        path.push(origin);
        let turn_at = origin - Vector2::new(0.0, 24.0 * scale);
        let mut tip = turn_at;
        for i in 0..=10 {
            let a = bend * i as f32 / 10.0;
            tip = turn_at + Vector2::new(side * (1.0 - a.cos()), -a.sin()) * radius * scale;
            path.push(tip);
        }
        let ahead = Vector2::new(side * bend.sin(), -bend.cos());
        let across = Vector2::new(-ahead.y, ahead.x);
        self.base_mut()
            .draw_polyline_ex(&path, colour)
            .width(7.0 * scale)
            .antialiased(true)
            .done();
        let head = PackedVector2Array::from(&[
            tip + ahead * 17.0 * scale,
            tip + across * 12.0 * scale - ahead * 2.0,
            tip - across * 12.0 * scale - ahead * 2.0,
        ]);
        self.base_mut().draw_colored_polygon(&head, colour);
        let at = middle + Vector2::new(side * 26.0, 28.0) * scale;
        self.text(
            &number.to_string(),
            at,
            (54.0 * scale) as i32,
            colour,
            CENTRE,
        );
    }

    fn draw_speed(&mut self, state: &HudState, size: Vector2) {
        let (width, height) = (236.0, 92.0);
        // Out of the way of thumbs when there are buttons on screen.
        let y = if state.buttons.is_empty() {
            size.y - height - 28.0
        } else {
            116.0
        };
        let at = Vector2::new(size.x - width - 28.0 - state.inset, y);
        self.panel(at, Vector2::new(width, height));
        let speed = format!("{:.0}", state.speed_kmh.abs());
        self.text(&speed, at + Vector2::new(122.0, 66.0), 66, INK, RIGHT);
        self.text("km/h", at + Vector2::new(130.0, 66.0), 24, FAINT, LEFT);
        let gear = if state.gear < 0 {
            "R".into()
        } else {
            state.gear.to_string()
        };
        self.text(
            &gear,
            at + Vector2::new(width - 18.0, 66.0),
            54,
            ACCENT,
            RIGHT,
        );

        let revs = state.revs.clamp(0.0, 1.0);
        let bar = |share: f32| {
            Rect2::new(
                at + Vector2::new(16.0, height - 16.0),
                Vector2::new((width - 32.0) * share, 6.0),
            )
        };
        self.base_mut()
            .draw_rect(bar(1.0), Color { a: 0.16, ..INK });
        let colour = if revs > 0.92 { DANGER } else { INK };
        self.base_mut().draw_rect(bar(revs), colour);

        // Below the panel at the top of the screen, above it at the bottom.
        let (first, step) = if state.buttons.is_empty() {
            (at.y - 14.0, -30.0)
        } else {
            (at.y + height + 32.0, 30.0)
        };
        for (i, (part, share)) in state.damage.iter().enumerate() {
            let text = format!("{part} {:.0}% damaged", share * 100.0);
            let colour = if *share > 0.5 { DANGER } else { ACCENT };
            let place = Vector2::new(at.x + width, first + step * i as f32);
            self.text(&text, place, 26, colour, RIGHT);
        }
    }

    /// Thin stage map down the left side.
    fn draw_progress(&mut self, state: &HudState, size: Vector2) {
        let (top, bottom) = (210.0, size.y - 250.0);
        let x = 40.0 + state.inset;
        let share = ((state.progress - state.start) / (state.finish - state.start)).clamp(0.0, 1.0);
        let track = Rect2::new(Vector2::new(x, top), Vector2::new(6.0, bottom - top));
        self.base_mut().draw_rect(track, PANEL);
        for split in 0..=3 {
            let y = bottom + (top - bottom) * split as f32 / 3.0;
            let mark = Rect2::new(Vector2::new(x - 4.0, y - 1.5), Vector2::new(14.0, 3.0));
            self.base_mut().draw_rect(mark, INK);
        }
        let y = bottom + (top - bottom) * share;
        let car = PackedVector2Array::from(&[
            Vector2::new(x + 8.0, y),
            Vector2::new(x + 26.0, y - 9.0),
            Vector2::new(x + 26.0, y + 9.0),
        ]);
        self.base_mut().draw_colored_polygon(&car, ACCENT);
    }

    /// A rounded bar, given by its middle and half its length.
    fn draw_bar(&mut self, middle: Vector2, half: Vector2, radius: f32, colour: Color) {
        let along = half.normalized();
        let turn = along.angle();
        let mut outline = PackedVector2Array::new();
        for (end, start) in [(half, turn - FRAC_PI_2), (-half, turn + FRAC_PI_2)] {
            for k in 0..=12 {
                let angle = start + PI * k as f32 / 12.0;
                outline.push(middle + end + Vector2::from_angle(angle) * radius);
            }
        }
        self.base_mut().draw_colored_polygon(&outline, colour);
    }

    /// A glass picture around `centre`, at `scale` times its usual size.
    fn draw_pane(&mut self, pane: &Pane, centre: Vector2, scale: f32) {
        let size = pane.size * scale;
        self.base_mut().draw_texture_rect(
            &pane.picture,
            Rect2::new(centre - size / 2.0, size),
            false,
        );
    }

    fn draw_knob(&mut self, centre: Vector2, radius: f32, held: bool) {
        let knob = if held {
            self.glass.knob_held.clone()
        } else {
            self.glass.knob.clone()
        };
        self.draw_pane(&knob, centre, radius / Slider::PUCK);
    }

    /// An open arrowhead with its point at `tip`.
    fn draw_chevron(&mut self, tip: Vector2, way: Vector2, size: f32, colour: Color) {
        let across = Vector2::new(-way.y, way.x);
        let line = PackedVector2Array::from(&[
            tip - way * size * 0.62 + across * size,
            tip,
            tip - way * size * 0.62 - across * size,
        ]);
        self.base_mut()
            .draw_polyline_ex(&line, colour)
            .width(4.0)
            .antialiased(true)
            .done();
    }

    fn draw_slider(&mut self, slider: &Slider, bar: &Pane) {
        let travel = slider.travel;
        let along = travel.normalized();
        self.draw_pane(bar, slider.centre, 1.0);
        for side in [-1.0, 1.0] {
            let tip = slider.centre + (travel + along * Slider::THICKNESS * 0.42) * side;
            self.draw_chevron(tip, along * side, 11.0, Color { a: 0.75, ..INK });
        }

        let value = slider.value();
        let puck = slider.centre + travel * slider.puck;
        let long = travel.length() * slider.puck.abs() - Slider::PUCK;
        if value != 0.0 && long > 1.0 {
            // A lit groove from the middle to the edge of the puck.
            let half = along * slider.puck.signum() * long / 2.0;
            let middle = slider.centre + half;
            self.draw_bar(middle, half, 9.0, Color { a: 0.22, ..ACCENT });
            self.draw_bar(middle, half, 3.5, ACCENT);
        }
        self.draw_knob(puck, Slider::PUCK, slider.held);
        // Grip lines across the direction it slides in.
        let across = Vector2::new(-along.y, along.x);
        let ink = if slider.held { DARK } else { ACCENT };
        for (shift, long) in [(-11.0, 13.0), (0.0, 19.0), (11.0, 13.0)] {
            let at = puck + along * shift;
            self.draw_bar(at, across * long, 2.0, ink);
        }
    }

    fn draw_button(&mut self, spot: &ButtonSpot, held: bool) {
        let (centre, r) = (spot.centre, spot.radius);
        self.draw_knob(centre, r, held);
        let ink = if held { DARK } else { INK };
        let word = match spot.button {
            TouchButton::Pause => {
                for x in [-7.0, 7.0] {
                    let at = centre + Vector2::new(x, 0.0);
                    self.draw_bar(at, Vector2::new(0.0, 9.0), 3.0, ink);
                }
                return;
            }
            TouchButton::Drift => "Drift",
            TouchButton::Reset => "Reset",
            TouchButton::Camera => "View",
        };
        let size = if r < 40.0 { 24 } else { 36 };
        self.text(
            word,
            centre + Vector2::new(0.0, size as f32 * 0.34),
            size,
            ink,
            CENTRE,
        );
    }
}
