//! Three races at a time, for which the drivers sign up.

use super::circuits::{NAMES, ONE_WAY_CIRCUITS, ORDER};
use super::drivers::DRIVERS;
use super::{EASY_RACE, GRID_PLACES, Game, Grid, HARD_RACE, MEDIUM_RACE, RACES};
use crate::diagnostics::log;
use std::ops::Range;

/// The places in the list of circuits, which goes from easy to hard.
const CIRCUITS_OF_RACE: [Range<i32>; RACES] = [0..5, 2..8, 5..9];

impl Game {
    fn draw_circuit(&mut self, race: usize, random: &mut dyn FnMut() -> i32) {
        let places = &CIRCUITS_OF_RACE[race];
        loop {
            let mut circuit = ORDER[(places.start + random() % places.len() as i32) as usize];
            if random() % 2 == 0 {
                circuit += ONE_WAY_CIRCUITS; // the same circuit, driven the other way around
            }
            if circuit != self.last_circuits[race] && (race == 0 || circuit != self.circuits[race - 1]) {
                self.circuits[race] = circuit;
                self.last_circuits[race] = circuit;
                return;
            }
        }
    }

    pub fn draw_next_races(&mut self, random: &mut dyn FnMut() -> i32) {
        self.grids = [Grid::default(); _];
        self.has_signed_up = [false; _];
        self.has_signed_up[self.player_number] = true;
        (0..RACES).for_each(|race| self.draw_circuit(race, random));
        let [easy, medium, hard, _] = self.circuits.map(|circuit| NAMES[circuit]);
        log(&format!("circuits: easy={easy} medium={medium} hard={hard}"));
    }

    pub fn are_races_full(&self) -> bool {
        self.grids.iter().all(Grid::is_full)
    }

    pub fn add_to_grid(&mut self, race: usize, driver: usize) {
        let grid = &mut self.grids[race];
        grid.drivers[grid.count] = driver;
        grid.count += 1;
    }

    /// Drivers sign up where others have a car like theirs: three of the six cars suit a race.
    fn worst_car_for(&self, race: usize) -> i32 {
        match race {
            EASY_RACE => 0,
            MEDIUM_RACE if self.player().car_type <= 2 => 1,
            MEDIUM_RACE => 2,
            _ => 3,
        }
    }

    fn find_driver(&self, race: usize, random: &mut dyn FnMut() -> i32) -> usize {
        const MOST_TRIES: i32 = 100;
        let worst_car = self.worst_car_for(race);
        loop {
            let mut driver = 0;
            for _ in 0..MOST_TRIES {
                driver = (random() % DRIVERS as i32) as usize;
                if (worst_car..=worst_car + 2).contains(&self.drivers[driver].car_type) {
                    break;
                }
            }
            if !self.has_signed_up[driver] {
                return driver;
            }
        }
    }

    /// Returns the race and the driver. With `one_in` 3 it happens every third time.
    pub fn sign_up_somebody(&mut self, one_in: i32, random: &mut dyn FnMut() -> i32) -> Option<(usize, usize)> {
        const MOST_TRIES: i32 = 49; // a race may be full
        if random() % one_in != 0 {
            return None;
        }
        // Not found at the fiftieth try either counts as not found.
        let mut tries = (0..=MOST_TRIES).map(|number| (number, (random() % RACES as i32) as usize));
        let (number, race) = tries.find(|(_, race)| !self.grids[*race].is_full())?;
        if number == MOST_TRIES {
            return None;
        }
        let driver = self.find_driver(race, random);
        self.has_signed_up[driver] = true;
        self.add_to_grid(race, driver);
        Some((race, driver))
    }

    /// The worst driver starts first.
    pub fn sort_grids(&mut self) {
        for grid in &mut self.grids {
            grid.drivers.sort_by(|a, b| b.cmp(a));
            if let Some(place) = grid.drivers.iter().position(|driver| *driver == self.player_number) {
                self.grid_place = place;
            }
        }
    }

    /// The best driver of a race that is not the player.
    pub fn best_rival(&self, race: usize) -> usize {
        let grid = &self.grids[race].drivers;
        let player_rank = self.player().rank;
        let mut best = (self.drivers[grid[0]].rank == player_rank) as usize;
        for i in 0..GRID_PLACES {
            let rank = self.drivers[grid[i]].rank;
            if rank < self.drivers[grid[best]].rank && rank != player_rank {
                best = i;
            }
        }
        grid[best]
    }
}

const _: () = assert!(HARD_RACE + 1 == RACES);
