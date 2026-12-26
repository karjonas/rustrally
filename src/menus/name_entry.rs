//! Typing a name: that of a saved game, or the one in the license, where the arrows choose the face
//! and the colour of the player too.

use super::Menus;
use super::colour_slider::next_colour;
use super::films::Film;
use super::screen::BOX_COLOUR;
use super::sounds::CLICK_2;
use super::text::Font;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::drivers::DRIVERS;

pub const COLOUR_OF_NEW_PLAYER: i32 = 128;
pub const SLIDER_X: i32 = 164;
pub const SLIDER_Y: i32 = 251;

const LETTER_SIZE: i32 = 32;

pub struct NameEntry {
    text: String, // only ASCII
    max_length: usize,
    max_width: i32,
    x: i32,
    y: i32,
    is_license: bool,
}

impl NameEntry {
    /// Where the next letter comes.
    fn end(&self) -> i32 {
        self.x + Font::Big.width(&self.text)
    }
}

fn letter_of_key(key: usize) -> Option<char> {
    // The letters of the keys from the given one on
    const ROWS: [(usize, &str); 5] =
        [(2, "1234567890-="), (16, "qwertyuiop"), (30, "asdfghjkl"), (44, "zxcvbnm,./"), (keys::SPACE, " ")];
    let (first, letters) = ROWS.iter().rfind(|(first, _)| *first <= key)?;
    letters.chars().nth(key - first)
}

impl Menus {
    //--- The license --------------------------------------------------------

    pub(super) fn draw_license_face(&mut self, face: usize) {
        self.screen.draw_solid(self.pictures.faces[face].at(0), 90, 191);
    }

    pub(super) fn show_next_license_car(&mut self) {
        self.show_next_picture(Film::Car, 0, 479, 192);
    }

    fn show_face_arrow(&mut self, is_down: bool, is_pressed: bool) {
        let y = if is_down { 258 } else { 172 };
        let picture = self.pictures.face_arrows.at(is_down as usize + 2 * is_pressed as usize);
        self.screen.draw_solid(picture, 88, y);
        self.show_area(88, y, 68, 16);
    }

    fn change_face(&mut self, entry: &NameEntry, face: usize, is_down: bool) -> usize {
        const FRAMES: i32 = 5;
        let face = (face + if is_down { 1 } else { DRIVERS - 1 }) % DRIVERS;
        self.play_click(CLICK_2);
        self.draw_license_face(face);
        self.show_area(90, 191, 64, 64);
        for is_pressed in [true, false] {
            (0..FRAMES).for_each(|_| self.next_entry_frame(entry));
            self.show_face_arrow(is_down, is_pressed);
        }
        self.game.player_mut().face = face as i32;
        face
    }

    fn change_colour(&mut self, colour: i32, key: usize) -> i32 {
        let colour = next_colour(colour, key);
        self.show_colour_of_car(colour as usize);
        self.screen.redraw_colour_slider(colour, SLIDER_X, SLIDER_Y);
        self.show_colour_knob(colour, SLIDER_X, SLIDER_Y);
        colour
    }

    //--- The name -----------------------------------------------------------

    /// The text cursor blinks, and the car of the license turns every second time.
    fn next_entry_frame(&mut self, entry: &NameEntry) {
        const CURSOR: &str = "\u{7F}";
        const CURSOR_FRAMES: usize = 21;
        const SEEN_FRAMES: usize = 10;
        let x = entry.end();
        self.next_frame();
        if self.text_cursor_frame < SEEN_FRAMES {
            self.screen.write(Font::Big, CURSOR, x, entry.y);
        } else {
            self.screen.fill(x, entry.y + 2, 20, 30, BOX_COLOUR);
        }
        self.text_cursor_frame = (self.text_cursor_frame + 1) % CURSOR_FRAMES;
        self.show_area(x, entry.y, 20, LETTER_SIZE);
        if !self.is_license_car_waiting && entry.is_license {
            self.show_next_license_car();
        }
        self.is_license_car_waiting ^= true;
    }

    fn add_letter(&mut self, entry: &mut NameEntry, letter: char) {
        let x = entry.end();
        let text = letter.to_string();
        if entry.text.len() >= entry.max_length || x - entry.x + Font::Big.width(&text) > entry.max_width {
            return;
        }
        self.screen.fill(x, entry.y, LETTER_SIZE, LETTER_SIZE, BOX_COLOUR);
        self.screen.write(Font::Big, &text, x, entry.y);
        self.show_area(x, entry.y, LETTER_SIZE, LETTER_SIZE);
        entry.text.push(letter);
    }

    /// Erases the cursor behind the letter too.
    fn remove_letter(&mut self, entry: &mut NameEntry) {
        let end = entry.end();
        if entry.text.pop().is_some() {
            let (x, width) = (entry.end(), end - entry.end() + LETTER_SIZE);
            self.screen.fill(x, entry.y, width, LETTER_SIZE, BOX_COLOUR);
            self.show_area(x, entry.y, width, LETTER_SIZE);
        }
    }

    /// `None` if it was left with escape.
    fn enter(&mut self, mut entry: NameEntry) -> Option<String> {
        let (mut face, mut colour) = (0, COLOUR_OF_NEW_PLAYER);
        self.screen.write(Font::Big, &entry.text, entry.x, entry.y);
        self.show_area(entry.x, entry.y, entry.end() - entry.x, LETTER_SIZE);
        loop {
            if entry.is_license {
                self.show_colour_of_car(colour as usize);
            }
            self.next_entry_frame(&entry);
            match self.read_key() {
                key @ (keys::UP | keys::DOWN) if entry.is_license => {
                    face = self.change_face(&entry, face, key == keys::DOWN);
                }
                key @ (keys::LEFT | keys::RIGHT) if entry.is_license => colour = self.change_colour(colour, key),
                keys::BACKSPACE => self.remove_letter(&mut entry),
                keys::ESCAPE => {
                    log(&format!("name entry left: length={}", entry.text.len()));
                    return None;
                }
                keys::ENTER => {
                    if entry.is_license {
                        let player = self.game.player_mut();
                        (player.face, player.colour) = (face as i32, colour);
                    }
                    if !entry.text.is_empty() {
                        log(&format!("name entered: length={}", entry.text.len()));
                        return Some(entry.text);
                    }
                }
                key => {
                    if let Some(letter) = letter_of_key(key) {
                        self.add_letter(&mut entry, letter);
                    }
                }
            }
        }
    }

    /// Starts with the old name. The new one is at most `max_width` points wide, in big letters.
    pub(super) fn enter_name(&mut self, old: &str, max_length: usize, max_width: i32, x: i32, y: i32) -> Option<String> {
        self.enter(NameEntry { text: old.into(), max_length, max_width, x, y, is_license: false })
    }

    pub(super) fn enter_name_of_player(&mut self, max_length: usize, max_width: i32, x: i32, y: i32) -> Option<String> {
        self.enter(NameEntry { text: String::new(), max_length, max_width, x, y, is_license: true })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_letters() {
        let letters = [2, 13, 14, 16, 25, 26, 44, 53, 54, 57, 58, 0, 1].map(letter_of_key);
        let expected =
            [Some('1'), Some('='), None, Some('q'), Some('p'), None, Some('z'), Some('/'), None, Some(' '), None, None, None];
        assert_eq!(letters, expected);
    }
}
