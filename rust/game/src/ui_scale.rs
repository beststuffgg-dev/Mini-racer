//! How large the menus and dials are.

use godot::classes::Window;
use godot::prelude::*;

use crate::menu::{Menu, Page};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiScale {
    Tiny,
    Small,
    #[default]
    Normal,
    Large,
    Largest,
}

impl UiScale {
    pub const ALL: [UiScale; 5] = [
        UiScale::Tiny,
        UiScale::Small,
        UiScale::Normal,
        UiScale::Large,
        UiScale::Largest,
    ];

    pub fn name(self) -> &'static str {
        ["tiny", "small", "normal", "large", "largest"][self as usize]
    }

    fn factor(self) -> f32 {
        [0.5, 0.8, 1.0, 1.15, 1.3][self as usize]
    }
}

/// Keeps everything at the wanted size, or as near to it as a page allows.
#[derive(Default)]
pub struct Sizer {
    /// What it was last worked out for.
    known: Option<(UiScale, Option<Page>, Vector2i)>,
    factor: f32,
}

impl Sizer {
    pub fn update(&mut self, window: &mut Gd<Window>, wanted: UiScale, menu: &Menu) {
        let page = menu.showing();
        let known = Some((wanted, page, window.get_size()));
        let changed = self.known != known;
        self.known = known;
        // A page too big for the screen gets as large as it can be. Its usual
        // size always fits.
        let now = window.get_content_scale_factor();
        let most = match page {
            Some(_) => (now * menu.room(window.get_visible_rect().size) - 0.005).max(1.0),
            None => f32::MAX,
        };
        let factor = wanted.factor().min(most);
        // Text may break differently at the new size, and then need more room
        // than it seemed. Growing again for that would never end.
        if changed || factor < self.factor {
            self.factor = factor;
            window.set_content_scale_factor(factor);
        }
    }
}
