//! What the races brought: the points of all three, the ranking and the statistics of the player.

use super::Menus;
use super::colours::{COLOURS_OF_LOGO, FULL_BRIGHTNESS};
use super::frame::{falling, rising};
use super::sounds::{CLICK_4, VOLUME_OF_BRIGHTNESS};
use super::text::Font;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::circuits::NAMES;
use crate::game::drivers::DRIVERS;
use crate::game::{ARENA, EASY_RACE, GRID_PLACES, HARD_RACE, MEDIUM_RACE, RACES};
use crate::race::laps::LapTime;
use crate::texts::translate;

const PANEL_X: i32 = 354;
const PANEL_Y: i32 = 84;
const HINT_Y: i32 = 452;
const HINT: &str = "Press any key to continue...";

fn y_of_rank(place: usize) -> i32 {
    87 + 19 * place as i32
}

//--- The list of drivers ----------------------------------------------------

impl Menus {
    fn draw_driver_list(&mut self) {
        for place in 0..DRIVERS {
            let (driver, y) = (self.game.drivers[place], y_of_rank(place));
            let kind = (place == self.game.player_number) as usize;
            let screen = &mut self.screen;
            screen.draw(self.pictures.rank_box[kind].at(0), 29, y);
            screen.draw(self.pictures.name_box[kind].at(0), 61, y);
            screen.draw(self.pictures.points_box[kind].at(0), 163, y);
            screen.write_left_of(Font::Medium, &format!("{}.", driver.rank), 62, y + 3);
            screen.write(Font::Medium, &driver.name(), 66, y + 2);
            screen.write_left_of(Font::Medium, &driver.points.to_string(), 200, y + 2);
        }
    }

    fn draw_empty_panel(&mut self) {
        self.screen.clear_all();
        self.screen.draw(self.pictures.results_border.at(0), 300, PANEL_Y);
        self.screen.draw(self.pictures.results_panel.at(0), PANEL_X, PANEL_Y);
    }

    //--- The line at the bottom of the panel --------------------------------

    fn draw_hint(&mut self, font: Font) {
        self.screen.write(font, translate(HINT), 366, HINT_Y);
    }

    /// Returns the key.
    fn wait_at_results(&mut self) -> usize {
        const BLINK_FRAMES: i32 = 30;
        loop {
            self.next_frame();
            self.hint_frame += 1; // it goes on from one screen to the next
            if self.hint_frame % BLINK_FRAMES == 0 {
                let is_first = self.hint_frame == BLINK_FRAMES;
                self.draw_hint(if is_first { Font::Small } else { Font::SmallBright });
                self.show_area(PANEL_X, HINT_Y, 270, 16);
                self.hint_frame %= 2 * BLINK_FRAMES;
            }
            let key = self.last_key();
            if key != 0 {
                return key;
            }
        }
    }
}

//--- The races --------------------------------------------------------------

impl Menus {
    fn draw_places(&mut self, order: &[usize; GRID_PLACES]) {
        const COLOURS_OF_PLACES: [usize; GRID_PLACES] = [64, 80, 224, 240];
        let y = |place: usize| 114 + 85 * place as i32;
        for place in 0..GRID_PLACES {
            self.screen.draw(self.pictures.place_box.at(0), 389, y(place));
            let x = if place == 0 { 401 } else { 396 };
            self.screen.write(Font::BigSelected, &(place + 1).to_string(), x, y(place) + 7);
        }
        for (place, driver) in order.iter().enumerate() {
            let (driver, y) = (self.game.drivers[*driver], y(place));
            let screen = &mut self.screen;
            screen.write_left_of(Font::Medium, &format!("{}.", driver.rank), 420, y + 52);
            screen.write(Font::Medium, &driver.name(), 495, y + 57);
            screen.draw_solid(self.pictures.faces[driver.face as usize].at(0), 422, y + 3);
            screen.draw_solid(self.pictures.cars_of_places.at(place + GRID_PLACES * driver.car()), 490, y);
        }
        self.rebuild_colours();
        for (driver, first) in order.iter().zip(COLOURS_OF_PLACES) {
            let is_player = *driver == self.game.player_number;
            let colours = if is_player { &self.pictures.player_colours } else { &self.pictures.car_colours };
            self.colours.set_car(first, colours[self.game.drivers[*driver].colour as usize]);
        }
    }

    /// When they are skipped, nothing is drawn.
    fn count_race(&mut self, race: usize, is_skipped: bool) {
        const TITLES: [&str; RACES] = ["Easy Race Results", "Medium Race Results", "Hard Race Results"];
        let order = self.game.order_of_race(race, &self.participants);
        if !is_skipped {
            self.draw_places(&order);
            self.screen.draw(self.pictures.race_titles[race].at(0), PANEL_X, PANEL_Y);
            self.screen.write(Font::SmallBright, translate(TITLES[race]), 400, 86);
        }
        let given = self.game.give_points(race, &order, is_skipped);
        for (driver, points) in given.into_iter().filter(|_| !is_skipped) {
            let y = y_of_rank(driver);
            self.screen.draw(self.pictures.points_of_races[race].at(0), 217, y);
            self.screen.write(Font::Medium, &format!("+{points}"), 230, y + 2);
        }
    }

    fn show_races(&mut self) {
        self.draw_empty_panel();
        self.draw_driver_list();
        self.count_race(EASY_RACE, false);
        self.draw_hint(Font::SmallBright);
        self.show_screen();
        for brightness in rising() {
            if self.restarts_shop_song {
                self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            }
            self.wait_for_step();
            self.show_colours(brightness);
        }
        self.restarts_shop_song = false;
        let mut is_skipped = self.wait_at_results() == keys::ESCAPE;
        for race in [MEDIUM_RACE, HARD_RACE] {
            self.count_race(race, is_skipped);
            if !is_skipped {
                self.show_colours(FULL_BRIGHTNESS);
                self.show_screen();
                is_skipped = self.wait_at_results() == keys::ESCAPE;
            }
        }
    }
}

//--- Statistics -------------------------------------------------------------

fn text_of_time(LapTime { minutes, seconds, hundredths }: LapTime) -> String {
    format!(": {minutes:02}:{seconds:02}.{hundredths:02}")
}

impl Menus {
    fn draw_lines_of_statistics(&mut self, y: i32, lines: &[(&str, String)]) {
        for ((name, value), y) in lines.iter().zip((y..).step_by(23)) {
            self.screen.write(Font::SmallBright, name, 360, y);
            self.screen.write(Font::SmallBright, value, 526, y);
        }
    }

    fn draw_statistics_of_race(&mut self, race: usize) {
        self.game.update_record(&mut self.config);
        let circuit = self.game.circuits[race];
        let name = match race {
            ARENA => "The Arena:".into(),
            _ => format!("{} {} race:", NAMES[circuit], ["easy", "medium", "hard"][race]),
        };
        self.screen.write(Font::SmallBright, &name, 360, 247);
        let last = self.game.last_race;
        let record = self.config.record(circuit, self.game.player().car()).time();
        self.draw_lines_of_statistics(
            270,
            &[
                ("Placing", format!(": {}.", last.place)),
                ("Race income", format!(": ${}", last.prize)),
                ("Bonus income", format!(": ${}", last.bags)),
                ("Total race income", format!(": ${}", last.prize + last.bags)),
                ("Number of laps", format!(": {}", last.laps)),
                ("Race time", text_of_time(last.total)),
                ("Best lap", text_of_time(last.best_lap)),
                ("Best lap ever", text_of_time(record)),
            ],
        );
    }

    /// The last race is only seen once.
    fn draw_statistics(&mut self) {
        self.draw_empty_panel();
        let player = *self.game.player();
        self.screen.write(Font::SmallBright, "Your Statistics:", 416, 86);
        self.draw_lines_of_statistics(
            115,
            &[
                ("Position", format!(":  {}.", player.rank)),
                ("Races won", format!(":  {}", player.races_won)),
                ("Total races", format!(":  {}", player.total_races)),
                ("Total income", format!(":  ${}", player.total_income)),
                ("Total money", format!(":  ${}", player.money)),
            ],
        );
        if self.game.last_race.place > 0 {
            self.draw_statistics_of_race(self.game.race.unwrap_or(EASY_RACE));
        }
        self.game.last_race.place = 0;
        self.draw_driver_list();
    }
}

//--- The screens ------------------------------------------------------------

impl Menus {
    /// With more points than anybody else can have, the Adversary gets interested.
    fn has_just_passed_all(&mut self) -> bool {
        let has_more_points = self.game.has_more_points_than_all();
        let had_more_points = std::mem::replace(&mut self.game.had_more_points, has_more_points);
        has_more_points && !had_more_points
    }

    /// The black market appears with a wipe, and the shop with its logo already there.
    fn leave_results(&mut self, is_faded_out: bool, is_market_open: bool) {
        self.rebuild_colours();
        for brightness in falling() {
            self.wait_for_step();
            if is_faded_out {
                self.show_colours(brightness);
            } else if !is_market_open {
                self.show_colours_without_logo(brightness);
            }
        }
    }

    pub(super) fn show_results(&mut self, has_player_raced: bool) {
        log("screen: race results");
        self.show_races();
        self.game.rank_drivers();
        let (player, last) = (self.game.player(), self.game.last_race);
        log(&format!(
            "ranking: player={} rank={} points={} won={} races={} income={}+{}",
            self.game.player_number, player.rank, player.points, player.races_won, player.total_races, last.prize, last.bags
        ));
        self.draw_statistics();
        let mut has_passed_all = false;
        if has_player_raced {
            has_passed_all = self.has_just_passed_all();
            self.reset_menus();
            self.play_click(CLICK_4);
        }
        self.draw_hint(Font::SmallBright);
        self.show_screen();
        self.wait_at_results();
        let is_market_open = self.game.uses_weapons && !self.game.explains.welcome && self.was_shop_open;
        self.leave_results(has_passed_all, is_market_open);
        if has_passed_all {
            if is_market_open {
                let feats = &mut self.game.feats;
                (feats.has_wrecked_all, feats.has_no_scratch, feats.consecutive_wins) = (false, false, 0);
            }
            self.show_congratulations();
            self.show_some_colours(COLOURS_OF_LOGO, FULL_BRIGHTNESS);
        }
        self.forget_keys();
    }

    pub(super) fn show_ranking(&mut self) {
        log("screen: ranking");
        self.draw_statistics();
        self.draw_hint(Font::SmallBright);
        self.show_screen();
        self.rebuild_colours();
        for brightness in rising() {
            self.wait_for_step();
            self.show_colours_without_logo(brightness);
        }
        self.wait_at_results();
        self.rebuild_colours();
        for brightness in falling() {
            self.wait_for_step();
            self.show_colours_without_logo(brightness);
        }
        // The original stays dark for as long as another fade.
        falling().for_each(|_| self.wait_for_step());
        self.forget_keys();
    }
}
