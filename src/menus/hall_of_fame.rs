//! The best drivers and the records of the circuits.

use super::Menus;
use super::frame::Music;
use super::sounds::{CLICK_3, FULL_VOLUME};
use super::text::Font;
use crate::computer::keys;
use crate::game::cars::{CAR_TYPES, MODELS};
use crate::game::circuits::{CIRCUITS, NAMES, ORDER};
use crate::game::drivers::{name_of_difficulty, read_name};

const LINE_HEIGHT: i32 = 22;
const MAP_LINES: usize = 98; // of the 112 that a map has

impl Menus {
    //--- The best drivers ---------------------------------------------------

    fn draw_winners(&mut self) {
        for (winner, place) in self.config.hall_of_fame.iter().zip(0..) {
            let y = 144 + LINE_HEIGHT * place;
            let screen = &mut self.screen;
            screen.write(Font::Medium, &format!("{}.", place + 1), if place < 9 { 36 } else { 28 }, y);
            screen.write(Font::Medium, &read_name(&winner.name), 137, y);
            let x = match winner.races {
                ..10 => 344,
                10..100 => 336,
                _ => 328,
            };
            screen.write(Font::Medium, &winner.races.to_string(), x, y);
            screen.write(Font::Medium, name_of_difficulty(winner.difficulty), 429, y);
        }
    }

    fn wait_at_hall_of_fame(&mut self) {
        self.forget_keys();
        self.wait_for_key();
        self.forget_keys();
    }

    //--- The records of the circuits ----------------------------------------

    fn draw_records(&mut self, circuit: usize) {
        let screen = &mut self.screen;
        screen.clear(225, 133, 381, 29);
        screen.clear(224, 206, 368, 130);
        screen.draw(self.pictures.records_bar.at(0), 0, 132);
        screen.write_centred(Font::BigSelected, NAMES[circuit], 413, 136);
        for (car, y) in (0..CAR_TYPES).rev().zip((208..).step_by(LINE_HEIGHT as usize)) {
            let record = self.config.record(circuit, car);
            screen.write(Font::Medium, MODELS[car].name, 228, y);
            screen.write(Font::Medium, &record.name(), 360, y);
            let time = format!("{:02}:{:02}.{:02}", record.minutes, record.seconds, record.hundredths);
            screen.write(Font::Medium, &time, 514, y);
        }
    }

    fn draw_circuit_arrow(&mut self, is_right: bool, is_pressed: bool) {
        let picture = self.pictures.circuit_arrows.at(is_right as usize + 2 * is_pressed as usize);
        self.screen.draw_solid(picture, if is_right { 168 } else { 24 }, 228);
    }

    fn draw_circuit_records(&mut self, circuit: usize) {
        self.screen.draw_solid(self.pictures.circuit_maps.at(circuit).lines(0, MAP_LINES), 40, 214);
        self.draw_records(circuit);
    }

    fn browse_records(&mut self) {
        let mut place = 0;
        loop {
            self.next_frame();
            let is_right = match self.read_key() {
                keys::LEFT => false,
                keys::RIGHT => true,
                keys::ESCAPE | keys::ENTER => return,
                _ => continue,
            };
            place = (place + if is_right { 1 } else { CIRCUITS - 1 }) % CIRCUITS;
            self.play_click(CLICK_3);
            self.draw_circuit_arrow(is_right, true);
            self.draw_circuit_records(ORDER[place]);
            self.show_screen();
            self.wait_frames(8);
            self.draw_circuit_arrow(is_right, false);
            self.show_screen();
        }
    }

    //--- The screens --------------------------------------------------------

    /// The main menu has to come back with a wipe and its song.
    pub(super) fn show_hall_of_fame(&mut self) {
        const SONG_POSITION: i32 = 0x51;
        let before = self.screen.clone();
        self.screen.clear_lines(105, 262);
        self.screen.draw(self.pictures.hall_of_fame_title.at(0), 0, 84);
        self.draw_winners();
        self.wipe_menu(before, Music::FadesOut);
        self.shop_song_position = self.computer.song_position();
        self.computer.set_song_position(SONG_POSITION);
        self.computer.set_volume(FULL_VOLUME);
        self.wait_at_hall_of_fame();

        let before = self.screen.clone();
        self.screen.clear_lines(84, 283);
        self.screen.draw(self.pictures.records_title.at(0), 0, 92);
        self.draw_circuit_records(ORDER[0]);
        self.draw_circuit_arrow(false, false);
        self.draw_circuit_arrow(true, false);
        self.screen.draw_frame(15, 204, 178, 117);
        self.wipe_menu(before, Music::Stays);
        self.browse_records();
    }

    /// For who has beaten the Adversary.
    pub(super) fn show_hall_of_fame_of_winner(&mut self) {
        self.screen.clear_all();
        self.news.add_story(&[
            "Ah, fortune and glory! You are special, True Tom tells no lies.",
            "Sweet driver, it's been a long and winding road, but now you have",
            "finally arrived. The Adversary's evil reign is over. The demon-",
            "king is dead, long live the king of Death Rally!",
        ]);
        self.draw_news();
        self.screen.draw(self.pictures.hall_of_fame_title.at(0), 0, 84);
        if let Some(place) = self.game.enter_hall_of_fame(&mut self.config) {
            self.screen.draw_low_frame(17, 138 + LINE_HEIGHT * place as i32, 603, 24);
            self.save_configuration();
        }
        self.draw_winners();
        self.show_screen();
        self.rebuild_colours();
        self.fade_in_quickly();
        self.wait_at_hall_of_fame();
    }
}
