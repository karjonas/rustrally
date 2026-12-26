//! The choice of a race. Meanwhile other drivers sign up too, until the races are full.

use super::Menus;
use super::colours::{FULL_BRIGHTNESS, PLAYER_TEXTS};
use super::frame::Music;
use super::sounds::*;
use super::text::Font;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::{GRID_PLACES, HARD_RACE, MEDIUM_RACE, RACES};
use crate::texts::translate;

const DISTANCE: i32 = 160; // from one race to the next
const FRAME: (i32, i32, i32, i32) = (22, 118, 148, 132); // of the first one
const LINE_HEIGHT: i32 = 18; // of the lists

fn x_of_race(race: usize, x: i32) -> i32 {
    x + DISTANCE * race as i32
}

//--- Signing up -------------------------------------------------------------

impl Menus {
    /// In the place that is taken last.
    fn write_in_list(&mut self, race: usize, driver: usize) {
        let line = self.game.grids[race].count as i32 - 1;
        let driver = &self.game.drivers[driver];
        let text = format!("{:2}.{}", driver.rank, driver.name());
        self.screen.write(Font::Medium, &text, x_of_race(race, 34), 274 + LINE_HEIGHT * line);
    }

    /// In one of so many frames.
    fn sign_up_somebody(&mut self, one_in: i32) {
        if let Some((race, driver)) = self.game.sign_up_somebody(one_in, &mut || self.computer.random.number()) {
            self.write_in_list(race, driver);
            self.show_screen();
        }
    }

    /// Somebody tries to sign up even if the races are full already, which takes random numbers.
    pub(super) fn fill_races(&mut self) {
        loop {
            self.sign_up_somebody(1);
            if self.game.are_races_full() {
                return;
            }
        }
    }

    pub(super) fn draw_next_races(&mut self) {
        self.game.draw_next_races(&mut || self.computer.random.number());
    }
}

//--- Drawing ----------------------------------------------------------------

impl Menus {
    fn draw_races(&mut self) {
        const PRIZES: [(&str, i32); RACES] = [("$750", 73), ("$3000", 226), ("$12000", 383)];
        self.screen.clear_lines(367, 16);
        self.draw_news();
        for race in 0..RACES {
            let map = self.pictures.circuit_maps.at(self.game.circuits[race]);
            self.screen.draw_solid(map, x_of_race(race, 32), 128);
        }
        for (text, x) in PRIZES {
            self.screen.write(Font::SmallBright, text, x, 224);
        }
        for race in 0..RACES {
            self.screen.draw_box(x_of_race(race, FRAME.0), 256, FRAME.2, 105);
        }
        self.screen.draw(self.pictures.race_selection_title.at(0), 0, 80);
        self.draw_player_panel();
    }

    fn draw_frame_of_race(&mut self) {
        let (x, y, width, height) = FRAME;
        self.screen.draw_frame(x_of_race(self.game.marked_race, x), y, width, height);
    }

    fn open_race_selection(&mut self) {
        self.show_some_colours(PLAYER_TEXTS, FULL_BRIGHTNESS);
        let before = self.screen.clone();
        self.screen.clear_all();
        self.draw_races();
        if self.game.explains.welcome {
            self.draw_welcome();
        } else {
            self.draw_frame_of_race();
        }
        self.wipe_menu(before, Music::Stays);
        self.show_screen();
        if self.game.explains.welcome {
            self.wait_for_popup();
            self.screen.clear_lines(103, 260);
            self.draw_races();
            self.draw_frame_of_race();
            self.show_screen();
        }
    }
}

//--- Choosing ---------------------------------------------------------------

impl Menus {
    fn warn_of_race(&mut self, car: &str) {
        let before = self.screen.clone();
        let lines = [
            "      [Hold on to your reins{, you mad, motorized",
            "   berserker! They would mow you dead out there.",
            &format!("     [Sign up here only when you have a {car}"),
            "      [or something even wilder under your tail.",
        ];
        self.screen.draw_box(33, 182, 580, 145);
        for (line, y) in lines.into_iter().zip((212..).step_by(16)) {
            self.screen.write_marked(line, 60, y);
        }
        self.screen.write(Font::SmallBright, translate("Press any key to continue."), 208, 295);
        self.show_screen();
        self.laugh();
        self.wait_for_key();
        self.screen = before;
        self.show_screen();
    }

    /// Once in a game the player is warned of each of the harder races.
    fn is_warned(&mut self) -> bool {
        let car = self.game.player().car_type;
        let explains = &mut self.game.explains;
        let (warning, best_car, name) = match self.game.marked_race {
            MEDIUM_RACE => (&mut explains.medium_race, 2, "Sentinel"),
            HARD_RACE => (&mut explains.hard_race, 4, "Wraith"),
            _ => return false,
        };
        if car >= best_car || !std::mem::take(warning) {
            return false;
        }
        self.warn_of_race(name);
        true
    }

    fn mark_race(&mut self, race: usize) {
        self.play_click(CLICK_2);
        let (x, y, width, height) = FRAME;
        self.screen.erase_frame(x_of_race(self.game.marked_race, x), y, width, height);
        self.game.marked_race = race;
        self.draw_frame_of_race();
        self.show_screen();
    }

    /// Returns whether the player has signed up.
    fn sign_up(&mut self) -> bool {
        if self.is_warned() {
            return false;
        }
        let race = self.game.marked_race;
        let grid = self.game.grids[race];
        if grid.is_full() {
            self.play_click(WRONG);
            return false;
        }
        self.play_click(BRAKE);
        self.screen.draw(self.pictures.sign_up_line.at(0), x_of_race(race, 27), 280 + LINE_HEIGHT * grid.count as i32);
        self.game.race = Some(race);
        self.game.add_to_grid(race, self.game.player_number);
        self.write_in_list(race, self.game.player_number);
        self.show_screen();
        true
    }

    fn go_to_race(&mut self, race: usize) {
        const OFTEN: i32 = 3;
        const LONGEST_WAIT: i32 = 280;
        loop {
            self.wait_frames(2);
            self.sign_up_somebody(OFTEN);
            if self.game.are_races_full() {
                break;
            }
        }
        self.game.sort_grids();
        if !self.show_offer_before_race(race) {
            for _ in 0..LONGEST_WAIT {
                self.next_frame();
                if self.last_key() != 0 {
                    break;
                }
            }
        }
        self.run_race(race, GRID_PLACES);
    }

    /// The races go on without the player.
    fn miss_races(&mut self) {
        self.screen.draw_box(33, 200, 580, 112);
        self.screen.write(Font::BigSelected, translate("You did not sign up in any race."), 48, 225);
        self.screen.write(Font::SmallBright, translate("Press any key to continue."), 208, 261);
        self.show_screen();
        self.laugh();
        self.wait_for_key();
        self.fade_out_menu_and_music();
        self.show_results(false);
    }

    pub(super) fn select_race(&mut self) {
        const SELDOM: i32 = 75;
        log("screen: race selection");
        self.game.race = None;
        self.draw_next_races();
        self.open_race_selection();
        let mut has_signed_up = false;
        while !has_signed_up && !self.game.are_races_full() {
            self.wait_frames(2);
            self.sign_up_somebody(SELDOM);
            let marked = self.game.marked_race;
            match self.read_key() {
                keys::LEFT if marked > 0 => self.mark_race(marked - 1),
                keys::RIGHT if marked < RACES - 1 => self.mark_race(marked + 1),
                keys::ENTER => has_signed_up = self.sign_up(),
                keys::ESCAPE => self.fill_races(),
                _ => (),
            }
        }
        if has_signed_up {
            self.go_to_race(self.game.marked_race);
        } else {
            self.miss_races();
        }
        self.opens_shop = true;
    }
}
