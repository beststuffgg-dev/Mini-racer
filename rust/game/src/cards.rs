//! Large buttons that are mostly a picture.

use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter};
use godot::classes::{
    Button, ColorRect, Control, Label, ResourceLoader, ShaderMaterial, Texture2D,
};
use godot::prelude::*;
use racer_core::stars::MOST;
use racer_core::track::{Course, Event};

use crate::convert;
use crate::look;
use crate::menu;
use crate::settings::{course_id, season_name};
use crate::stars::{Row, Stars};

/// The picture of a race of this kind.
pub fn picture_of(event: Event) -> String {
    let time = if event.night { "night" } else { "day" };
    let (course, season) = (course_id(event.course), season_name(event.season));
    format!("{course}-{season}-{time}")
}

/// What a kind of race looks like at its best.
pub fn typical(course: Course) -> &'static str {
    match course {
        Course::Stage => "stage-autumn-day",
        Course::Circuit => "circuit-summer-day",
        Course::Offroad => "offroad-spring-day",
        Course::Street => "street-spring-night",
        Course::Drag => "drag-summer-night",
    }
}

pub struct Card {
    face: Gd<ShaderMaterial>,
    name: Gd<Label>,
    state: Gd<Label>,
    stars: Gd<Stars>,
    /// Which picture is on it.
    picture: String,
}

impl Card {
    fn new(button: &Gd<Button>) -> Card {
        let mut button = button.clone();
        let face = convert::shader_material("res://shaders/card.gdshader");
        let mut front = ColorRect::new_alloc();
        front.set_material(&face);
        front.set_mouse_filter(MouseFilter::IGNORE);
        front.set_anchors_preset(LayoutPreset::FULL_RECT);
        button.add_child(&front);
        let mut line = |height: f32, size: i32, colour: Color| {
            let mut label = Label::new_alloc();
            label.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
            label.set_offset(Side::TOP, -height);
            label.set_offset(Side::BOTTOM, -height + size as f32 * 1.35);
            label.set_offset(Side::LEFT, 20.0);
            label.set_offset(Side::RIGHT, -12.0);
            label.add_theme_font_size_override("font_size", size);
            label.add_theme_color_override("font_color", colour);
            label.set_mouse_filter(MouseFilter::IGNORE);
            button.add_child(&label);
            label
        };
        let name = line(94.0, 36, look::INK);
        let state = line(46.0, 24, look::FAINT);
        let mut stars = Stars::new_alloc();
        stars.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_RIGHT);
        for (side, offset) in [
            (Side::LEFT, -96.0),
            (Side::RIGHT, -10.0),
            (Side::TOP, -46.0),
            (Side::BOTTOM, -14.0),
        ] {
            stars.set_offset(side, offset);
        }
        stars.set_mouse_filter(MouseFilter::IGNORE);
        button.add_child(&stars);
        Card {
            face,
            name,
            state,
            stars,
            picture: String::new(),
        }
    }

    pub fn write(&mut self, name: &str, state: &str) {
        self.name.set_text(name);
        self.state.set_text(state);
    }

    /// Shows how many there are of the most that one event gives.
    pub fn rate(&mut self, earned: usize) {
        let row = Row {
            earned,
            of: MOST,
            says: String::new(),
        };
        self.stars.bind_mut().show_rows(vec![row]);
    }

    pub fn mark(&mut self, chosen: bool, locked: bool) {
        for (name, on) in [("chosen", chosen), ("locked", locked)] {
            let value = f32::from(u8::from(on));
            self.face.set_shader_parameter(name, &value.to_variant());
        }
    }

    /// Pictures are only read from storage when they are about to be seen.
    pub fn put_on(&mut self, picture: &str) {
        if self.picture == picture {
            return;
        }
        let path = format!("res://pictures/{picture}.webp");
        let texture = ResourceLoader::singleton()
            .load(&path)
            .and_then(|resource| resource.try_cast::<Texture2D>().ok());
        let Some(texture) = texture else {
            godot_error!("There is no picture {path}");
            return;
        };
        let wide = texture.get_width() as f32 / texture.get_height() as f32;
        self.face.set_shader_parameter("wide", &wide.to_variant());
        self.face
            .set_shader_parameter("picture", &texture.to_variant());
        self.picture = picture.into();
    }
}

/// Makes cards of the buttons in a row.
pub fn cards<T: Copy>(row: &menu::Row<T>) -> Vec<(T, Card)> {
    row.iter()
        .map(|(value, button)| (*value, Card::new(button)))
        .collect()
}

/// Whether cards on this page can be seen, and so need their pictures.
pub fn on_show(root: &Gd<Control>, page: &str) -> bool {
    root.get_node_as::<Control>(page).is_visible()
}
