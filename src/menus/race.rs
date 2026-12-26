//! Before and after a race: its preview, what the cars start with, and the challenge of the Adversary.

use super::Menus;
use super::colours::{FULL_BRIGHTNESS, PLAYER_TEXTS};
use super::frame::{Music, falling};
use super::pictures::{ARCHIVE, Colour, Sheet};
use super::sounds::*;
use super::text::Font;
use crate::computer::{Mode, keys};
use crate::diagnostics::log;
use crate::files::Files;
use crate::game::circuits::{CIRCUITS, ONE_WAY_CIRCUITS};
use crate::game::drivers::{Driver, write_name};
use crate::game::results::prize;
use crate::game::{ARENA, GRID_PLACES, Goods, HARD_RACE, MOST_MINES};
use crate::race::car::{DUKE_CAR, Participant};
use crate::race::sounds::Sound;
use crate::race_loop::{self, RaceSetup};
use crate::texts::{is_switched_on, mod_number, mod_text, translate};

const CARS_IN_ARENA: usize = 2;
const PLACE_IN_ARENA: usize = 1; // of the player; the car of the Adversary is the first one

//--- The preview ------------------------------------------------------------

/// Where the four drivers are shown.
const SLOTS: [(i32, i32); GRID_PLACES] = [(24, 129), (136, 168), (24, 226), (136, 265)];

impl Menus {
    fn draw_driver(&mut self, slot: usize, name: &str, face: &Sheet) {
        let (x, y) = SLOTS[slot];
        self.screen.write(Font::Medium, name, x, y + 72);
        self.screen.draw_solid(face.at(0), x + 29, y);
    }

    /// With the rank beside the face.
    fn draw_ranked_driver(&mut self, slot: usize, driver: usize) {
        let (x, y) = SLOTS[slot];
        let driver = self.game.drivers[driver];
        self.screen.write_left_of(Font::Medium, &format!("{}.", driver.rank), x + 27, y + 48);
        self.draw_driver(slot, &driver.name(), &self.pictures.faces[driver.face as usize]);
    }

    fn draw_circuit(&mut self, race: usize) {
        const WIDTH: usize = 360;
        const HEIGHT: usize = 274;
        let number = if race == ARENA { CIRCUITS } else { self.game.circuits[race] } + 1;
        let circuit = self.computer.picture(ARCHIVE, &format!("TSHAPE{number:02}.bpk"), WIDTH * HEIGHT);
        self.screen.draw(Sheet::new(circuit, WIDTH, HEIGHT).at(0), 264, 100);
    }

    fn draw_preview(&mut self, race: usize, cars: usize) {
        const TEXT_Y: i32 = 358;
        self.screen.clear_all();
        self.screen.draw(self.pictures.preview_title.at(0), 0, 426);
        self.screen.draw(self.pictures.preview_drivers.at(0), 13, 100);
        for (x, y) in SLOTS[cars..].iter().rev() {
            self.screen.dim(x - 5, y - 4, 100, 91); // nobody is there
        }
        self.draw_circuit(race);
        let laps = format!("{}{}", translate("NUMBER OF LAPS: "), self.game.last_race.laps);
        self.screen.write(Font::Medium, &laps, 269, TEXT_Y);
        let prize = match race {
            ARENA => translate("GLORY").to_string(),
            _ => format!("{}{}", mod_text("MONEY_SYMBOL", "$"), prize(race, 1)),
        };
        self.screen.write_left_of(Font::Medium, &format!("{}{prize}", translate("PRIZE: ")), 619, TEXT_Y);
        if race == ARENA {
            self.draw_driver(0, "adversary", &self.pictures.adversary_face);
            self.draw_ranked_driver(PLACE_IN_ARENA, self.game.player_number);
            return;
        }
        for (slot, driver) in self.game.grids[race].drivers.into_iter().enumerate() {
            self.draw_ranked_driver(slot, driver);
        }
    }

    fn show_preview(&mut self, race: usize, cars: usize) {
        const SONG_POSITION: i32 = 40;
        let before = self.screen.clone();
        self.draw_preview(race, cars);
        self.wipe_screen(before, Music::FadesOut);
        self.computer.set_song_position(SONG_POSITION);
        self.computer.set_volume(FULL_VOLUME);
        self.show_screen();
    }
}

//--- The cars ---------------------------------------------------------------

fn colour_car(car: &mut Participant, colour: Colour) {
    car.colour = colour.map(i32::from);
}

impl Menus {
    /// Every fifth rival has some goods of the black market.
    fn has_luck(&mut self) -> i32 {
        (self.computer.random.number() % 5 == 0 && self.game.uses_weapons) as i32
    }

    fn prepare_car(&mut self, number: usize, driver: usize) {
        const DIFFICULTY_OF_PLAYER: i32 = 3;
        let is_player = driver == self.game.player_number;
        let driver: Driver = self.game.drivers[driver];
        let goods = if is_player {
            [driver.rocket, driver.spikes, driver.mines]
        } else {
            [self.has_luck(), self.has_luck(), MOST_MINES * self.has_luck()]
        };
        let car = &mut self.participants[number];
        write_name(&mut car.name, &driver.name().to_ascii_uppercase()); // the race has no small letters
        car.car_type = driver.car_type;
        car.damage = driver.damage;
        (car.engine, car.tire, car.armour) = (driver.engine, driver.tire, driver.armour);
        car.difficulty = if is_player { DIFFICULTY_OF_PLAYER } else { self.config.difficulty };
        car.use_weapons = self.game.uses_weapons as i32;
        [car.rocket, car.spikes, car.mines] = goods;
        let colours = if is_player { &self.pictures.player_colours } else { &self.pictures.car_colours };
        colour_car(car, colours[driver.colour as usize]);
    }

    fn prepare_adversary(&mut self) {
        const GREY: usize = 10;
        let uses_weapons = self.game.uses_weapons as i32;
        let [car, _, others @ ..] = &mut self.participants;
        write_name(&mut car.name, "ADVERSARY");
        car.car_type = DUKE_CAR;
        car.damage = 0;
        car.difficulty = self.config.difficulty;
        car.use_weapons = uses_weapons;
        (car.rocket, car.spikes, car.mines) = (0, 1, uses_weapons * MOST_MINES);
        others.iter_mut().for_each(|car| colour_car(car, self.pictures.car_colours[GREY]));
    }

    fn prepare_race(&mut self, race: usize, grid: &[usize]) -> RaceSetup {
        let circuit = self.game.circuits[race];
        self.participants[0].is_circuit_reversed = (race != ARENA && circuit >= ONE_WAY_CIRCUITS) as i32;
        self.participants[0].drug_picked = self.game.feats.drugs.is_some_and(|job| !job.has_failed) as i32;
        for (number, driver) in grid.iter().enumerate() {
            self.prepare_car(number, *driver);
        }
        if race == ARENA {
            self.prepare_adversary();
        }
        RaceSetup {
            track: format!("TR{}", if race == ARENA { 0 } else { circuit % ONE_WAY_CIRCUITS + 1 }),
            laps: self.game.last_race.laps,
            player: self.game.grid_place,
            cars: grid.len(),
            money_of_bag: self.game.value_of_bag(),
            record: self.config.record(circuit, self.game.player().car()).time(),
            is_hard: self.game.marked_race == HARD_RACE,
            is_first: self.game.explains.race,
        }
    }
}

//--- The race ---------------------------------------------------------------

impl Menus {
    fn choose_laps(&mut self, race: usize) {
        const LAPS: [(&str, i32); 4] =
            [("RACE_EASY_LAPS", 4), ("RACE_MEDIUM_LAPS", 5), ("RACE_HARD_LAPS", 6), ("RACE_ADVERSARY_LAPS", 9)];
        let (name, laps) = LAPS[race];
        self.game.last_race.laps = mod_number(name, laps);
    }

    /// The race had the sound and the window.
    fn open_menus_again(&mut self, has_music: bool) {
        if has_music {
            self.show_colour_of_car(self.game.player().colour as usize);
            self.start_song();
            self.computer.show_mode(Mode::Menus);
            self.restart_clock();
        }
        self.colours.load_menus(self.pictures);
        self.show_colours(0);
    }

    /// The races without the player are not driven.
    fn draw_places_by_lot(&mut self) {
        let mut is_taken = [false; GRID_PLACES];
        for car in &mut self.participants {
            let place = loop {
                let place = self.computer.random.number() as usize % GRID_PLACES;
                if !is_taken[place] {
                    break place;
                }
            };
            is_taken[place] = true;
            car.race_position = place as i32 + 1;
        }
    }

    pub(super) fn run_race(&mut self, race: usize, cars: usize) {
        log("screen: race preview");
        let mut grid = self.game.grids[self.game.marked_race].drivers;
        if race == ARENA {
            grid[..CARS_IN_ARENA].fill(self.game.player_number);
        }
        self.choose_laps(race);
        if !is_switched_on("FEATURE_SKIP_PREV_RACE_SCREEN") {
            self.show_preview(race, cars);
        }
        let setup = self.prepare_race(race, &grid[..cars]);
        self.report();
        let skipped = self.computer.system.skip_race(&setup, &mut self.participants, &mut self.game);
        let result = skipped.unwrap_or_else(|| {
            race_loop::run_race(&mut self.computer, &self.config, setup, &mut self.participants, &mut self.races)
        });
        self.config.uses_gamepad = self.computer.gamepad_use();
        self.game.last_race.total = result.total;
        self.game.last_race.best_lap = result.best_lap;
        self.game.feats.was_lapped = result.was_lapped;
        let [places, damage] = [|car: &Participant| car.race_position, |car: &Participant| car.damage]
            .map(|value| self.participants.each_ref().map(value));
        log(&format!(
            "race: player={} car={} drivers={grid:?} places={places:?} damage={damage:?}",
            self.game.player_number, self.game.grid_place
        ));
        self.game.settle_race(race, &grid, &self.participants, cars);
        self.add_tale();
        let has_beaten_adversary = race == ARENA && self.game.last_race.place == 1;
        self.open_menus_again(!has_beaten_adversary);
        if race == ARENA {
            // The others have raced too.
            self.draw_next_races();
            self.fill_races();
            self.draw_places_by_lot();
        }
        if has_beaten_adversary {
            self.show_ending();
            return;
        }
        self.show_results(true);
        self.opens_shop = true;
    }
}

//--- The race against the Adversary -----------------------------------------

impl Menus {
    pub(super) fn fade_out_menu_and_music(&mut self) {
        const CHANNEL_MENU: i32 = 1;
        let has_market_song = self.game.uses_weapons && self.was_shop_open;
        self.rebuild_colours();
        for brightness in falling() {
            if has_market_song {
                self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            }
            self.wait_for_step();
            self.show_colours(brightness);
        }
        if has_market_song {
            self.computer.set_song_position(self.shop_song_position);
            self.restarts_shop_song = true;
            self.computer.play(Sound::Stop { channel: CHANNEL_MENU });
        }
        self.colours.load_menus(self.pictures);
        self.show_colours(0);
    }

    fn show_challenge(&mut self) {
        self.show_some_colours(PLAYER_TEXTS, FULL_BRIGHTNESS);
        let before = self.screen.clone();
        self.screen.clear_lines(90, 293);
        self.draw_news();
        self.draw_player_panel();
        self.screen.draw(self.pictures.challenge_title.at(0), 40, 92);
        self.screen.draw(self.pictures.adversary.at(0), 176, 128);
        self.screen.draw(self.pictures.escape_box.at(0), 28, 242);
        self.screen.draw_frame(170, 120, 268, 244);
        self.wipe_menu(before, Music::Stays);
        self.show_screen();
    }

    /// Only escape declines: the race also starts by itself.
    fn is_challenge_declined(&mut self) -> bool {
        const LONGEST_WAIT: i32 = 480;
        for _ in 0..LONGEST_WAIT {
            self.next_frame();
            match self.read_key() {
                keys::ENTER => return false,
                keys::ESCAPE => return true,
                _ => (),
            }
        }
        false
    }

    fn race_adversary(&mut self) {
        self.game.race = Some(ARENA);
        self.game.grid_place = PLACE_IN_ARENA;
        self.run_race(ARENA, CARS_IN_ARENA);
        if self.game.last_race.place == 1 {
            self.end_game();
            self.is_game_won = true;
            self.game.last_race.place = 0;
        }
    }

    pub(super) fn challenge_adversary(&mut self) {
        self.show_challenge();
        if !self.is_challenge_declined() {
            self.race_adversary();
            return;
        }
        self.laugh();
        self.fade_out_menu_and_music();
        self.fill_races();
        self.draw_places_by_lot();
        self.show_results(false);
        self.game.is_in_stock[Goods::Sabotage as usize] = !self.game.has_more_points_than_all();
        self.opens_shop = true;
    }
}
