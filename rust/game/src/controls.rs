//! Reads touch, controller and keyboard into one set of car controls.

use std::collections::HashMap;

use godot::classes::{
    DisplayServer, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion,
    InputEventKey, InputEventScreenDrag, InputEventScreenTouch, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key};
use godot::prelude::*;
use racer_core::vehicle;

const DEADZONE: f32 = 0.12;

pub const RESET: &str = "race_reset";
pub const CAMERA: &str = "race_camera";
pub const PAUSE: &str = "race_pause";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchButton {
    Left,
    Right,
    Brake,
    Drift,
    Accelerate,
    Reset,
    Camera,
    Pause,
}

/// A round on-screen button in viewport units.
#[derive(Clone, Copy, Debug)]
pub struct ButtonSpot {
    pub button: TouchButton,
    pub centre: Vector2,
    pub radius: f32,
}

pub struct PlayerInput {
    /// Whether to show on-screen buttons: true until another device is used.
    pub touch: bool,
    pub auto_accelerate: bool,
    pub layout: Vec<ButtonSpot>,
    fingers: HashMap<i32, Vector2>,
}

/// Sets up the named actions. Safe to call more than once.
pub fn register_actions() {
    let mut map = InputMap::singleton();
    let mut define =
        |name: &str, keys: &[Key], buttons: &[JoyButton], axis: Option<(JoyAxis, f32)>| {
            if map.has_action(name) {
                return;
            }
            map.add_action_ex(name).deadzone(DEADZONE).done();
            for key in keys {
                let mut event = InputEventKey::new_gd();
                // By position, so WASD works on every keyboard layout.
                event.set_physical_keycode(*key);
                map.action_add_event(name, &event);
            }
            for button in buttons {
                let mut event = InputEventJoypadButton::new_gd();
                event.set_button_index(*button);
                event.set_device(-1);
                map.action_add_event(name, &event);
            }
            if let Some((axis, value)) = axis {
                let mut event = InputEventJoypadMotion::new_gd();
                event.set_axis(axis);
                event.set_axis_value(value);
                event.set_device(-1);
                map.action_add_event(name, &event);
            }
        };
    define(
        "race_left",
        &[Key::A, Key::LEFT],
        &[JoyButton::DPAD_LEFT],
        Some((JoyAxis::LEFT_X, -1.0)),
    );
    define(
        "race_right",
        &[Key::D, Key::RIGHT],
        &[JoyButton::DPAD_RIGHT],
        Some((JoyAxis::LEFT_X, 1.0)),
    );
    define(
        "race_accelerate",
        &[Key::W, Key::UP],
        &[],
        Some((JoyAxis::TRIGGER_RIGHT, 1.0)),
    );
    define(
        "race_brake",
        &[Key::S, Key::DOWN],
        &[],
        Some((JoyAxis::TRIGGER_LEFT, 1.0)),
    );
    define("race_drift", &[Key::SPACE], &[JoyButton::A], None);
    define(RESET, &[Key::R], &[JoyButton::Y], None);
    define(CAMERA, &[Key::C], &[JoyButton::RIGHT_SHOULDER], None);
    define(PAUSE, &[Key::ESCAPE], &[JoyButton::START], None);
}

impl PlayerInput {
    pub fn new() -> Self {
        Self {
            touch: DisplayServer::singleton().is_touchscreen_available(),
            auto_accelerate: true,
            layout: Vec::new(),
            fingers: HashMap::new(),
        }
    }

    /// Places the on-screen buttons for a screen of this size.
    pub fn arrange(&mut self, size: Vector2) {
        let spot = |button, x: f32, y: f32, radius| ButtonSpot {
            button,
            // Negative values count from the right or bottom edge.
            centre: Vector2::new(
                if x < 0.0 { size.x + x } else { x },
                if y < 0.0 { size.y + y } else { y },
            ),
            radius,
        };
        self.layout = vec![
            spot(TouchButton::Left, 125.0, -125.0, 82.0),
            spot(TouchButton::Right, 320.0, -125.0, 82.0),
            spot(TouchButton::Brake, -125.0, -125.0, 82.0),
            spot(TouchButton::Drift, -310.0, -110.0, 66.0),
            spot(TouchButton::Pause, -56.0, 56.0, 34.0),
            spot(TouchButton::Camera, -142.0, 56.0, 34.0),
            spot(TouchButton::Reset, -228.0, 56.0, 34.0),
        ];
        if !self.auto_accelerate {
            self.layout
                .push(spot(TouchButton::Accelerate, -140.0, -310.0, 78.0));
        }
    }

    /// Follows fingers and notices which device is in use. Returns a button
    /// that has just been touched.
    pub fn handle(&mut self, event: &Gd<InputEvent>) -> Option<TouchButton> {
        if let Ok(touch) = event.clone().try_cast::<InputEventScreenTouch>() {
            self.touch = true;
            if touch.is_pressed() {
                let at = touch.get_position();
                self.fingers.insert(touch.get_index(), at);
                return self.button_at(at);
            }
            self.fingers.remove(&touch.get_index());
        } else if let Ok(drag) = event.clone().try_cast::<InputEventScreenDrag>() {
            self.fingers.insert(drag.get_index(), drag.get_position());
        } else if event.clone().try_cast::<InputEventKey>().is_ok()
            || event.clone().try_cast::<InputEventJoypadButton>().is_ok()
            || event
                .clone()
                .try_cast::<InputEventJoypadMotion>()
                .is_ok_and(|motion| motion.get_axis_value().abs() > 0.4)
        {
            // Android sends its back gesture as a key; that is still touch.
            let back = event
                .clone()
                .try_cast::<InputEventKey>()
                .is_ok_and(|key| key.get_keycode() == Key::BACK);
            if !back {
                self.touch = false;
                self.fingers.clear();
            }
        }
        None
    }

    fn button_at(&self, at: Vector2) -> Option<TouchButton> {
        self.layout
            .iter()
            .map(|spot| (spot, spot.centre.distance_to(at) / spot.radius))
            // Thumbs are imprecise, so near misses count.
            .filter(|(_, d)| *d < 1.3)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(spot, _)| spot.button)
    }

    pub fn is_touched(&self, button: TouchButton) -> bool {
        self.touch
            && self
                .fingers
                .values()
                .any(|at| self.button_at(*at) == Some(button))
    }

    pub fn read(&self) -> vehicle::Controls {
        if self.touch {
            let held = |button| f32::from(u8::from(self.is_touched(button)));
            let brake = held(TouchButton::Brake);
            let throttle = if self.auto_accelerate {
                1.0 - brake
            } else {
                held(TouchButton::Accelerate)
            };
            return vehicle::Controls {
                steer: held(TouchButton::Right) - held(TouchButton::Left),
                throttle,
                brake,
                handbrake: self.is_touched(TouchButton::Drift),
            };
        }
        let input = Input::singleton();
        let steer = input.get_axis("race_left", "race_right");
        vehicle::Controls {
            // Gentler around the middle of the stick.
            steer: steer.abs().powf(1.4).copysign(steer),
            throttle: input.get_action_strength("race_accelerate"),
            brake: input.get_action_strength("race_brake"),
            handbrake: input.is_action_pressed("race_drift"),
        }
    }
}
