//! Shakes the phone or the controller in the player's hands.

use godot::classes::Input;
use godot::prelude::*;
use racer_core::feel::{Buzz, Feel};
use racer_core::vehicle::Car;

use crate::settings::Vibration;

/// Phones cannot tell weaker buzzes from none at all.
const WEAKEST: f32 = 0.12;

/// What the player holds.
#[derive(Clone, Copy)]
pub enum Hands {
    Phone,
    Controller(i32),
    Keyboard,
}

#[derive(Default)]
pub struct Haptics {
    feel: Feel,
}

impl Haptics {
    /// Passes on what `car` does during `delta` seconds. `hit` is how hard it
    /// was hit just now.
    pub fn follow(&mut self, car: &Car, hit: f32, delta: f32, hands: Hands, level: Vibration) {
        if let Some(buzz) = self.feel.step(car, hit, delta) {
            shake(buzz, hands, level.strength());
        }
    }
}

fn shake(buzz: Buzz, hands: Hands, level: f32) {
    let strength = buzz.strength * level;
    if strength <= 0.0 {
        return;
    }
    let mut input = Input::singleton();
    match hands {
        Hands::Phone => {
            let milliseconds = (buzz.lasts * 1000.0) as i32;
            input
                .vibrate_handheld_ex()
                .duration_ms(milliseconds)
                .amplitude(strength.clamp(WEAKEST, 1.0))
                .done();
        }
        Hands::Controller(device) => {
            // The motor on one side is heavy and slow, the other light and
            // quick. Both take a moment to get going.
            let (light, heavy) = if buzz.deep {
                (strength * 0.3, strength)
            } else {
                (strength, strength * 0.15)
            };
            input
                .start_joy_vibration_ex(device, light, heavy)
                .duration(buzz.lasts + 0.05)
                .done();
        }
        Hands::Keyboard => {}
    }
}

/// How strong a level is, by example.
pub fn try_out(hands: Hands, level: Vibration) {
    let buzz = Buzz {
        strength: 0.8,
        lasts: 0.12,
        deep: true,
    };
    shake(buzz, hands, level.strength());
}
