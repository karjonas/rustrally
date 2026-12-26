//! The main menu and the one of the game: from the start of the program to its end.

use super::Menus;
use super::colours::FULL_BRIGHTNESS;
use super::frame::{Music, falling, is_odd, rising};
use super::lists::{ListId, game_menu, main_menu};
use super::sounds::FULL_VOLUME;
use super::text::Font;
use crate::animations;
use crate::computer::Mode;
use crate::game::config::{Configuration, FILE};
use crate::random::Random;
use crate::texts::translate;

//--- Fades ------------------------------------------------------------------

impl Menus {
    fn fade_with_cursor(&mut self, list: ListId, has_logo: bool, brightness: i32) {
        self.wait_for_step();
        if is_odd(brightness) {
            self.turn_cursor_of(list);
        }
        if has_logo {
            self.show_colours(brightness);
        } else {
            self.show_colours_without_logo(brightness);
        }
    }

    /// Without the logo, that one stays as it is.
    pub(super) fn fade_in_with_cursor(&mut self, list: ListId, has_logo: bool) {
        rising().for_each(|brightness| self.fade_with_cursor(list, has_logo, brightness));
    }

    pub(super) fn fade_out_with_cursor(&mut self, list: ListId, has_logo: bool) {
        falling().for_each(|brightness| self.fade_with_cursor(list, has_logo, brightness));
    }
}

//--- The game ---------------------------------------------------------------

impl Menus {
    /// New drivers. The name, the face and the colour of the player stay.
    fn start_drivers(&mut self) {
        self.game.start(&mut || self.computer.random.number());
        self.rebuild_colours();
        self.reset_shop();
    }

    /// Returns `false` if the player goes back.
    fn start_new_game(&mut self) -> bool {
        self.draw_lower_list(ListId::Game);
        if !self.show_license() {
            return false;
        }
        self.game.explains.set_all(true);
        self.start_drivers();
        self.show_colours(FULL_BRIGHTNESS);
        self.set_game_running(true);
        self.game.explains.race = true;
        true
    }

    pub(super) fn end_game(&mut self) {
        self.set_game_running(false);
        self.game.explains.set_all(false);
        self.start_drivers();
        self.game.explains.race = true;
    }

    fn ask_to_end_game(&mut self) {
        self.draw_lower_list(ListId::Game);
        self.screen.draw_box(170, 220, 300, 80);
        self.screen.write(Font::SmallBright, "End current game?", 232, 228);
        if self.ask_yes_or_no((180, 258), true, true) == Some(true) {
            self.end_game();
            self.show_colours(FULL_BRIGHTNESS);
        }
    }

    fn show_statistics(&mut self) {
        self.rebuild_colours();
        self.fade_out_with_cursor(ListId::Game, false);
        self.forget_keys();
        self.show_ranking();
        self.screen.clear_all();
        self.draw_lower_list(ListId::Main);
        self.draw_list(ListId::Game);
        self.draw_news();
        self.show_screen();
        self.rebuild_colours();
        self.fade_in_with_cursor(ListId::Game, false);
        self.forget_keys();
    }

    fn run_game_menu(&mut self) {
        let mut comes_from_shop = false;
        loop {
            let before = comes_from_shop.then(|| self.screen.clone());
            if comes_from_shop {
                self.screen.clear_all();
                self.draw_news();
            }
            if self.is_game_won {
                return;
            }
            self.screen.clear_lines(92, 275);
            self.draw_lower_list(ListId::Main);
            self.draw_list(ListId::Game);
            if let Some(before) = before {
                self.wipe_menu(before, Music::Stays);
            }
            self.show_screen();
            let mut starts_shop = false;
            match self.choose_option(ListId::Game) {
                Some(game_menu::START) => starts_shop = self.is_game_running || self.start_new_game(),
                Some(game_menu::END) => self.ask_to_end_game(),
                Some(game_menu::STATISTICS) => self.show_statistics(),
                Some(game_menu::LOAD) => starts_shop = self.load_game(),
                Some(game_menu::SAVE) => self.ask_to_save_game(),
                Some(_) => {
                    self.list(ListId::Game).select_first();
                    return;
                }
                None => return,
            }
            if starts_shop {
                self.run_shop();
            }
            comes_from_shop = starts_shop;
        }
    }
}

//--- Start and end ----------------------------------------------------------

impl Menus {
    pub(super) fn save_configuration(&mut self) {
        let file = self.config.write(self.computer.random.number());
        self.computer.system.save_file(FILE, &file);
    }

    fn load_configuration(&mut self) {
        let file = self.computer.system.load_file(FILE);
        let config = file.and_then(|file| Configuration::read(&file));
        self.config = config.unwrap_or_default();
        if config.is_none() {
            self.save_configuration();
        }
        self.computer.set_gamepad(self.config.uses_gamepad, true);
    }

    fn open(&mut self) {
        const SONG_POSITION: i32 = 0x2D;
        self.start_drivers();
        self.load_configuration();
        self.config.times_played += 1;
        self.save_configuration();
        self.report();
        animations::show_intro(&mut self.computer);
        self.computer.load_sounds("MEN-MUS.CMF", "MEN-SAM.CMF");
        self.computer.set_song_volume(self.config.music_volume);
        self.computer.set_effects_volume(self.config.effects_volume);
        self.computer.set_song_position(SONG_POSITION);
        self.computer.play_song();
        if self.config.uses_gamepad > 0 {
            self.read_gamepad();
        }
        let time = self.milliseconds();
        self.computer.random = Random::new(time);
        self.computer.show_mode(Mode::Menus);
        self.restart_clock();
        self.show_start();
        self.reset_menus();
        self.fade_out_quickly();
        self.screen.clear_all();
        self.start_news();
        self.draw_news();
    }

    fn close(&mut self) {
        self.show_end();
        self.save_configuration();
        self.computer.stop_song();
        self.computer.free_sounds();
    }

    fn is_exit_wanted(&mut self) -> bool {
        self.draw_lower_list(ListId::Main);
        self.screen.draw_box(170, 200, 300, 80);
        self.screen.write(Font::SmallBright, translate("Are you sure?"), 253, 208);
        self.ask_yes_or_no((180, 238), true, false) == Some(true)
    }

    /// With a wipe and the song that was there before.
    fn come_back_from_hall_of_fame(&mut self, before: super::screen::Screen) {
        self.wipe_menu(before, Music::FadesOut);
        self.computer.stop_song();
        self.computer.play_song();
        self.computer.set_song_position(self.shop_song_position);
        self.computer.set_volume(FULL_VOLUME);
    }

    /// The whole game, until the player leaves it.
    pub fn run(&mut self) {
        self.open();
        let mut is_first_time = true;
        let mut before_menu = None; // what the hall of fame has left
        loop {
            self.screen.clear_lines(84, 283);
            self.draw_list(ListId::Main);
            // The first time, and after the end of a game
            if std::mem::take(&mut is_first_time) || std::mem::take(&mut self.is_game_won) {
                self.show_screen();
                self.rebuild_colours();
                self.fade_in_with_cursor(ListId::Main, true);
            }
            if let Some(before) = before_menu.take() {
                self.come_back_from_hall_of_fame(before);
            }
            self.show_screen();
            match self.choose_option(ListId::Main) {
                Some(main_menu::RACING) => self.run_game_menu(),
                Some(main_menu::SETTINGS) => self.show_settings(),
                Some(main_menu::HALL_OF_FAME) => {
                    self.show_hall_of_fame();
                    before_menu = Some(self.screen.clone());
                }
                Some(main_menu::CREDITS) => self.show_credits(),
                _ => {
                    if self.is_exit_wanted() {
                        break;
                    }
                }
            }
        }
        self.close();
    }
}
