//! Everything drawn over the race: pace notes, clock, speed and touch buttons.

use std::f32::consts::{FRAC_PI_2, PI};

use godot::classes::{Control, Font, IControl, ResourceLoader, StyleBoxTexture};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use racer_core::drag::{self, Gearbox, Timing};
use racer_core::glass::Glass;
use racer_core::track::{LAPS, NoteKind, PaceNote};

use crate::controls::{ButtonSpot, Slider, TouchButton, Wheel};
use crate::look::{self, ACCENT, DANGER, DARK, FAINT, GOLD, GOOD, INK, Pane, SMOKE};
use crate::radio::Playing;
use crate::records::format_time;

/// Radius of the speedometer.
const DIAL: f32 = 80.0;
/// How far the clock reaches from the left, and the small buttons at the top
/// from the right.
const CLOCK_RIGHT: f32 = 242.0;
const TOP_BUTTONS: f32 = 348.0;

impl HudState {
    /// The middle of the speedometer, on a screen of this size.
    fn dial_at(&self, size: Vector2) -> Vector2 {
        let x = size.x - DIAL - 26.0 - self.inset;
        if self.buttons.is_empty() {
            return Vector2::new(x, size.y - DIAL - 26.0);
        }
        // Out of the way of thumbs.
        let above = Vector2::new(x, 110.0 + DIAL);
        if self.covers(above, DIAL) {
            above + Vector2::new(-215.0, 45.0)
        } else {
            above
        }
    }

    /// Whether a touch control lies within `reach` of a place.
    fn covers(&self, place: Vector2, reach: f32) -> bool {
        let near = |centre: Vector2, half: Vector2| {
            let away = (centre - place).abs() - half;
            away.x < reach && away.y < reach
        };
        let buttons = self.buttons.iter();
        let mut buttons = buttons.map(|(spot, _)| near(spot.centre, spot.half));
        let pedal = self.sliders.as_ref().map(|[_, pedal]| pedal);
        let slider = pedal.is_some_and(|pedal| {
            let half = pedal.travel.abs() + Vector2::splat(Slider::PUCK);
            near(pedal.centre, half)
        });
        slider || buttons.any(|near| near)
    }
}

pub fn font() -> Option<Gd<Font>> {
    ResourceLoader::singleton()
        .load("res://fonts/Righteous-Regular.ttf")?
        .try_cast::<Font>()
        .ok()
}

pub struct Standing {
    pub place: usize,
    pub lap: Option<u32>,
    /// How far along each rival is.
    pub rivals: Vec<f32>,
}

/// For a driver who changes gear.
pub struct ByHand {
    /// Revs to aim for, as shares of the limit.
    good: (f32, f32),
    held: bool,
    /// How the latest start or gear change went.
    verdict: Option<Timing>,
}

impl ByHand {
    pub fn of(gearbox: &Gearbox) -> ByHand {
        const SHOWN_FOR: f32 = 1.0;
        let held = gearbox.is_held();
        ByHand {
            good: if held { drag::LAUNCH } else { drag::SHIFT },
            held,
            verdict: gearbox
                .timed
                .filter(|(_, ago)| *ago < SHOWN_FOR)
                .map(|(timing, _)| timing),
        }
    }
}

/// What to show this frame.
#[derive(Default)]
pub struct HudState {
    pub visible: bool,
    /// The nearest ones ahead, nearest first.
    pub notes: Vec<PaceNote>,
    /// How a race against others is going.
    pub standing: Option<Standing>,
    /// Distance along the stage.
    pub progress: f32,
    pub start: f32,
    pub finish: f32,
    pub time: f32,
    /// The most stars that can still be had, and until when.
    pub goal: (usize, Option<f32>),
    /// Difference to the best time at the last split, while it is shown.
    pub split: Option<f32>,
    pub speed_kmh: f32,
    pub gear: i32,
    /// Engine speed as a share of its limit.
    pub revs: f32,
    /// Name and percentage of each broken part.
    pub damage: Vec<(&'static str, f32)>,
    /// Set in a drag race.
    pub by_hand: Option<ByHand>,
    pub lamps: Option<Lamps>,
    pub message: String,
    /// What came on the radio just now.
    pub radio: Option<Playing>,
    pub buttons: Vec<(ButtonSpot, bool)>,
    /// Steering and pedal, when touch is in use.
    pub sliders: Option<[Slider; 2]>,
    pub wheel: Option<Wheel>,
    /// Space to keep clear of camera cut-outs at the left and right.
    pub inset: f32,
}

/// The lamps at the top of the screen before a start.
#[derive(Clone, Copy)]
pub enum Lamps {
    /// This many are red.
    Counting(usize),
    Go,
}

/// Pictures everything is put together from.
struct GlassParts {
    steer_bar: Pane,
    pedal_bar: Pane,
    knob: Pane,
    /// The same, under a thumb.
    knob_held: Pane,
    /// The accelerator and the brake, each also under a thumb.
    pedals: [[Pane; 2]; 2],
    /// The rim of the steering wheel.
    rim: Pane,
    dial: Pane,
    panel: Gd<StyleBoxTexture>,
    /// A thin upright bar.
    rail: Gd<StyleBoxTexture>,
}

impl GlassParts {
    fn new() -> Self {
        let bar = |travel| look::pane(&look::glass(travel, Slider::THICKNESS, SMOKE, 0.3));
        let knob = |tint, body| look::pane(&look::glass(Vector2::ZERO, Slider::PUCK, tint, body));
        let light = |glass| Glass {
            shadow: 0.35,
            ..glass
        };
        Self {
            steer_bar: bar(Slider::STEER_TRAVEL),
            pedal_bar: bar(Slider::PEDAL_TRAVEL),
            knob: knob(SMOKE, 0.5),
            knob_held: knob(GOLD, 0.94),
            pedals: [ButtonSpot::ACCELERATOR, ButtonSpot::BRAKE].map(|half| {
                const ROUND: f32 = 22.0;
                let pedal = |tint, body| {
                    look::pane(&look::glass(
                        half - Vector2::splat(ROUND),
                        ROUND,
                        tint,
                        body,
                    ))
                };
                [pedal(SMOKE, 0.5), pedal(GOLD, 0.94)]
            }),
            rim: look::pane(&look::glass(Vector2::ZERO, Wheel::RADIUS, SMOKE, 0.34)),
            dial: look::pane(&look::glass(Vector2::ZERO, DIAL, SMOKE, 0.62)),
            panel: look::style(&light(look::stretchy(24.0, SMOKE, 0.62)), Vector2::ZERO),
            rail: look::style(&light(look::stretchy(8.0, SMOKE, 0.5)), Vector2::ZERO),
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
        if let Some(lamps) = state.lamps {
            self.draw_lamps(lamps, size);
        } else {
            self.draw_notes(&state, size);
        }
        if let Some(by_hand) = &state.by_hand {
            self.draw_revs(by_hand, &state, size);
        }
        self.draw_speed(&state, size);
        self.draw_progress(&state, size);
        for (spot, held) in &state.buttons {
            let good = state.by_hand.as_ref().is_some_and(|by_hand| {
                !by_hand.held && state.gear < 6 && state.revs > by_hand.good.0
            });
            let lit = *held || (good && spot.button == TouchButton::Shift);
            self.draw_button(spot, lit);
        }
        if let Some([steer, pedal]) = &state.sliders {
            let (steer_bar, pedal_bar) =
                (self.glass.steer_bar.clone(), self.glass.pedal_bar.clone());
            self.draw_slider(steer, &steer_bar);
            self.draw_slider(pedal, &pedal_bar);
        }
        if let Some(wheel) = &state.wheel {
            self.draw_wheel(wheel);
        }
        if let Some(playing) = &state.radio {
            self.draw_radio(playing, &state, size);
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
        let left = CLOCK_RIGHT - 214.0 + state.inset;
        self.panel(Vector2::new(left, 24.0), Vector2::new(214.0, 100.0));
        self.text(
            &format_time(state.time),
            Vector2::new(left + 16.0, 78.0),
            58,
            INK,
            LEFT,
        );
        let goal = match state.goal {
            (stars, Some(until)) => format!("{stars} stars: {}", format_time(until)),
            _ => "1 star to finish".into(),
        };
        self.text(&goal, Vector2::new(left + 16.0, 110.0), 22, ACCENT, LEFT);
        let mut top = 128.0;
        if let Some(standing) = &state.standing {
            self.panel(Vector2::new(left, top), Vector2::new(214.0, 64.0));
            let base = top + 47.0;
            let place = standing.place.to_string();
            self.text(&place, Vector2::new(left + 16.0, base), 50, ACCENT, LEFT);
            let cars = format!("of {}", standing.rivals.len() + 1);
            self.text(&cars, Vector2::new(left + 48.0, base), 24, FAINT, LEFT);
            if let Some(lap) = standing.lap {
                let lap = format!("Lap {lap}/{LAPS}");
                self.text(&lap, Vector2::new(left + 110.0, base), 25, INK, LEFT);
            }
            top += 68.0;
        }
        if let Some(split) = state.split {
            let (colour, sign) = if split <= 0.0 {
                (GOOD, "-")
            } else {
                (DANGER, "+")
            };
            self.panel(Vector2::new(left, top), Vector2::new(214.0, 50.0));
            let text = format!("Split {sign}{:.1}", split.abs());
            self.text(
                &text,
                Vector2::new(left + 16.0, top + 36.0),
                32,
                colour,
                LEFT,
            );
        }
    }

    /// The station and its song, below what else is at the top.
    fn draw_radio(&mut self, playing: &Playing, state: &HudState, size: Vector2) {
        const LONG: f32 = 330.0;
        let high = if playing.song.is_empty() { 52.0 } else { 88.0 };
        let dial = state.dial_at(size).x - DIAL - 8.0;
        let middle = (size.x / 2.0).min(dial - LONG / 2.0);
        let top = if state.by_hand.is_some() {
            252.0
        } else {
            156.0
        };
        self.panel(
            Vector2::new(middle - LONG / 2.0, top),
            Vector2::new(LONG, high),
        );
        let first = Vector2::new(middle, top + 35.0);
        self.text(&playing.station, first, 24, ACCENT, CENTRE);
        let second = first + Vector2::new(0.0, 35.0);
        self.text(&playing.song, second, 30, INK, CENTRE);
    }

    fn draw_lamps(&mut self, lamps: Lamps, size: Vector2) {
        const APART: f32 = 96.0;
        let middle = Vector2::new(size.x / 2.0, 84.0);
        let bar = Vector2::new(APART * 3.0 + 16.0, 112.0);
        self.panel(middle - bar / 2.0, bar);
        let (lit, colour) = match lamps {
            Lamps::Counting(lit) => (lit, DANGER),
            Lamps::Go => (3, GOOD),
        };
        for i in 0..3 {
            let at = middle + Vector2::new((i as f32 - 1.0) * APART, 0.0);
            if i >= lit {
                self.draw_knob(at, 36.0, false);
                continue;
            }
            for (radius, strength) in [(58.0, 0.1), (50.0, 0.16), (43.0, 0.3)] {
                self.disc(
                    at,
                    radius,
                    Color {
                        a: strength,
                        ..colour
                    },
                );
            }
            self.disc(at, 36.0, colour);
            let bright = colour.lerp(Color::WHITE, 0.55);
            self.disc(
                at - Vector2::new(5.0, 8.0),
                20.0,
                Color { a: 0.5, ..bright },
            );
            self.disc(
                at - Vector2::new(7.0, 11.0),
                10.0,
                Color { a: 0.8, ..bright },
            );
        }
    }

    /// The strip of corners to come, nearest first.
    fn draw_notes(&mut self, state: &HudState, size: Vector2) {
        const CELL: f32 = 112.0;
        const HEIGHT: f32 = 124.0;
        let coming = &state.notes;
        if coming.is_empty() {
            return;
        }
        // Between the clock and the buttons, in the middle if there is room.
        let from = CLOCK_RIGHT + state.inset + 8.0;
        let to = if state.buttons.is_empty() {
            size.x
        } else {
            size.x - state.inset - TOP_BUTTONS - 8.0
        };
        let wide = |cells: usize| CELL * cells as f32 + 24.0;
        let cells = if wide(4) > to - from { 3 } else { 4 };
        let width = wide(cells);
        let left = ((size.x - width) / 2.0).min(to - width).max(from);
        self.panel(Vector2::new(left, 24.0), Vector2::new(width, HEIGHT));

        for (i, note) in coming.iter().take(cells).enumerate() {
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

    /// A wide bar with the revs, the stretch of them to aim for, and how well
    /// that went.
    fn draw_revs(&mut self, by_hand: &ByHand, state: &HudState, size: Vector2) {
        const LONG: f32 = 440.0;
        const LOWEST: f32 = 0.12;
        const HIGH: f32 = 20.0;
        let (left, top) = ((size.x - LONG) / 2.0, 176.0);
        self.panel(
            Vector2::new(left - 24.0, top - 22.0),
            Vector2::new(LONG + 48.0, 92.0),
        );
        // A little is left past the limit.
        let along = |revs: f32| ((revs - LOWEST) / (1.03 - LOWEST)).clamp(0.0, 1.0) * LONG;
        let mut bar = |from: f32, to: f32, grow: f32, colour: Color| {
            let at = Vector2::new(left + along(from), top - grow);
            let long = Vector2::new(along(to) - along(from), HIGH + 2.0 * grow);
            self.base_mut().draw_rect(Rect2::new(at, long), colour);
        };
        let (low, high) = by_hand.good;
        let now = state.revs;
        let good = now >= low && now <= high;
        bar(0.0, 2.0, 0.0, Color { a: 0.16, ..INK });
        bar(low, high, 0.0, Color { a: 0.45, ..GOOD });
        let colour = if good {
            GOOD
        } else if now > high {
            DANGER
        } else {
            ACCENT
        };
        bar(0.0, now, -5.0, colour);
        bar(now - 0.006, now + 0.006, 6.0, INK);

        let (words, colour) = match by_hand.verdict {
            Some(Timing::GoodStart) => ("Good start", GOOD),
            Some(Timing::SlowStart) => ("Too few revs", ACCENT),
            Some(Timing::Wheelspin) => ("Wheelspin", DANGER),
            Some(Timing::GoodShift) => ("Good shift", GOOD),
            Some(Timing::EarlyShift) => ("Early", ACCENT),
            Some(Timing::LateShift) => ("Late", DANGER),
            None if by_hand.held => ("Hold the revs in the green", INK),
            None if good && state.gear < 6 => ("Shift now", GOOD),
            None => ("Shift in the green", FAINT),
        };
        self.text(
            words,
            Vector2::new(size.x / 2.0, top + 54.0),
            28,
            colour,
            CENTRE,
        );
    }

    fn draw_speed(&mut self, state: &HudState, size: Vector2) {
        let centre = state.dial_at(size);
        let dial = self.glass.dial.clone();
        self.draw_pane(&dial, centre, 1.0);

        // Engine speed runs around the rim, open at the bottom for the gear.
        let revs = state.revs.clamp(0.0, 1.0);
        let mut arc = |from: f32, to: f32, width: f32, colour: Color| {
            let (start, sweep) = (0.75 * PI, 1.5 * PI);
            self.base_mut()
                .draw_arc_ex(
                    centre,
                    DIAL - 13.0,
                    start + sweep * from,
                    start + sweep * to,
                    40,
                    colour,
                )
                .width(width)
                .antialiased(true)
                .done();
        };
        arc(0.0, 0.9, 5.0, Color { a: 0.2, ..INK });
        arc(0.92, 1.0, 5.0, Color { a: 0.6, ..DANGER });
        if revs > 0.01 {
            arc(0.0, revs, 7.0, if revs > 0.92 { DANGER } else { ACCENT });
        }

        let speed = format!("{:.0}", state.speed_kmh.abs());
        self.text(&speed, centre + Vector2::new(0.0, 14.0), 58, INK, CENTRE);
        self.text("km/h", centre + Vector2::new(0.0, 34.0), 18, FAINT, CENTRE);
        let gear = if state.gear < 0 {
            "R".into()
        } else {
            state.gear.to_string()
        };
        self.text(&gear, centre + Vector2::new(0.0, 68.0), 34, ACCENT, CENTRE);

        let first = centre.y + 8.0 - 15.0 * (state.damage.len() as f32 - 1.0);
        for (i, (part, share)) in state.damage.iter().enumerate() {
            let text = format!("{part} {:.0}% damaged", share * 100.0);
            let colour = if *share > 0.5 { DANGER } else { ACCENT };
            let place = Vector2::new(centre.x - DIAL - 18.0, first + 30.0 * i as f32);
            self.text(&text, place + Vector2::new(1.0, 2.0), 24, DARK, RIGHT);
            self.text(&text, place, 24, colour, RIGHT);
        }
    }

    /// Thin stage map down the left side.
    fn draw_progress(&mut self, state: &HudState, size: Vector2) {
        let top = if state.standing.is_some() {
            278.0
        } else {
            214.0
        };
        let bottom = size.y - 250.0;
        if bottom - top < 80.0 {
            return;
        }
        let x = 46.0 + state.inset;
        let share = |progress: f32| {
            ((progress - state.start) / (state.finish - state.start)).clamp(0.0, 1.0)
        };
        let rail = self.glass.rail.clone();
        let around = Vector2::new(12.0, 14.0);
        let area = Rect2::new(
            Vector2::new(x, top) - around,
            Vector2::new(0.0, bottom - top) + around * 2.0,
        );
        self.base_mut().draw_style_box(&rail, area);
        let height = |share: f32| Vector2::new(x, bottom + (top - bottom) * share);
        for split in 0..=3 {
            self.disc(height(split as f32 / 3.0), 3.0, Color { a: 0.7, ..INK });
        }
        let car = height(share(state.progress));
        let done = (car - height(0.0)) / 2.0;
        if done.length() > 1.0 {
            self.draw_bar(height(0.0) + done, done, 2.5, ACCENT);
        }
        for rival in state.standing.iter().flat_map(|s| &s.rivals) {
            self.disc(height(share(*rival)), 6.0, INK);
        }
        self.disc(car, 11.0, DARK);
        self.disc(car, 9.0, ACCENT);
    }

    fn disc(&mut self, centre: Vector2, radius: f32, colour: Color) {
        self.base_mut()
            .draw_circle_ex(centre, radius, colour)
            .antialiased(true)
            .done();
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

    /// A pedal with treads across it.
    fn draw_pedal(&mut self, spot: &ButtonSpot, kind: usize, held: bool) {
        let pane = self.glass.pedals[kind][usize::from(held)].clone();
        self.draw_pane(&pane, spot.centre, 1.0);
        let ink = if held { DARK } else { ACCENT };
        let treads = if kind == 0 { 5 } else { 3 };
        for i in 0..treads {
            let down = (i as f32 - (treads - 1) as f32 / 2.0) * 30.0;
            let at = spot.centre + Vector2::new(0.0, down);
            let long = Vector2::new(spot.half.x * 0.48, 0.0);
            self.draw_bar(at, long, 3.0, Color { a: 0.85, ..ink });
        }
    }

    fn draw_wheel(&mut self, wheel: &Wheel) {
        let rim = self.glass.rim.clone();
        self.draw_pane(&rim, wheel.centre, 1.0);
        let turned = |angle: f32| Vector2::from_angle(angle + wheel.turned);
        let ring = Wheel::RADIUS - 17.0;
        self.base_mut()
            .draw_arc_ex(
                wheel.centre,
                ring,
                0.0,
                2.0 * PI,
                64,
                Color { a: 0.8, ..INK },
            )
            .width(15.0)
            .antialiased(true)
            .done();
        // Two spokes across and one down.
        for angle in [0.12, FRAC_PI_2, PI - 0.12] {
            let half = turned(angle) * (ring - 34.0) / 2.0;
            let middle = wheel.centre + turned(angle) * (ring + 26.0) / 2.0;
            self.draw_bar(middle, half, 7.0, Color { a: 0.8, ..INK });
        }
        self.draw_knob(wheel.centre, 34.0, false);
        // Marks the top, to see how far it is turned.
        let top = turned(-FRAC_PI_2);
        self.draw_bar(wheel.centre + top * ring, top * 1.0, 8.0, ACCENT);
    }

    fn draw_button(&mut self, spot: &ButtonSpot, held: bool) {
        let (centre, r) = (spot.centre, spot.half.x);
        let pedal = match spot.button {
            TouchButton::Accelerate => Some(0),
            TouchButton::Brake => Some(1),
            _ => None,
        };
        if let Some(pedal) = pedal {
            self.draw_pedal(spot, pedal, held);
            return;
        }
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
            TouchButton::Handbrake => {
                for (word, down) in [("Hand", -4.0), ("brake", 24.0)] {
                    self.text(word, centre + Vector2::new(0.0, down), 30, ink, CENTRE);
                }
                return;
            }
            TouchButton::Left | TouchButton::Right => {
                let side = if spot.button == TouchButton::Left {
                    Vector2::LEFT
                } else {
                    Vector2::RIGHT
                };
                self.draw_chevron(centre + side * 17.0, side, 27.0, ink);
                return;
            }
            // Drawn above.
            TouchButton::Accelerate | TouchButton::Brake => return,
            TouchButton::Shift => "Shift",
            TouchButton::Reset => "Reset",
            TouchButton::Camera => "View",
            TouchButton::Radio => "Radio",
        };
        let size = if r < 40.0 { 20 } else { 34 };
        self.text(
            word,
            centre + Vector2::new(0.0, size as f32 * 0.34),
            size,
            ink,
            CENTRE,
        );
    }
}
