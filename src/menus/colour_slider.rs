//! The slider for the colour of the player, in the license and in the shop.

use super::Menus;
use super::screen::{BOX_COLOUR, Screen};
use crate::computer::keys;

const LAST_COLOUR: i32 = 253;
const STEP: i32 = 2;
const WIDTH: i32 = 294;
const HEIGHT: i32 = 24;
const KNOB_LEFT: i32 = 20;

pub fn next_colour(colour: i32, key: usize) -> i32 {
    match key {
        keys::LEFT if colour > 0 => colour - STEP,
        keys::RIGHT if colour < LAST_COLOUR => colour + STEP,
        _ => colour,
    }
}

impl Screen {
    pub fn draw_colour_bar(&mut self, x: i32, y: i32) {
        self.draw(self.pictures.colour_bar.at(0), x + 6, y + 4);
    }

    pub fn draw_colour_slider(&mut self, colour: i32, x: i32, y: i32) {
        self.draw_colour_bar(x, y);
        self.draw(self.pictures.colour_knob.at(0), x + KNOB_LEFT + colour, y);
    }

    pub fn redraw_colour_slider(&mut self, colour: i32, x: i32, y: i32) {
        self.fill(x, y, WIDTH, HEIGHT, BOX_COLOUR);
        self.draw_colour_slider(colour, x, y);
    }
}

impl Menus {
    /// With the points at its sides where it was before.
    pub(super) fn show_colour_knob(&mut self, colour: i32, x: i32, y: i32) {
        const KNOB_WIDTH: i32 = 10;
        self.show_area(x + KNOB_LEFT + colour - STEP, y, KNOB_WIDTH + 2 * STEP, HEIGHT);
    }
}
