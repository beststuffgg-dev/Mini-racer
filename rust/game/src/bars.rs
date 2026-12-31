//! Bars that show how good a car is, and what a part would change.

use godot::classes::{Control, IControl};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use racer_core::figures::Figures;

use crate::look;

const GROOVE: Color = Color::from_rgb(0.03, 0.025, 0.02);
const ROW: f32 = 38.0;
const FONT: i32 = 24;

/// Name, and how full it is now and with the part that is looked at.
pub type Bar = (&'static str, f32, f32);

type Measure = fn(&Figures) -> f32;

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct Bars {
    bars: Vec<Bar>,
    base: Base<Control>,
}

#[godot_api]
impl IControl for Bars {
    /// Two columns, filled row by row.
    fn draw(&mut self) {
        let Some(font) = self.base().get_theme_default_font() else {
            return;
        };
        let bars = std::mem::take(&mut self.bars);
        let gap = 28.0;
        let width = (self.base().get_size().x - gap) / 2.0;
        let label = 150.0;
        for (i, (name, now, then)) in bars.iter().enumerate() {
            let left = (i % 2) as f32 * (width + gap);
            let top = (i / 2) as f32 * ROW;
            let mut draw = self.base_mut();
            draw.draw_string_ex(&font, Vector2::new(left, top + 25.0), *name)
                .font_size(FONT)
                .alignment(HorizontalAlignment::LEFT)
                .modulate(look::FAINT)
                .done();
            let long = width - label;
            let mut fill = |from: f32, to: f32, colour: Color| {
                let at = Vector2::new(left + label + from * long, top + 12.0);
                let size = Vector2::new((to - from) * long, 12.0);
                draw.draw_rect(Rect2::new(at, size), colour);
            };
            fill(0.0, 1.0, GROOVE);
            fill(0.0, now.min(*then), look::INK);
            if (now - then).abs() > 0.002 {
                let colour = if then > now { look::GOOD } else { look::DANGER };
                fill(now.min(*then), now.max(*then), colour);
            }
        }
        self.bars = bars;
    }
}

impl Bars {
    pub fn show_bars(&mut self, bars: Vec<Bar>) {
        let rows = bars.len().div_ceil(2) as f32;
        self.bars = bars;
        let mut control = self.base_mut();
        control.set_custom_minimum_size(Vector2::new(0.0, rows * ROW));
        control.queue_redraw();
    }
}

/// Where a value stands between the worst and the best there is.
fn share(value: f32, worst: f32, best: f32) -> f32 {
    ((value - worst) / (best - worst)).clamp(0.03, 1.0)
}

fn grip(hold: f32) -> f32 {
    share(hold, 0.6, 1.3)
}

pub fn of_car(now: &Figures, then: &Figures) -> Vec<Bar> {
    let mean = |f: &Figures| f.grip.iter().sum::<f32>() / f.grip.len() as f32;
    let parts: [(&str, Measure); 5] = [
        ("Speed", |f| share(f.top_speed, 45.0, 85.0)),
        ("Pull", |f| share(f.to_hundred, 4.6, 1.5)),
        ("Handling", |f| share(f.cornering, 1.4, 3.0)),
        ("Brakes", |f| share(f.stopping, 38.0, 14.0)),
        ("Toughness", |f| share(f.toughness, 0.4, 1.1)),
    ];
    let mut bars: Vec<Bar> = parts.map(|(name, of)| (name, of(now), of(then))).into();
    bars.insert(4, ("Grip", grip(mean(now)), grip(mean(then))));
    bars
}

/// How well tyres hold on each kind of ground.
pub fn of_tyres(now: &Figures, then: &Figures) -> Vec<Bar> {
    let kinds = ["Dry road", "Wet road", "Gravel", "Mud", "Snow", "Ice"];
    let grips = now.grip.iter().zip(&then.grip);
    let bars = kinds.into_iter().zip(grips);
    bars.map(|(name, (now, then))| (name, grip(*now), grip(*then)))
        .collect()
}
