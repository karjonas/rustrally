//! The saved games DR.SG0 to DR.SG7, in the format of the original.

use super::drivers::{DRIVERS, Driver};
use super::{Game, Goods, MOST_MINES};
use crate::files::Reader;

pub const SLOTS: usize = 8;
pub const QUICK_SLOT: usize = SLOTS - 1;
pub const NAME_LENGTH: usize = 15;
pub const DRIVER_SIZE: usize = 108;
pub const HEADER_SIZE: usize = 4 + NAME_LENGTH;
pub const SIZE: usize = HEADER_SIZE + DRIVER_SIZE * DRIVERS;

pub fn file_of_slot(slot: usize) -> String {
    format!("DR.SG{slot}")
}

/// The first byte is the key for all the others.
pub fn hide(file: &mut [u8]) {
    let key = file[0];
    for (i, byte) in file.iter_mut().enumerate().skip(1) {
        *byte = byte.wrapping_sub(key).wrapping_add((17 * i) as u8).rotate_right(i as u32 % 6);
    }
}

pub fn reveal(file: &mut [u8]) {
    let key = file[0];
    for (i, byte) in file.iter_mut().enumerate().skip(1) {
        *byte = byte.rotate_left(i as u32 % 6).wrapping_sub((17 * i) as u8).wrapping_add(key);
    }
}

pub struct Savegame {
    pub name: String,
    player: usize,
    uses_weapons: bool,
    pub difficulty: i32,
    drivers: [Driver; DRIVERS],
}

impl Savegame {
    /// `None` if the file is empty. What is missing of it was 0 before it was hidden.
    pub fn read(file: &[u8]) -> Option<Savegame> {
        if file.is_empty() {
            return None;
        }
        let mut bytes = file[..file.len().min(SIZE)].to_vec();
        bytes.resize(SIZE, 0);
        reveal(&mut bytes);
        let from = &mut Reader(&bytes);
        let [_, player, uses_weapons, difficulty] = from.bytes();
        let name: [u8; NAME_LENGTH] = from.bytes();
        Some(Savegame {
            name: super::drivers::read_name(&name),
            player: (player as usize).min(DRIVERS - 1),
            uses_weapons: uses_weapons != 0,
            difficulty: difficulty as i32,
            drivers: [(); _].map(|_| {
                let mut driver = Driver::read(from);
                driver.make_valid();
                driver
            }),
        })
    }
}

impl Game {
    /// `key` hides the data.
    pub fn save(&self, name: &str, difficulty: i32, key: u8) -> Vec<u8> {
        let mut bytes = vec![key, self.player_number as u8, self.uses_weapons as u8, difficulty as u8];
        bytes.extend(name.bytes().chain([0; NAME_LENGTH]).take(NAME_LENGTH));
        self.drivers.iter().for_each(|driver| driver.write(&mut bytes));
        hide(&mut bytes);
        bytes
    }

    pub fn restore(&mut self, saved: &Savegame) {
        self.player_number = saved.player;
        self.uses_weapons = saved.uses_weapons;
        self.drivers = saved.drivers;
        let player = self.player();
        let mut is_in_stock = [true; _];
        is_in_stock[Goods::Mines as usize] = player.mines != MOST_MINES;
        is_in_stock[Goods::Spikes as usize] = player.spikes != 1;
        is_in_stock[Goods::Rocket as usize] = player.rocket != 1;
        is_in_stock[Goods::Sabotage as usize] = player.sabotage != 1;
        self.is_in_stock = is_in_stock;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_comes_back_as_it_was() {
        let mut game = Game::default();
        let mut number = 0;
        game.start(&mut || {
            number += 12345;
            number
        });
        game.player_mut().mines = MOST_MINES;
        game.uses_weapons = false;
        for key in [0, 7, 254] {
            let file = game.save("A name that is too long", 2, key);
            assert_eq!((file.len(), file[0]), (2179, key));
            let saved = Savegame::read(&file).unwrap();
            assert_eq!((saved.name.as_str(), saved.difficulty), ("A name that is ", 2));
            let mut restored = Game::default();
            restored.restore(&saved);
            assert_eq!((restored.drivers, restored.player_number, restored.uses_weapons), (game.drivers, 19, false));
            assert_eq!(restored.is_in_stock, [false, true, true, true]);
        }
        assert!(Savegame::read(&[]).is_none());
        assert!(Savegame::read(&[1, 2, 3]).is_some());
    }
}
