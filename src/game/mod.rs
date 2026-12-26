//! What the game knows between the races: the drivers, the next races, how the player gets on, the
//! settings and the files for all that. Nothing here draws or waits.

pub mod cars;
pub mod circuits;
pub mod config;
pub mod drivers;
pub mod purchases;
pub mod results;
pub mod savegame;
pub mod signing_up;

use crate::race::laps::LapTime;
use circuits::CIRCUITS;
use drivers::{DRIVERS, Driver};

// The races. There are three at a time, and the last one of the game, against the Adversary.
pub const EASY_RACE: usize = 0;
pub const MEDIUM_RACE: usize = 1;
pub const HARD_RACE: usize = 2;
pub const RACES: usize = 3;
pub const ARENA: usize = RACES;

pub const GRID_PLACES: usize = 4;
pub const LAST_PLACE: i32 = GRID_PLACES as i32;

/// What the black market has for the player, once before every race.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goods {
    Mines,
    Spikes,
    Rocket,
    Sabotage,
}

pub const ALL_GOODS: [Goods; 4] = [Goods::Mines, Goods::Spikes, Goods::Rocket, Goods::Sabotage];
pub const MOST_MINES: i32 = 8;

/// Who drives in a race.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grid {
    pub drivers: [usize; GRID_PLACES],
    pub count: usize, // that have signed up
}

impl Grid {
    pub fn is_full(&self) -> bool {
        self.count == GRID_PLACES
    }
}

/// The last race of the player, for the statistics.
#[derive(Clone, Copy, Debug, Default)]
pub struct LastRace {
    pub laps: i32,
    pub total: LapTime,
    pub best_lap: LapTime,
    pub prize: i32,
    pub bags: i32,  // the money that was picked up
    pub place: i32, // 0 if the statistics have shown this race
}

/// For the popups in the shop.
#[derive(Clone, Debug, Default)]
pub struct Feats {
    pub place: i32,       // 0 if there is nothing to say
    pub was_lapped: bool, // then there is no money
    pub consecutive_wins: i32,
    pub has_no_scratch: bool,
    pub has_wrecked_all: bool,
    pub drugs: Option<Job>,
    pub hit: Option<Job>,
    pub target: usize, // of the hit
    pub target_name: String,
}

/// What somebody has offered before a race.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Job {
    pub car: usize, // of the player then: the better, the more it is about
    pub has_failed: bool,
}

/// Texts that are shown once in a game.
#[derive(Clone, Copy, Debug, Default)]
pub struct Explanations {
    pub welcome: bool,
    pub black_market: bool,
    pub medium_race: bool,
    pub hard_race: bool,
    pub race: bool, // when the first race starts
}

impl Explanations {
    pub fn set_all(&mut self, are_shown: bool) {
        let race = self.race;
        *self = Explanations { welcome: are_shown, black_market: are_shown, medium_race: are_shown, hard_race: are_shown, race };
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub drivers: [Driver; DRIVERS], // after a ranking the first one has the most points
    pub player_number: usize,
    pub uses_weapons: bool, // also the black market
    pub is_in_stock: [bool; ALL_GOODS.len()],

    pub marked_race: usize,   // where the frame is
    pub race: Option<usize>,  // where the player has signed up
    pub circuits: [usize; 4], // of the three races and the arena
    last_circuits: [usize; RACES],
    pub grids: [Grid; RACES],
    has_signed_up: [bool; DRIVERS],
    pub grid_place: usize, // of the player

    pub last_race: LastRace,
    pub feats: Feats,
    pub had_more_points: bool, // than all others, after the last race
    pub explains: Explanations,
}

impl Default for Game {
    fn default() -> Game {
        Game {
            drivers: [Driver::default(); _],
            player_number: 0,
            uses_weapons: true,
            is_in_stock: [false; _],
            marked_race: 0,
            race: Some(EASY_RACE),
            circuits: [0; _],
            last_circuits: [0; _],
            grids: [Grid::default(); _],
            has_signed_up: [false; _],
            grid_place: 0,
            last_race: LastRace::default(),
            feats: Feats::default(),
            had_more_points: false,
            explains: Explanations::default(),
        }
    }
}

const _: () = assert!(circuits::ORDER.len() == CIRCUITS);

impl Game {
    /// Nobody sabotages the Adversary, against whom the first of the ranking races.
    pub fn restock(&mut self) {
        self.is_in_stock = [true; _];
        self.is_in_stock[Goods::Sabotage as usize] = !self.has_more_points_than_all();
    }
}
