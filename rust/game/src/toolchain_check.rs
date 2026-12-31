//! Milestone 0 test screen: proves that Rust code runs on each platform and
//! that touch, keyboard and controller input all reach it.

use std::collections::HashMap;

use godot::classes::{
    INode3D, Input, InputEvent, InputEventJoypadButton, InputEventKey, InputEventScreenDrag,
    InputEventScreenTouch, Label, Node3D, Os, RenderingServer,
};
use godot::global::{JoyAxis, Key};
use godot::prelude::*;

const STICK_DEADZONE: f32 = 0.15;
const TURN_SPEED: f32 = 2.5;

#[derive(GodotClass)]
#[class(init, base=Node3D)]
struct ToolchainCheck {
    #[export]
    car: OnEditor<Gd<Node3D>>,
    #[export]
    status: OnEditor<Gd<Label>>,
    /// Position of each finger currently on the screen.
    touches: HashMap<i32, Vector2>,
    last_input: String,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for ToolchainCheck {
    fn ready(&mut self) {
        self.last_input = "none yet".into();
        godot_print!("Mini Racer: Rust loaded on {}", Os::singleton().get_name());
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(touch) = event.clone().try_cast::<InputEventScreenTouch>() {
            if touch.is_pressed() {
                self.touches.insert(touch.get_index(), touch.get_position());
                self.last_input = format!("touch, finger {}", touch.get_index() + 1);
            } else {
                self.touches.remove(&touch.get_index());
            }
        } else if let Ok(drag) = event.clone().try_cast::<InputEventScreenDrag>() {
            self.touches.insert(drag.get_index(), drag.get_position());
        } else if let Ok(button) = event.clone().try_cast::<InputEventJoypadButton>() {
            if button.is_pressed() {
                self.last_input = format!("controller button {}", button.get_button_index().ord());
            }
        } else if let Ok(key) = event.try_cast::<InputEventKey>()
            && key.is_pressed()
        {
            self.last_input = format!("key {}", key.as_text());
        }
    }

    fn process(&mut self, delta: f64) {
        let steer = self.steering();
        self.car.rotate_y(-steer * TURN_SPEED * delta as f32);
        let text = self.status_text(steer);
        self.status.set_text(&text);
    }
}

impl ToolchainCheck {
    /// Combined steering from every input method: -1 is left, 1 is right.
    fn steering(&self) -> f32 {
        let input = Input::singleton();
        let mut steer = 0.0;

        if input.is_key_pressed(Key::A) || input.is_key_pressed(Key::LEFT) {
            steer -= 1.0;
        }
        if input.is_key_pressed(Key::D) || input.is_key_pressed(Key::RIGHT) {
            steer += 1.0;
        }
        for device in input.get_connected_joypads().iter_shared() {
            let axis = input.get_joy_axis(device as i32, JoyAxis::LEFT_X);
            if axis.abs() > STICK_DEADZONE {
                steer += axis;
            }
        }
        let middle = self.screen_width() / 2.0;
        for position in self.touches.values() {
            steer += if position.x < middle { -1.0 } else { 1.0 };
        }
        steer.clamp(-1.0, 1.0)
    }

    fn screen_width(&self) -> f32 {
        self.base()
            .get_viewport()
            .map_or(0.0, |viewport| viewport.get_visible_rect().size.x)
    }

    fn status_text(&self, steer: f32) -> String {
        let os = Os::singleton();
        let input = Input::singleton();
        let controllers: Vec<String> = input
            .get_connected_joypads()
            .iter_shared()
            .map(|device| input.get_joy_name(device as i32).to_string())
            .collect();
        let controllers = if controllers.is_empty() {
            "none".into()
        } else {
            controllers.join(", ")
        };
        let rendering = RenderingServer::singleton();

        format!(
            "Rust is running\n\
             Platform: {} {}\n\
             Graphics: {} ({})\n\
             FPS: {}\n\
             Controllers: {controllers}\n\
             Fingers down: {}\n\
             Last input: {}\n\
             Steering: {steer:+.2}",
            os.get_name(),
            os.get_version(),
            rendering.get_video_adapter_name(),
            rendering.get_current_rendering_method(),
            godot::classes::Engine::singleton().get_frames_per_second(),
            self.touches.len(),
            self.last_input,
        )
    }
}
