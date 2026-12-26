//! What the shop and the black market have in common: a first place at the top left (the cars or the
//! loan shark), a row of five places below, and a box with a text about the selected one.

use super::Menus;
use super::colours::{COLOURS, FULL_BRIGHTNESS};
use super::films::Film;
use super::pictures::Picture;
use super::savegames::QuickSave;
use super::screen::{BOX_COLOUR, Screen};
use super::text::Font;

#[derive(Clone, Copy, PartialEq)]
pub enum Counter {
    Shop,
    BlackMarket,
}

pub const PLACES: usize = 6;
pub const LEAVE: usize = PLACES - 1; // the way out
pub const FIRST_X: i32 = 16;
pub const FIRST_Y: i32 = 125;
pub const ROW_Y: i32 = 253;
pub const PICTURE_OFFSET: i32 = 16; // below the top of a place
pub const PRICE_OFFSET: i32 = 82;

const TEXT_X: i32 = 170;
const TEXT_Y: i32 = 124;
const LINE_HEIGHT: i32 = 16;

/// Of one in the row.
pub fn x_of_place(place: usize) -> i32 {
    const DISTANCE: i32 = 104;
    FIRST_X + DISTANCE * (place as i32 - 1)
}

fn frame_of_place(counter: Counter, place: usize) -> (i32, i32, i32, i32) {
    const WIDTH: i32 = 108;
    const HEIGHT: i32 = 114;
    const LEFT: i32 = 6;
    const TOP: i32 = 10;
    match (place, counter) {
        (0, Counter::Shop) => (0, FIRST_Y - TOP, 128, HEIGHT), // the cars have an arrow at each side
        (0, Counter::BlackMarket) => (FIRST_X - LEFT, FIRST_Y - TOP, WIDTH, HEIGHT),
        _ => (x_of_place(place) - LEFT, ROW_Y - TOP, WIDTH, HEIGHT),
    }
}

impl Screen {
    pub fn draw_place(&mut self, picture: Picture, place: usize) {
        let (x, y) = if place == 0 { (FIRST_X, FIRST_Y) } else { (x_of_place(place), ROW_Y) };
        self.draw_solid(picture, x, y);
    }

    pub fn draw_counter_frame(&mut self, counter: Counter, place: usize) {
        let (x, y, width, height) = frame_of_place(counter, place);
        self.draw_frame(x, y, width, height);
    }

    fn erase_counter_frame(&mut self, counter: Counter, place: usize) {
        let (x, y, width, height) = frame_of_place(counter, place);
        self.erase_frame(x, y, width, height);
    }

    pub fn move_counter_frame(&mut self, counter: Counter, from: usize, to: usize) {
        self.erase_counter_frame(counter, from);
        self.draw_counter_frame(counter, to);
    }

    //--- The box ------------------------------------------------------------

    pub fn draw_counter_box(&mut self) {
        self.draw_box(144, 114, 384, 119);
    }

    pub fn draw_counter_text(&mut self, text: &[&str; 6]) {
        self.draw_counter_box();
        for (line, y) in text.iter().zip((TEXT_Y..).step_by(LINE_HEIGHT as usize)) {
            self.write_marked(line, TEXT_X, y);
        }
    }

    /// In colour.
    pub fn write_counter_line(&mut self, text: &str, line: i32) {
        self.write(Font::SmallColoured, text, TEXT_X, TEXT_Y + LINE_HEIGHT * line);
    }
}

//--- Purchases --------------------------------------------------------------

/// After a purchase its text is seen for a while, and then the offer of the place comes back.
#[derive(Default)]
pub struct PurchaseText {
    frames: i32,
}

impl PurchaseText {
    pub fn start(&mut self) {
        self.frames = 310;
    }

    /// At every frame; true only once.
    pub fn is_over(&mut self) -> bool {
        self.frames = (self.frames - 1).max(0);
        self.frames == 1
    }
}

impl Menus {
    /// If not, it says so.
    pub(super) fn can_pay(&mut self, price: i32) -> bool {
        let missing = price - self.game.player().money;
        if missing <= 0 {
            return true;
        }
        let y = |line| TEXT_Y + LINE_HEIGHT * line;
        self.screen.fill(TEXT_X, y(1), 347, 80, BOX_COLOUR); // the title of the offer stays
        self.screen.write_marked("No dough, no go, bro. No money,", TEXT_X, y(2));
        self.screen.write_marked(&format!("honey. [You are ${missing} [short."), TEXT_X, y(3));
        self.screen.write_marked("Gotta earn it. Go do it already.", TEXT_X, y(4));
        self.show_screen();
        self.refuse();
        self.purchase_text.start();
        false
    }

    //--- The way out --------------------------------------------------------

    pub(super) fn draw_leave_place(&mut self, text: &[&str; 6]) {
        self.screen.draw_place(self.pictures.counter_places.at(4), LEAVE);
        self.screen.draw_counter_text(text);
        self.draw_film(Film::Leave, 0, x_of_place(LEAVE), ROW_Y + PICTURE_OFFSET);
    }

    pub(super) fn show_next_leave_picture(&mut self) {
        self.show_next_picture(Film::Leave, 0, x_of_place(LEAVE), ROW_Y + PICTURE_OFFSET);
    }

    //--- The whole screen ---------------------------------------------------

    /// After F2 or F3: draws the place again and says what they did.
    pub(super) fn finish_quick_save(&mut self, counter: Counter, place: usize) {
        const COLOURS_OF_TITLE: usize = 32;
        let Some(done) = self.read_quick_save_keys() else { return };
        self.screen.clear_lines(96, 267);
        match counter {
            Counter::Shop => self.draw_shop(),
            Counter::BlackMarket => self.draw_market(),
        }
        self.rebuild_colours();
        self.show_some_colours(COLOURS_OF_TITLE..COLOURS, FULL_BRIGHTNESS);
        (0..PLACES).for_each(|place| self.screen.erase_counter_frame(counter, place));
        self.screen.draw_counter_frame(counter, place);
        match counter {
            Counter::Shop => self.draw_offer(place),
            Counter::BlackMarket => self.draw_market_offer(place),
        }
        self.draw_news();
        self.show_screen();
        let before = self.screen.clone();
        self.show_notice(match done {
            QuickSave::Saved => "Game Saved.",
            QuickSave::Loaded => "Game Loaded.",
            QuickSave::NotFound => "Game not found.",
        });
        self.screen = before;
        self.show_screen();
    }
}
