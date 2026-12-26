//! A new game starts with the license: the name, the face and the colour of the player, and how hard
//! the game is.

use super::Menus;
use super::lists::ListId;
use super::name_entry::{COLOUR_OF_NEW_PLAYER, SLIDER_X, SLIDER_Y};
use super::screen::BOX_COLOUR;
use super::sounds::*;
use super::text::Font;
use crate::computer::keys;
use crate::game::cars::MODELS;
use crate::game::drivers::{HARD, write_name};
use crate::texts::translate;

const X: i32 = 63;
const Y: i32 = 112;
const WIDTH: i32 = 530;
const NAME_X: i32 = 173;
const NAME_Y: i32 = 208;

/// The first letter is a capital one.
fn with_capital(name: &str) -> String {
    let (first, rest) = name.split_at(name.len().min(1));
    first.to_ascii_uppercase() + &rest.to_ascii_lowercase()
}

impl Menus {
    fn draw_license(&mut self, face: usize, colour: i32) {
        self.screen.draw(self.pictures.license.at(0), X, Y);
        self.screen.draw_solid(self.pictures.license_photo.at(0), 88, 172);
        self.draw_license_face(face);
        self.screen.draw_solid(self.pictures.empty_car_place.at(0), 479, 176);
        self.screen.draw_solid(self.pictures.car_names.at(0), 479, 176);
        self.screen.write_price(MODELS[0].cost, 479, 258);
        self.show_next_license_car();
        self.screen.draw_colour_slider(colour, SLIDER_X, SLIDER_Y);
    }

    //--- The difficulty -----------------------------------------------------

    fn draw_difficulties(&mut self, selected: i32) {
        for (text, number) in ["speed makes me dizzy", "i live to ride", "petrol in my veins"].into_iter().zip(0..) {
            let font = if number == selected { Font::BigSelected } else { Font::Big };
            self.screen.write(font, translate(text), 139, 216 + 28 * number);
        }
    }

    /// With the space bar the voice of a difficulty is heard, and it stays chosen. Returns `false` if
    /// the player goes back.
    fn choose_difficulty(&mut self) -> bool {
        let mut selected = self.config.difficulty;
        self.screen.clear_lines(84, 283);
        self.draw_lower_list(ListId::Main);
        self.screen.draw_box(93, 142, 440, 186);
        self.screen.write(Font::BigSelected, translate("Select difficulty:"), 173, 160);
        self.turn_cursor(115, 221 + 28 * selected);
        self.draw_difficulties(selected);
        self.show_screen();
        loop {
            let key = self.read_key();
            self.wait_frames(2);
            self.turn_cursor(115, 221 + 28 * selected);
            let other = match key {
                keys::UP => (selected - 1).max(0),
                keys::DOWN => (selected + 1).min(HARD),
                _ => selected,
            };
            if other != selected {
                selected = other;
                self.screen.fill(115, 216, 355, 84, BOX_COLOUR);
                self.draw_difficulties(selected);
                self.show_area(115, 216, 400, 84);
                self.play_click(CLICK_2);
            }
            match key {
                keys::ENTER | keys::SPACE => {
                    self.config.difficulty = selected;
                    self.say(DIFFICULTY + selected);
                    if key == keys::ENTER {
                        return true;
                    }
                }
                keys::ESCAPE => {
                    self.play_click(CLICK_2);
                    return false;
                }
                _ => (),
            }
        }
    }

    //--- Filling it in ------------------------------------------------------

    /// Returns `false` if the player goes back.
    fn ask_for_weapons(&mut self) -> bool {
        let player = *self.game.player();
        self.draw_license(player.face as usize, player.colour);
        self.screen.write(Font::BigSelected, &player.name(), NAME_X, NAME_Y);
        self.screen.dim(X, Y, WIDTH, 178); // what cannot be changed any more
        self.game.uses_weapons = true;
        let answer = self.ask_yes_or_no((193, 323), true, true);
        self.game.uses_weapons = answer.unwrap_or(false);
        if answer.is_none() {
            self.play_click(CLICK_2);
        }
        answer.is_some()
    }

    fn fill_in_license(&mut self) -> bool {
        const DUKE: i32 = 2;
        const NAME_LENGTH: usize = 10;
        const NAME_WIDTH: i32 = 300;
        let old_name = self.game.player().name;
        self.game.player_mut().name[0] = 0;
        let Some(name) = self.enter_name_of_player(NAME_LENGTH, NAME_WIDTH, NAME_X, NAME_Y) else {
            self.play_click(CLICK_2);
            self.game.player_mut().name = old_name;
            return false;
        };
        write_name(&mut self.game.player_mut().name, &name);
        self.play_click(CLICK_4);
        if self.game.player().face == DUKE {
            self.say(super::sounds::DUKE);
        }
        let is_filled_in = self.ask_for_weapons() && self.choose_difficulty();
        write_name(&mut self.game.player_mut().name, &with_capital(&name));
        self.show_colour_of_car(self.game.player().colour as usize);
        is_filled_in
    }

    /// Returns `false` if the player goes back.
    pub(super) fn show_license(&mut self) -> bool {
        self.films.reset();
        self.game.player_mut().colour = 0;
        self.draw_news();
        self.show_colour_of_car(COLOUR_OF_NEW_PLAYER as usize);
        self.draw_license(0, COLOUR_OF_NEW_PLAYER);
        self.screen.write(Font::Big, translate("yes"), 223, 316);
        self.screen.write(Font::Big, translate("no"), 393, 316);
        self.screen.dim(X, 291, WIDTH, 69); // the question about the weapons comes later
        self.show_screen();
        self.forget_keys();
        let is_filled_in = self.fill_in_license();
        self.screen.draw_news(&self.news);
        self.show_screen();
        self.films.reset();
        is_filled_in
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_start_with_a_capital() {
        assert_eq!(["", "x", "jOE 2", "1ab"].map(with_capital), ["", "X", "Joe 2", "1ab"]);
    }
}
