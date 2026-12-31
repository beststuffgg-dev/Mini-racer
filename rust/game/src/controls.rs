//! Reads touch, controller and keyboard into one set of car controls.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use godot::classes::{
    DisplayServer, Input, InputEvent, InputEventJoypadButton, InputEventJoypadMotion,
    InputEventKey, InputEventScreenDrag, InputEventScreenTouch, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key};
use godot::prelude::*;
use racer_core::vehicle;

use crate::haptics::Hands;
use crate::settings::Steering;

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
    Left,
    Right,
    Accelerate,
    Brake,
    Reset,
    Camera,
    Radio,
    Pause,
}

impl TouchButton {
    /// The one next to it that a thumb can slide over to without lifting.
    fn partner(self) -> Option<TouchButton> {
        match self {
            TouchButton::Left => Some(TouchButton::Right),
            TouchButton::Right => Some(TouchButton::Left),
            TouchButton::Accelerate => Some(TouchButton::Brake),
            TouchButton::Brake => Some(TouchButton::Accelerate),
            _ => None,
        }
    }
}

/// An on-screen button in viewport units: round, or higher than it is wide if
/// it is a pedal.
#[derive(Clone, Copy, Debug)]
pub struct ButtonSpot {
    pub button: TouchButton,
    pub centre: Vector2,
    pub half: Vector2,
}

impl ButtonSpot {
    pub const ARROW: Vector2 = Vector2::splat(76.0);
    pub const ACCELERATOR: Vector2 = Vector2::new(58.0, 104.0);
    pub const BRAKE: Vector2 = Vector2::new(66.0, 80.0);

    /// 0 in the middle and 1 at the edge.
    fn away(&self, at: Vector2) -> f32 {
        let away = (at - self.centre).abs() / self.half;
        if self.half.x == self.half.y {
            away.length()
        } else {
            away.x.max(away.y)
        }
    }
}

/// A steering wheel to turn with a thumb.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    pub centre: Vector2,
    /// How far it is turned, in radians to the right.
    pub turned: f32,
    /// Where the finger was last, seen from the middle.
    grip: Option<f32>,
}

impl Wheel {
    pub const RADIUS: f32 = 138.0;
    /// Turned this far it steers all the way.
    const LOCK: f32 = 1.9;
    /// How quickly it comes back when let go, in radians a second.
    const RETURN: f32 = 9.0;

    fn catches(&self, finger: Vector2) -> bool {
        finger.distance_to(self.centre) < Self::RADIUS + 44.0
    }

    fn take(&mut self, finger: Vector2) {
        self.grip = Some((finger - self.centre).angle());
    }

    fn drag(&mut self, finger: Vector2) {
        let from_middle = finger - self.centre;
        // So close to the middle, the least movement would spin it.
        if from_middle.length() < 24.0 {
            self.grip = None;
            return;
        }
        let now = from_middle.angle();
        if let Some(before) = self.grip {
            let by = (now - before + PI).rem_euclid(TAU) - PI;
            self.turned = (self.turned + by).clamp(-Self::LOCK, Self::LOCK);
        }
        self.grip = Some(now);
    }

    fn value(&self) -> f32 {
        self.turned / Self::LOCK
    }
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
    Wheel,
    Pedal,
    Button(TouchButton),
}

pub struct PlayerInput {
    /// Whether to show on-screen controls: true until another device is used.
    pub touch: bool,
    /// The controller in use, if it is one.
    pub controller: Option<i32>,
    pub steering: Steering,
    /// Steering on the right and pedals on the left.
    pub swapped: bool,
    pub layout: Vec<ButtonSpot>,
    pub steer: Slider,
    /// Up accelerates, down brakes.
    pub pedal: Slider,
    pub wheel: Wheel,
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
            controller: None,
            steering: Steering::default(),
            swapped: false,
            layout: Vec::new(),
            steer: Slider::default(),
            pedal: Slider::default(),
            wheel: Wheel::default(),
            fingers: HashMap::new(),
        }
    }

    /// Places the on-screen controls on a screen of this size, keeping
    /// `inset` clear at the left and right. A driver who changes gear `by_hand`
    /// gets a large button for it.
    pub fn arrange(&mut self, size: Vector2, inset: f32, by_hand: bool) {
        let from_right = |x: f32, y: f32| Vector2::new(size.x - inset - x, y);
        let from_left = |x: f32, y: f32| Vector2::new(inset + x, y);
        // From the side that the pedals are on, and from the other one.
        let swapped = self.swapped;
        let pedals = |x, y| {
            if swapped {
                from_left(x, size.y - y)
            } else {
                from_right(x, size.y - y)
            }
        };
        let steers = |x, y| {
            if swapped {
                from_right(x, size.y - y)
            } else {
                from_left(x, size.y - y)
            }
        };
        let spot = |button, centre, half| ButtonSpot {
            button,
            centre,
            half,
        };
        let round = Vector2::splat;
        let sliders = self.steering == Steering::Sliders;
        self.layout = vec![
            spot(TouchButton::Pause, from_right(56.0, 56.0), round(34.0)),
            spot(TouchButton::Camera, from_right(142.0, 56.0), round(34.0)),
            spot(TouchButton::Radio, from_right(228.0, 56.0), round(34.0)),
            spot(TouchButton::Reset, from_right(314.0, 56.0), round(34.0)),
            match (by_hand, sliders) {
                (true, true) => spot(TouchButton::Shift, pedals(326.0, 124.0), round(84.0)),
                (true, false) => spot(TouchButton::Shift, pedals(180.0, 330.0), round(76.0)),
                (false, true) => spot(TouchButton::Handbrake, pedals(310.0, 110.0), round(66.0)),
                (false, false) => spot(TouchButton::Handbrake, pedals(180.0, 316.0), round(60.0)),
            },
        ];
        if !sliders {
            self.layout.extend([
                spot(
                    TouchButton::Accelerate,
                    pedals(98.0, 136.0),
                    ButtonSpot::ACCELERATOR,
                ),
                spot(TouchButton::Brake, pedals(246.0, 112.0), ButtonSpot::BRAKE),
            ]);
        }
        if self.steering == Steering::Arrows {
            let [near, far] = [120.0, 300.0].map(|x| steers(x, 122.0));
            let (left, right) = if swapped { (far, near) } else { (near, far) };
            self.layout.extend([
                spot(TouchButton::Left, left, ButtonSpot::ARROW),
                spot(TouchButton::Right, right, ButtonSpot::ARROW),
            ]);
        }
        self.wheel.centre = steers(210.0, 176.0);
        self.steer.centre = steers(250.0, 120.0);
        self.steer.travel = Slider::STEER_TRAVEL;
        self.steer.dead = 0.12;
        self.pedal.centre = pedals(120.0, 220.0);
        self.pedal.travel = Slider::PEDAL_TRAVEL;
        self.pedal.dead = 0.16;
    }

    /// Lets the wheel turn back by itself.
    pub fn relax(&mut self, delta: f32) {
        if !self.fingers.values().any(|hold| *hold == Hold::Wheel) {
            let by = Wheel::RETURN * delta;
            let turned = self.wheel.turned;
            self.wheel.turned = (turned.abs() - by).max(0.0).copysign(turned);
        }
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
            let (finger, at) = (drag.get_index(), drag.get_position());
            match self.fingers.get(&finger) {
                Some(Hold::Steer) => self.steer.place(at),
                Some(Hold::Pedal) => self.pedal.place(at),
                Some(Hold::Wheel) => self.wheel.drag(at),
                Some(Hold::Button(held)) => {
                    let over = self.button_at(at).filter(|b| held.partner() == Some(*b));
                    if let Some(button) = over {
                        self.fingers.insert(finger, Hold::Button(button));
                    }
                }
                None => {}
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
                let key = event.clone().try_cast::<InputEventKey>().is_ok();
                self.controller = (!key).then(|| event.get_device());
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
        } else if self.steering == Steering::Wheel && self.wheel.catches(at) && free(Hold::Wheel) {
            self.wheel.take(at);
            Hold::Wheel
        } else if self.steering != Steering::Sliders {
            return None;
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
            Some(Hold::Wheel) => self.wheel.grip = None,
            _ => {}
        }
    }

    /// Forgets every finger, for when a menu opens over the controls.
    pub fn let_go_of_all(&mut self) {
        self.fingers.clear();
        self.steer.release();
        self.pedal.release();
        self.wheel = Wheel::default();
    }

    fn button_at(&self, at: Vector2) -> Option<TouchButton> {
        self.layout
            .iter()
            .map(|spot| (spot, spot.away(at)))
            // Near misses count.
            .filter(|(_, d)| *d < 1.2)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(spot, _)| spot.button)
    }

    pub fn hands(&self) -> Hands {
        match self.controller {
            _ if self.touch => Hands::Phone,
            Some(device) => Hands::Controller(device),
            None => Hands::Keyboard,
        }
    }

    pub fn is_touched(&self, button: TouchButton) -> bool {
        self.fingers.values().any(|h| *h == Hold::Button(button))
    }

    pub fn read(&self) -> vehicle::Controls {
        if self.touch {
            let pressed = |button| f32::from(u8::from(self.is_touched(button)));
            let (pedal, brake) = match self.steering {
                Steering::Sliders => {
                    let pedal = self.pedal.value();
                    // Full power well before the end, so the thumb can relax.
                    (pedal * 1.35, -pedal * 1.2)
                }
                _ => (
                    pressed(TouchButton::Accelerate),
                    pressed(TouchButton::Brake),
                ),
            };
            let steer = match self.steering {
                Steering::Sliders => self.steer.value(),
                Steering::Arrows => pressed(TouchButton::Right) - pressed(TouchButton::Left),
                Steering::Wheel => self.wheel.value(),
            };
            return vehicle::Controls {
                // Gentler near the middle, full lock at the end.
                steer: steer.abs().powf(1.25).copysign(steer),
                throttle: pedal.clamp(0.0, 1.0),
                brake: brake.clamp(0.0, 1.0),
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
