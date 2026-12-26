//! The twenty drivers of a game and their ranking.

use super::Game;
use super::cars::{MODELS, Model, PARTS, Part};
use crate::files::Reader;

pub const DRIVERS: usize = 20;
pub const WRECKED: i32 = 100; // the most damage there is
pub const INITIAL_MONEY: i32 = 495;
const PLAYER: usize = DRIVERS - 1; // at the start of a game
const RIVALS: usize = DRIVERS - 1;

// Difficulties
pub const EASY: i32 = 0;
pub const MEDIUM: i32 = 1;
pub const HARD: i32 = 2;

pub const NO_LOAN: i32 = -1;

pub const NAME_SIZE: usize = 12;

const NAMES: [&str; DRIVERS] = [
    "SAM SPEED",
    "JANE HONDA",
    "DUKE NUKEM",
    "NASTY NICK",
    "MOTOR MARY",
    "MAD MAC",
    "MATT MILER",
    "CLINT WEST",
    "LEE VICE",
    "DARK RYDER",
    "GREG PECK",
    "SUZY STOCK",
    "IRON JOHN",
    "MORI SATO",
    "CHER STONE",
    "DIESEL JOE",
    "MIC DAIR",
    "LIZ ARDEN",
    "BOGUS BILL",
    "FARMER TED",
];

pub fn name_of_difficulty(difficulty: i32) -> &'static str {
    match difficulty {
        MEDIUM => "I LIVE TO RIDE",
        HARD => "PETROL IN MY VEINS",
        _ => "SPEED MAKES ME DIZZY",
    }
}

//--- Names ------------------------------------------------------------------
// They end with a 0. What is behind it stays as it was, and the files keep that too.

pub fn read_name(name: &[u8]) -> String {
    name.iter().take_while(|letter| **letter != 0).map(|letter| char::from(*letter)).collect()
}

/// What does not fit is cut off.
pub fn write_name(name: &mut [u8], text: &str) {
    let last = name.len() - 1;
    let mut end = 0;
    for (place, letter) in name[..last].iter_mut().zip(text.bytes()) {
        *place = letter;
        end += 1;
    }
    name[end] = 0;
}

//--- A driver ---------------------------------------------------------------

/// The numbers of a driver, in the order in which a saved game has them.
macro_rules! driver {
    ($($(#[$about:meta])* $field:ident,)*) => {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Driver {
            pub name: [u8; NAME_SIZE],
            $($(#[$about])* pub $field: i32,)*
        }

        impl Driver {
            pub fn write(&self, bytes: &mut Vec<u8>) {
                bytes.extend(self.name);
                $(bytes.extend(self.$field.to_le_bytes());)*
            }

            pub fn read(from: &mut Reader) -> Driver {
                Driver { name: from.bytes(), $($field: from.number(),)* }
            }

            /// All but the name, for `examples/files.rs`.
            pub fn numbers(&mut self) -> Vec<(&'static str, &mut i32)> {
                vec![$((stringify!($field), &mut self.$field),)*]
            }
        }
    };
}

driver! {
    /// In percent
    damage,
    /// The levels of the parts, from 0
    engine,
    tire,
    armour,
    car_type,
    unused_1,
    unused_2,
    unused_3,
    colour,
    money,
    /// `NO_LOAN`, or a number from 0 (the largest) to 4
    loan_type,
    /// Since the loan was taken, or -1
    loan_races,
    /// Paid for the car, its parts and its repairs
    car_money_cost,
    face,
    points,
    /// From 1
    rank,
    races_won,
    total_races,
    last_race_income,
    total_income,
    /// For the next race, from the black market
    mines,
    spikes,
    rocket,
    sabotage,
}

impl Driver {
    pub fn name(&self) -> String {
        read_name(&self.name)
    }

    pub fn car(&self) -> usize {
        self.car_type as usize
    }

    pub fn model(&self) -> &'static Model {
        &MODELS[self.car()]
    }

    pub fn level(&self, part: Part) -> usize {
        (match part {
            Part::Engine => self.engine,
            Part::Tire => self.tire,
            Part::Armour => self.armour,
        }) as usize
    }

    pub fn improve(&mut self, part: Part) {
        match part {
            Part::Engine => self.engine += 1,
            Part::Tire => self.tire += 1,
            Part::Armour => self.armour += 1,
        }
    }

    pub fn forget_goods(&mut self) {
        (self.mines, self.spikes, self.rocket, self.sabotage) = (0, 0, 0, 0);
    }

    /// A damaged file could ask for a car or a face that does not exist.
    pub fn make_valid(&mut self) {
        self.car_type = self.car_type.clamp(0, 5);
        let most = PARTS.map(|part| self.model().prices(part).len() as i32);
        self.engine = self.engine.clamp(0, most[Part::Engine as usize]);
        self.tire = self.tire.clamp(0, most[Part::Tire as usize]);
        self.armour = self.armour.clamp(0, most[Part::Armour as usize]);
        self.colour = self.colour.clamp(0, 255);
        self.face = self.face.clamp(0, DRIVERS as i32 - 1);
        self.loan_type = self.loan_type.clamp(NO_LOAN, 4);
        self.rank = self.rank.clamp(1, DRIVERS as i32);
    }
}

//--- A new game -------------------------------------------------------------

/// Each rival has the name, the face and the colour of the same number.
fn start_rival(driver: &mut Driver, rank: usize, person: usize, random: &mut dyn FnMut() -> i32) {
    const CARS: [i32; RIVALS] = [5, 5, 5, 4, 4, 4, 4, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 0, 0];
    const POINTS: [i32; RIVALS] = [100, 86, 77, 69, 63, 57, 51, 46, 42, 37, 33, 28, 25, 20, 17, 13, 9, 5, 2];
    const MOST_MONEY: i32 = 100_000;
    driver.car_type = CARS[rank];
    driver.points = POINTS[rank];
    driver.rank = rank as i32 + 1;
    driver.face = person as i32;
    driver.colour = person as i32;
    write_name(&mut driver.name, NAMES[person]);
    driver.races_won = 0;
    driver.total_races = 0;
    driver.last_race_income = 0;
    driver.total_income = 0;
    driver.damage = 0;
    driver.money = random() % MOST_MONEY;
    let mut level = |part| random() % driver.model().prices(part).len() as i32;
    let levels = [level(Part::Engine), level(Part::Tire), level(Part::Armour)];
    [driver.engine, driver.tire, driver.armour] = levels;
    driver.car_money_cost = driver.model().cost;
}

/// The name, the face and the colour come from the license.
fn start_player(driver: &mut Driver) {
    *driver = Driver {
        name: driver.name,
        face: driver.face,
        colour: driver.colour,
        money: INITIAL_MONEY,
        car_money_cost: MODELS[0].cost,
        rank: DRIVERS as i32,
        loan_type: NO_LOAN,
        loan_races: -1,
        unused_1: driver.unused_1,
        unused_2: driver.unused_2,
        unused_3: driver.unused_3,
        ..Driver::default()
    };
}

impl Game {
    pub fn player(&self) -> &Driver {
        &self.drivers[self.player_number]
    }

    pub fn player_mut(&mut self) -> &mut Driver {
        &mut self.drivers[self.player_number]
    }

    /// The player takes the place of the rival with the same face.
    pub fn start(&mut self, random: &mut dyn FnMut() -> i32) {
        self.player_number = PLAYER;
        self.feats.consecutive_wins = 0;
        self.feats.has_no_scratch = false;
        self.feats.has_wrecked_all = false;
        self.marked_race = 0;
        self.restock();
        self.drivers.iter_mut().for_each(Driver::forget_goods);
        let face = self.player().face as usize;
        for (rank, driver) in self.drivers[..RIVALS].iter_mut().enumerate() {
            start_rival(driver, rank, if rank < face { rank } else { rank + 1 }, random);
        }
        start_player(self.player_mut());
    }
}

//--- The ranking ------------------------------------------------------------

impl Game {
    /// What the best of the rivals has.
    pub fn most_points_of_rivals(&self) -> i32 {
        let rivals = self.drivers.iter().enumerate().filter(|(i, _)| *i != self.player_number);
        rivals.map(|(_, driver)| driver.points).fold(0, i32::max)
    }

    /// Then the Adversary is the next one.
    pub fn has_more_points_than_all(&self) -> bool {
        self.player().points > self.most_points_of_rivals()
    }

    fn swap(&mut self, one: usize, other: usize) {
        self.drivers.swap(one, other);
        if self.player_number == one {
            self.player_number = other;
        } else if self.player_number == other {
            self.player_number = one;
        }
    }

    /// Quicksort, from the fewest points to the most. Who of two drivers with the same points comes
    /// first depends on every step of it, so they are the ones of the original.
    fn sort_by_points(&mut self, first: usize, last: usize) {
        let (mut low, mut high) = (first as isize, last as isize);
        let middle = self.drivers[(first + last) / 2].points;
        loop {
            while self.drivers[low as usize].points < middle {
                low += 1;
            }
            while self.drivers[high as usize].points > middle {
                high -= 1;
            }
            if low > high {
                break;
            }
            self.swap(low as usize, high as usize);
            low += 1;
            high -= 1;
            if low >= high {
                break;
            }
        }
        if (first as isize) < high {
            self.sort_by_points(first, high as usize);
        }
        if low < last as isize {
            self.sort_by_points(low as usize, last);
        }
    }

    /// After their points have changed. The same points give the same rank.
    pub fn rank_drivers(&mut self) {
        self.sort_by_points(0, DRIVERS - 1);
        for i in 0..DRIVERS / 2 {
            self.swap(i, DRIVERS - 1 - i);
        }
        for i in 0..DRIVERS {
            let is_like_before = i > 0 && self.drivers[i].points == self.drivers[i - 1].points;
            self.drivers[i].rank = if is_like_before { self.drivers[i - 1].rank } else { i as i32 + 1 };
        }
    }
}
