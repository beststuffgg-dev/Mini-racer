//! What moves on the loading screen: the player's car drives along a road that
//! turns gold behind it.

use godot::classes::{Control, IControl};
use godot::prelude::*;
use racer_core::car_model::BodyShape;
use racer_core::glam::Vec2;

use crate::look;

const LANE: Color = Color::from_rgb(0.32, 0.27, 0.22);
/// Of the road, from the top of the control, and of a dash below it.
const ROAD: f32 = 0.8;
const DASH: (f32, f32) = (46.0, 92.0);

#[derive(GodotClass)]
#[class(init, base=Control)]
pub struct Loading {
    shape: Option<BodyShape>,
    /// Share of the work that is done, and what is shown of it.
    target: f32,
    shown: f32,
    clock: f32,
    base: Base<Control>,
}

#[godot_api]
impl IControl for Loading {
    fn process(&mut self, delta: f64) {
        if !self.base().is_visible_in_tree() {
            return;
        }
        // A long frame must not make it jump.
        let delta = (delta as f32).min(0.05);
        self.clock += delta;
        self.shown += (self.target - self.shown) * (1.0 - (-4.0 * delta).exp());
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let Some(shape) = self.shape.take() else {
            return;
        };
        let size = self.base().get_size();
        let road = size.y * ROAD;
        let scale = size.y * 0.5 / shape.roof_height;
        let half = shape.rear * scale;
        let middle = half + (size.x - 2.0 * half) * self.shown;
        self.draw_car(&shape, Vector2::new(middle, road), scale);
        self.draw_road(size.x, road, middle);
        self.shape = Some(shape);
    }
}

impl Loading {
    /// Starts over, with this car.
    pub fn begin(&mut self, shape: BodyShape) {
        self.shape = Some(shape);
        (self.target, self.shown) = (0.0, 0.0);
    }

    pub fn reach(&mut self, share: f32) {
        self.target = share.clamp(self.target, 1.0);
    }

    fn draw_road(&mut self, width: f32, road: f32, car: f32) {
        let clock = self.clock;
        let mut draw = self.base_mut();
        let mut line = |from: f32, to: f32, y: f32, colour: Color, thick: f32| {
            let (from, to) = (from.max(0.0), to.min(width));
            if from < to {
                draw.draw_line_ex(Vector2::new(from, y), Vector2::new(to, y), colour)
                    .width(thick)
                    .done();
            }
        };
        line(car, width, road, LANE, 4.0);
        line(0.0, car, road, look::ACCENT, 4.0);
        // The road rushes by below.
        let (long, apart) = DASH;
        let shift = (clock * 420.0) % apart;
        for i in 0..=(width / apart) as i32 + 1 {
            let from = i as f32 * apart - shift;
            line(from, from + long, road + 20.0, LANE, 4.0);
        }
        // Air streaming off the back of the car.
        for (i, up) in [0.2, 0.42, 0.62].into_iter().enumerate() {
            let phase = (clock * 1.7 + i as f32 * 0.37).fract();
            let from = car - 130.0 - phase * 190.0;
            let colour = look::FAINT.with_alpha(0.55 * (1.0 - phase));
            line(from - 60.0, from, road * (1.0 - up), colour, 3.0);
        }
    }

    /// `at` is on the road below the middle of the car.
    fn draw_car(&mut self, shape: &BodyShape, at: Vector2, scale: f32) {
        let clock = self.clock;
        let bob = (clock * 13.0).sin() * 0.008 + (clock * 5.3).sin() * 0.012;
        let place = |p: Vec2, up: f32| at + Vector2::new(p.x, -(p.y + up)) * scale;
        let [body, windows] = shape.side_view();
        let outline = |points: &[Vec2]| -> PackedVector2Array {
            points.iter().map(|p| place(*p, bob)).collect()
        };
        let colour = |[r, g, b]: [f32; 3]| Color::from_rgb(r, g, b);
        let mut draw = self.base_mut();
        draw.draw_colored_polygon(&outline(&body), colour(shape.paint));
        draw.draw_colored_polygon(&outline(&windows), look::DARK);
        // The stripe along its side.
        let stripe = shape.sill + 0.3 * (shape.tail_height - shape.sill);
        draw.draw_line_ex(
            place(Vec2::new(-shape.rear + 0.03, stripe), bob),
            place(Vec2::new(-shape.front - 0.05, stripe), bob),
            colour(shape.accent),
        )
        .width(0.1 * scale)
        .done();
        // The post between its doors.
        let post = shape.roof_front + 0.62 * (shape.roof_rear - shape.roof_front);
        draw.draw_line_ex(
            place(Vec2::new(-post, shape.cowl_height), bob),
            place(Vec2::new(-post, shape.roof_height - 0.08), bob),
            colour(shape.paint),
        )
        .width(0.07 * scale)
        .done();
        for axle in [shape.front_axle, shape.rear_axle] {
            let hub = Vec2::new(-axle, shape.wheel_radius);
            draw.draw_circle(place(hub, bob), shape.arch_radius * scale, look::DARK);
            let centre = place(hub, 0.0);
            let radius = shape.wheel_radius * scale;
            draw.draw_circle(centre, radius, LANE);
            draw.draw_circle(centre, radius * 0.66, look::FAINT);
            for spoke in 0..5 {
                let angle = clock * 11.0 + spoke as f32 * std::f32::consts::TAU / 5.0;
                let to = centre + Vector2::from_angle(angle) * radius * 0.62;
                draw.draw_line_ex(centre, to, LANE)
                    .width(radius * 0.16)
                    .done();
            }
        }
    }
}
