//! Words that are typed during a race.

use super::Race;
use super::car::FULL_BAR;

/// As scancodes of the keys.
const DRUG: &[u8] = b"\x20\x13\x16\x22";
const DRINK: &[u8] = b"\x20\x13\x17\x31\x25";
const DRUB: &[u8] = b"\x20\x13\x16\x30";
const DRAG: &[u8] = b"\x20\x13\x1E\x22";
const DREAD: &[u8] = b"\x20\x13\x12\x1E\x20";

#[derive(Clone, Copy, Debug, Default)]
pub struct Cheats {
    last_keys: [u8; 15],
    full_damage: bool,
    full_weapons: bool,
    full_turbo: bool,
}

impl Cheats {
    /// What was typed before stays.
    pub fn reset(&mut self) {
        *self = Cheats { last_keys: self.last_keys, ..Cheats::default() };
    }
}

impl Race<'_> {
    /// Once per picture, with the key that was pressed, or 0.
    pub fn check_cheats(&mut self, key: u8) {
        let cheats = &mut self.progress.cheats;
        let equipment = &mut self.equipment[self.player];
        if key != 0 {
            cheats.last_keys.rotate_left(1);
            cheats.last_keys[14] = key;
            let typed = cheats.last_keys;
            if typed.ends_with(DRUG) {
                self.cars[self.player].mushroom_time = 999999;
            }
            if typed.ends_with(DRINK) {
                equipment.rocket = 1;
            }
            cheats.full_damage |= typed.ends_with(DRUB);
            cheats.full_turbo |= typed.ends_with(DRAG);
            cheats.full_weapons |= typed.ends_with(DREAD);
        }
        if cheats.full_damage {
            equipment.damage_bar = FULL_BAR;
        }
        if cheats.full_weapons {
            equipment.weapons_bar = FULL_BAR;
        }
        if cheats.full_turbo {
            equipment.turbo_bar = FULL_BAR;
        }
    }
}
