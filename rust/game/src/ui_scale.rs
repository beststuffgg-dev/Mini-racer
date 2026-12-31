//! How large the menus and dials are.

use godot::classes::Window;
use godot::prelude::*;

use crate::menu::{Menu, Page};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiScale {
    Small,
    #[default]
    Normal,
    Large,
    Largest,
}

impl UiScale {
    pub const ALL: [UiScale; 4] = [
        UiScale::Small,
        UiScale::Normal,
        UiScale::Large,
        UiScale::Largest,
    ];

    pub fn name(self) -> &'static str {
        ["small", "normal", "large", "largest"][self as usize]
    }

    fn factor(self) -> f32 {
        [0.8, 1.0, 1.15, 1.3][self as usize]
    }
}

/// Pages that are too big for the screen shrink in steps of this, down to
/// their usual size at the least, which always fits.
const STEP: f32 = 0.15;
/// Frames until a page has found its new layout.
const SETTLING: u8 = 2;

/// Keeps everything at the wanted size, or as near to it as a page allows.
#[derive(Default)]
pub struct Sizer {
    /// What it was last worked out for.
    known: Option<(UiScale, Option<Page>, Vector2i)>,
    factor: f32,
    wait: u8,
}

impl Sizer {
    pub fn update(&mut self, window: &mut Gd<Window>, wanted: UiScale, menu: &mut Menu) {
        let page = menu.showing();
        let known = Some((wanted, page, window.get_size()));
        if self.known != known {
            self.known = known;
            // Pages with pictures fill the screen as they are.
            let most = if page.is_some_and(Page::fills_the_screen) {
                1.0
            } else {
                f32::MAX
            };
            self.resize(window, wanted.factor().min(most));
        } else if self.wait > 0 {
            self.wait -= 1;
        } else if self.factor > 1.0 && page.is_some() && !menu.fits(window.get_visible_rect().size)
        {
            self.resize(window, (self.factor - STEP).max(1.0));
        }
        // Nobody needs to see a page change its size.
        menu.reveal(self.wait == 0 || self.factor <= 1.0);
    }

    fn resize(&mut self, window: &mut Gd<Window>, factor: f32) {
        self.factor = factor;
        self.wait = SETTLING;
        window.set_content_scale_factor(factor);
    }
}
