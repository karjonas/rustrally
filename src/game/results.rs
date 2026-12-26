//! What a race brings: money, points and records. A mod can change the prizes and the points.

use super::config::{Configuration, PLACES, Winner};
use super::drivers::{Driver, NO_LOAN, WRECKED, write_name};
use super::{ARENA, EASY_RACE, GRID_PLACES, Game, HARD_RACE, Job, LAST_PLACE, MEDIUM_RACE, RACES};
use crate::race::car::Participant;
use crate::texts::mod_number;

type Participants = [Participant; GRID_PLACES];

const PAID_PLACES: usize = 3;
const NAMES_OF_RACES: [&str; RACES] = ["EASY", "MEDIUM", "HARD"]; // in the files of the mods
const NAMES_OF_PLACES: [&str; PAID_PLACES] = ["FIRST", "SECOND", "THIRD"];

//--- Money ------------------------------------------------------------------

/// `place` starts at 1.
pub fn prize(race: usize, place: i32) -> i32 {
    const PRIZES: [[i32; PAID_PLACES]; RACES] = [[750, 375, 187], [3000, 1500, 375], [12000, 6000, 1500]];
    if race == ARENA || !(1..=PAID_PLACES as i32).contains(&place) {
        return 0;
    }
    let place = place as usize - 1;
    let name = format!("RACE_{}_{}_POSITION_PRIZE", NAMES_OF_RACES[race], NAMES_OF_PLACES[place]);
    mod_number(&name, PRIZES[race][place])
}

const BAG_IN_ARENA: i32 = 400;

impl Game {
    /// Of a small bag of money in the race of the player. A big one counts as 10 of them. The better
    /// the player, the more is in them.
    pub fn value_of_bag(&self) -> i32 {
        const RANKS_OF_GROUP: i32 = 5;
        let group = ((self.player().rank - 1) / RANKS_OF_GROUP) as usize;
        match self.race {
            Some(EASY_RACE) => 50,
            Some(MEDIUM_RACE) => [260, 200, 120, 60][group],
            Some(HARD_RACE) => [500, 300, 150, 80][group],
            _ => BAG_IN_ARENA,
        }
    }

    fn pay(&mut self, race: usize, driver: usize, car: &Participant, is_player: bool) {
        // When the player comes in last, nobody gets the money of the bags.
        let bags = if self.feats.place == LAST_PLACE { 0 } else { self.value_of_bag() * car.money_picked };
        let prize = if car.damage == WRECKED { 0 } else { prize(race, car.race_position) };
        let driver = &mut self.drivers[driver];
        driver.last_race_income = bags + prize;
        driver.money += driver.last_race_income;
        driver.total_income += driver.last_race_income;
        if car.race_position == 1 {
            driver.races_won += 1;
        }
        if is_player {
            (self.last_race.bags, self.last_race.prize) = (bags, prize);
        }
    }

    fn pay_race(&mut self, race: usize, grid: &[usize; GRID_PLACES], cars: &Participants) {
        for driver in grid {
            self.drivers[*driver].last_race_income = 0;
        }
        (self.last_race.bags, self.last_race.prize) = (0, 0);
        if race == ARENA {
            // It is only told: against the Adversary it is about glory.
            self.last_race.bags = BAG_IN_ARENA * cars[self.grid_place].money_picked;
            self.player_mut().last_race_income = self.last_race.bags;
        } else if !self.feats.was_lapped {
            for (i, driver) in grid.iter().enumerate() {
                self.pay(race, *driver, &cars[i], i == self.grid_place);
            }
        }
    }
}

//--- After the race of the player -------------------------------------------

impl Game {
    fn remember_feats(&mut self, cars: &[Participant]) {
        let car = &cars[self.grid_place];
        let feats = &mut self.feats;
        let wrecks = cars.iter().filter(|car| car.damage == WRECKED).count();
        feats.has_wrecked_all |= wrecks == cars.len() - 1 && car.damage < WRECKED;
        feats.has_no_scratch |= feats.place != LAST_PLACE && car.damage < 3 && self.uses_weapons;
        feats.consecutive_wins = if feats.place == 1 { feats.consecutive_wins + 1 } else { 0 };
    }

    fn judge_jobs(&mut self, race: usize, cars: &Participants) {
        let feats = &mut self.feats;
        let car = &cars[self.grid_place];
        if let Some(Job { has_failed, .. }) = &mut feats.drugs {
            *has_failed |= cars[0].drug_picked != 1 || feats.place != 1 || car.damage >= WRECKED;
        }
        if let Some(Job { has_failed, .. }) = &mut feats.hit {
            let target = self.grids[race].drivers.iter().position(|driver| *driver == feats.target);
            *has_failed |= target.is_none_or(|target| cars[target].damage != WRECKED);
        }
    }

    /// `grid` has who drove each of the cars.
    pub fn settle_race(&mut self, race: usize, grid: &[usize; GRID_PLACES], cars: &Participants, participants: usize) {
        self.last_race.place = cars[self.grid_place].race_position;
        self.feats.place = self.last_race.place;
        if race != ARENA {
            self.remember_feats(&cars[..participants]);
            self.judge_jobs(race, cars);
        }
        if self.player().loan_type != NO_LOAN {
            self.player_mut().loan_races += 1;
        }
        self.explains.race = false;
        self.drivers.iter_mut().for_each(Driver::forget_goods);
        self.restock();
        self.pay_race(race, grid, cars);
        let first = if race == ARENA { self.grid_place } else { 0 };
        for i in first..participants {
            self.drivers[grid[i]].total_races += 1;
            self.drivers[grid[i]].damage = cars[i].damage;
        }
    }
}

//--- Points -----------------------------------------------------------------

impl Game {
    /// From the slowest car to the fastest. Which of two drivers with the same car comes first depends
    /// on the steps of this sort, and with it who wins.
    fn sort_by_car(&mut self, race: usize, mut first: i32, last: i32) {
        while first < last {
            let drivers = &self.drivers;
            let grid = &mut self.grids[race].drivers;
            let car = |driver: usize| drivers[driver].car_type;
            let middle = car(grid[((first + last) / 2) as usize]);
            let (mut low, mut high) = (first, last);
            loop {
                while car(grid[low as usize]) < middle {
                    low += 1;
                }
                while car(grid[high as usize]) > middle {
                    high -= 1;
                }
                if low > high {
                    break;
                }
                grid.swap(low as usize, high as usize);
                low += 1;
                high -= 1;
                if low >= high {
                    break;
                }
            }
            self.sort_by_car(race, first, high);
            first = low;
        }
    }

    /// The drivers, the winner first. In the races without the player the fastest cars win.
    pub fn order_of_race(&mut self, race: usize, cars: &Participants) -> [usize; GRID_PLACES] {
        if self.race != Some(race) {
            self.sort_by_car(race, 0, GRID_PLACES as i32 - 1);
            let mut order = self.grids[race].drivers;
            order.reverse();
            return order;
        }
        let mut order = [0; _];
        for (driver, car) in self.grids[race].drivers.iter().zip(cars) {
            order[car.race_position as usize - 1] = *driver;
        }
        order
    }

    /// Returns what can be shown: drivers and their points.
    pub fn give_points(&mut self, race: usize, order: &[usize; GRID_PLACES], is_skipped: bool) -> Vec<(usize, i32)> {
        const POINTS: [[i32; PAID_PLACES]; RACES] = [[3, 2, 1], [5, 3, 1], [10, 7, 4]];
        let mut given = Vec::new();
        for (place, driver) in order[..PAID_PLACES].iter().enumerate() {
            let name = format!("RACE_{}_{}_POSITION_POINTS", NAMES_OF_RACES[race], NAMES_OF_PLACES[place]);
            let points = mod_number(&name, POINTS[race][place]);
            if self.drivers[*driver].damage == WRECKED {
                continue;
            }
            if *driver == self.player_number && self.feats.was_lapped {
                if is_skipped {
                    continue;
                }
                break; // as in the original: those behind a lapped player get nothing
            }
            self.drivers[*driver].points += points;
            given.push((*driver, points));
        }
        given
    }
}

//--- Records ----------------------------------------------------------------

impl Game {
    /// The records of a circuit are kept for each car.
    pub fn update_record(&self, config: &mut Configuration) {
        let best = self.last_race.best_lap;
        let record = config.record_mut(self.circuits[self.race.unwrap_or(EASY_RACE)], self.player().car());
        let best_ever = record.time().in_hundredths();
        if best.in_hundredths() > 0 && (best.in_hundredths() < best_ever || best_ever == 0) {
            write_name(&mut record.name, &self.player().name().to_ascii_uppercase());
            record.set_time(best);
        }
    }

    /// Returns the place of the player, if there is one.
    pub fn enter_hall_of_fame(&self, config: &mut Configuration) -> Option<usize> {
        let player = self.player();
        let winners = &mut config.hall_of_fame;
        let place = winners.iter().position(|winner| winner.races > player.total_races)?;
        winners.copy_within(place..PLACES - 1, place + 1);
        let Winner { name, races, difficulty } = &mut winners[place];
        write_name(name, &player.name().to_ascii_uppercase());
        *races = player.total_races;
        *difficulty = config.difficulty;
        Some(place)
    }
}
