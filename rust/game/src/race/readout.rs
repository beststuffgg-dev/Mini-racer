//! Gathers what the screen shows while driving.

use godot::classes::{DisplayServer, Os};
use godot::prelude::*;
use racer_core::track::LAPS;
use racer_core::vehicle::Damage;

use super::{Phase, Race, lamps_lit};
use crate::hud::{ByHand, HudState, Lamps, Standing};
use crate::radio::Radio;
use crate::settings::Steering;

impl Race {
    pub(super) fn show_hud(&mut self) {
        let size = self.hud.get_size();
        let inset = side_inset(size);
        let menu_open = self.menu().is_open();
        let Some(stage) = &mut self.stage else {
            return;
        };
        self.input.arrange(size, inset, stage.car.gearbox.is_some());
        let lamps = match self.phase {
            Phase::Countdown(left) => Some(Lamps::Counting(lamps_lit(left))),
            Phase::Racing if stage.time < 1.0 => Some(Lamps::Go),
            _ => None,
        };
        let message = if matches!(lamps, Some(Lamps::Go)) {
            "Go!".into()
        } else {
            String::new()
        };
        let touch = self.input.touch && self.phase != Phase::Finished;
        let buttons = if touch {
            let layout = &self.input.layout;
            layout
                .iter()
                .map(|spot| (*spot, self.input.is_touched(spot.button)))
                .collect()
        } else {
            Vec::new()
        };
        let state = HudState {
            visible: true,
            notes: if menu_open {
                Vec::new()
            } else {
                let ahead = stage.track.notes_ahead(stage.progress + 2.0, 418.0);
                ahead.take(4).collect()
            },
            standing: stage.field.as_ref().map(|(field, _)| Standing {
                place: stage.place,
                lap: (stage.event.course.goes_round())
                    .then(|| (stage.splits.0.len() as u32 + 1).min(LAPS)),
                rivals: field.rivals.iter().map(|r| r.progress).collect(),
            }),
            progress: stage.progress,
            start: stage.track.start,
            finish: stage.track.finish,
            time: stage.time,
            goal: stage.targets.within_reach(stage.time),
            split: stage.split(),
            speed_kmh: stage.car.speed() * 3.6,
            gear: stage.car.gear,
            revs: stage.car.rpm / stage.car.spec.redline,
            by_hand: stage.car.gearbox.as_ref().map(ByHand::of),
            damage: broken_parts(&stage.car.damage),
            lamps,
            message,
            radio: (self.radio.as_ref().and_then(Radio::news)).filter(|_| lamps.is_none()),
            buttons,
            sliders: (touch && self.input.steering == Steering::Sliders)
                .then_some([self.input.steer, self.input.pedal]),
            wheel: (touch && self.input.steering == Steering::Wheel).then_some(self.input.wheel),
            inset,
        };
        self.hud.bind_mut().show(state);
    }
}

/// Parts with damage worth mentioning.
fn broken_parts(damage: &Damage) -> Vec<(&'static str, f32)> {
    let wheels = [
        "Front left wheel",
        "Front right wheel",
        "Rear left wheel",
        "Rear right wheel",
    ];
    std::iter::once(("Engine", damage.engine))
        .chain(wheels.into_iter().zip(damage.wheels))
        .filter(|(_, share)| *share >= 0.05)
        .collect()
}

/// Width lost to camera cut-outs on either side, in interface units.
fn side_inset(size: Vector2) -> f32 {
    if !Os::singleton().has_feature("mobile") {
        return 0.0;
    }
    let display = DisplayServer::singleton();
    let window = display.window_get_size();
    let safe = display.get_display_safe_area();
    let left = safe.position.x;
    let right = window.x - (safe.position.x + safe.size.x);
    let scale = size.x / (window.x.max(1) as f32);
    (left.max(right).max(0) as f32 * scale).min(size.x * 0.1)
}
