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

const HANDBRAKE: &str = "race_handbrake";
pub const SHIFT: &str = "race_shift";
pub const RESET: &str = "race_reset";
pub const CAMERA: &str = "race_camera";
pub const RADIO: &str = "race_radio";
pub const PAUSE: &str = "race_pause";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchButton {
    Handbrake,
    /// In place of the handbrake, in a drag race.
    Shift,
    Reset,
    Camera,
    Radio,
    Pause,
}

/// A round on-screen button in viewport units.
#[derive(Clone, Copy, Debug)]
pub struct ButtonSpot {
    pub button: TouchButton,
    pub centre: Vector2,
    pub radius: f32,
}

/// A puck held under the thumb and slid along a bar. Around the middle of the
/// bar it does nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slider {
    pub centre: Vector2,
    /// Which way the puck moves for a value of 1; as long as its travel.
    pub travel: Vector2,
    /// Share of the travel, either side of the middle, that does nothing.
    pub dead: f32,
    /// Where the puck is, -1 to 1.
    pub puck: f32,
    pub held: bool,
}

impl Slider {
    /// Half the bar's thickness.
    pub const THICKNESS: f32 = 44.0;
    pub const PUCK: f32 = 54.0;
    /// How far each puck moves to either side of its middle.
    pub const STEER_TRAVEL: Vector2 = Vector2::new(150.0, 0.0);
    pub const PEDAL_TRAVEL: Vector2 = Vector2::new(0.0, -125.0);

    fn place(&mut self, finger: Vector2) {
        let along = (finger - self.centre).dot(self.travel) / self.travel.length_squared();
        self.puck = along.clamp(-1.0, 1.0);
        self.held = true;
    }

    fn release(&mut self) {
        self.puck = 0.0;
        self.held = false;
    }

    /// The puck's position with the dead middle taken out, -1 to 1.
    pub fn value(&self) -> f32 {
        let past = (self.puck.abs() - self.dead).max(0.0) / (1.0 - self.dead);
        past.copysign(self.puck)
    }

    /// Whether a finger landing here takes hold of the puck. Thumbs are
    /// imprecise, so the area is larger than the bar.
    fn catches(&self, finger: Vector2) -> bool {
        let reach = self.travel.abs() + Vector2::splat(Self::PUCK + 34.0);
        let away = (finger - self.centre).abs();
        away.x < reach.x && away.y < reach.y
    }
}

/// What a finger took hold of when it landed. It keeps hold until it lifts,
/// even if it slides away.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    Steer,
    Pedal,
    Button(TouchButton),
}

pub struct PlayerInput {
    /// Whether to show on-screen controls: true until another device is used.
    pub touch: bool,
    pub layout: Vec<ButtonSpot>,
    pub steer: Slider,
    /// Up accelerates, down brakes.
    pub pedal: Slider,
    fingers: HashMap<i32, Hold>,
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
    define(HANDBRAKE, &[Key::SPACE], &[JoyButton::A], None);
    define(SHIFT, &[Key::SPACE, Key::E], &[JoyButton::A], None);
    define(RESET, &[Key::R], &[JoyButton::Y], None);
    define(CAMERA, &[Key::C], &[JoyButton::RIGHT_SHOULDER], None);
    define(RADIO, &[Key::M], &[JoyButton::LEFT_SHOULDER], None);
    define(PAUSE, &[Key::ESCAPE], &[JoyButton::START], None);
}

impl PlayerInput {
    pub fn new() -> Self {
        Self {
            touch: DisplayServer::singleton().is_touchscreen_available(),
            layout: Vec::new(),
            steer: Slider::default(),
            pedal: Slider::default(),
            fingers: HashMap::new(),
        }
    }

    /// Places the on-screen controls on a screen of this size, keeping
    /// `inset` clear at the left and right. A driver who changes gear `by_hand`
    /// gets a large button for it.
    pub fn arrange(&mut self, size: Vector2, inset: f32, by_hand: bool) {
        let from_right = |x: f32, y: f32| Vector2::new(size.x - inset - x, y);
        let spot = |button, centre, radius| ButtonSpot {
            button,
            centre,
            radius,
        };
        self.layout = vec![
            if by_hand {
                spot(TouchButton::Shift, from_right(326.0, size.y - 124.0), 84.0)
            } else {
                spot(
                    TouchButton::Handbrake,
                    from_right(310.0, size.y - 110.0),
                    66.0,
                )
            },
            spot(TouchButton::Pause, from_right(56.0, 56.0), 34.0),
            spot(TouchButton::Camera, from_right(142.0, 56.0), 34.0),
            spot(TouchButton::Radio, from_right(228.0, 56.0), 34.0),
            spot(TouchButton::Reset, from_right(314.0, 56.0), 34.0),
        ];
        self.steer.centre = Vector2::new(inset + 250.0, size.y - 120.0);
        self.steer.travel = Slider::STEER_TRAVEL;
        self.steer.dead = 0.12;
        self.pedal.centre = from_right(120.0, size.y - 220.0);
        self.pedal.travel = Slider::PEDAL_TRAVEL;
        self.pedal.dead = 0.16;
    }

    /// Follows fingers and notices which device is in use. Returns a button
    /// that has just been touched.
    pub fn handle(&mut self, event: &Gd<InputEvent>) -> Option<TouchButton> {
        if let Ok(touch) = event.clone().try_cast::<InputEventScreenTouch>() {
            self.touch = true;
            if touch.is_pressed() {
                return self.take_hold(touch.get_index(), touch.get_position());
            }
            self.let_go(touch.get_index());
        } else if let Ok(drag) = event.clone().try_cast::<InputEventScreenDrag>() {
            match self.fingers.get(&drag.get_index()) {
                Some(Hold::Steer) => self.steer.place(drag.get_position()),
                Some(Hold::Pedal) => self.pedal.place(drag.get_position()),
                _ => {}
            }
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
                self.let_go_of_all();
            }
        }
        None
    }

    fn take_hold(&mut self, finger: i32, at: Vector2) -> Option<TouchButton> {
        let free = |hold| !self.fingers.values().any(|h| *h == hold);
        // Buttons first: the handbrake sits close to the pedal.
        let hold = if let Some(button) = self.button_at(at) {
            Hold::Button(button)
        } else if self.steer.catches(at) && free(Hold::Steer) {
            self.steer.place(at);
            Hold::Steer
        } else if self.pedal.catches(at) && free(Hold::Pedal) {
            self.pedal.place(at);
            Hold::Pedal
        } else {
            return None;
        };
        self.fingers.insert(finger, hold);
        match hold {
            Hold::Button(button) => Some(button),
            _ => None,
        }
    }

    fn let_go(&mut self, finger: i32) {
        match self.fingers.remove(&finger) {
            Some(Hold::Steer) => self.steer.release(),
            Some(Hold::Pedal) => self.pedal.release(),
            _ => {}
        }
    }

    /// Forgets every finger, for when a menu opens over the controls.
    pub fn let_go_of_all(&mut self) {
        self.fingers.clear();
        self.steer.release();
        self.pedal.release();
    }

    fn button_at(&self, at: Vector2) -> Option<TouchButton> {
        self.layout
            .iter()
            .map(|spot| (spot, spot.centre.distance_to(at) / spot.radius))
            // Near misses count.
            .filter(|(_, d)| *d < 1.2)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(spot, _)| spot.button)
    }

    pub fn is_touched(&self, button: TouchButton) -> bool {
        self.fingers.values().any(|h| *h == Hold::Button(button))
    }

    pub fn read(&self) -> vehicle::Controls {
        if self.touch {
            let (steer, pedal) = (self.steer.value(), self.pedal.value());
            return vehicle::Controls {
                // Gentler near the middle, full lock at the end.
                steer: steer.abs().powf(1.25).copysign(steer),
                // Full power well before the end, so the thumb can relax.
                throttle: (pedal * 1.35).clamp(0.0, 1.0),
                brake: (-pedal * 1.2).clamp(0.0, 1.0),
                handbrake: self.is_touched(TouchButton::Handbrake),
                shift: false,
            };
        }
        let input = Input::singleton();
        let steer = input.get_axis("race_left", "race_right");
        vehicle::Controls {
            // Gentler around the middle of the stick.
            steer: steer.abs().powf(1.4).copysign(steer),
            throttle: input.get_action_strength("race_accelerate"),
            brake: input.get_action_strength("race_brake"),
            handbrake: input.is_action_pressed(HANDBRAKE),
            shift: false,
        }
    }
}
