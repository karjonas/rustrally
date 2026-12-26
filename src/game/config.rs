//! The settings and the records of the player, which dr.cfg keeps.

use super::cars::CAR_TYPES;
use super::circuits::CIRCUITS;
use super::drivers::{MEDIUM, NAME_SIZE, read_name, write_name};
use crate::computer::keys;
use crate::files::Reader;
use crate::race::laps::LapTime;

pub const FILE: &str = "dr.cfg";

// What the player does in a race. Each has a key, and all but the horn a control of the gamepad.
pub const ACCELERATE: usize = 0;
pub const BRAKE: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
pub const TURBO: usize = 4;
pub const GUN: usize = 5;
pub const MINE: usize = 6;
pub const HORN: usize = 7;
pub const KEYS: usize = 8;
pub const BUTTONS: usize = 7;

const HEADER_SIZE: usize = 8;
const PHONE_SIZE: usize = 21;
pub const PLACES: usize = 10; // in the hall of fame

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CircuitRecord {
    pub name: [u8; NAME_SIZE],
    pub minutes: i32,
    pub seconds: i32,
    pub hundredths: i32,
}

impl CircuitRecord {
    pub fn name(&self) -> String {
        read_name(&self.name)
    }

    pub fn time(&self) -> LapTime {
        LapTime { minutes: self.minutes, seconds: self.seconds, hundredths: self.hundredths }
    }

    pub fn set_time(&mut self, time: LapTime) {
        (self.minutes, self.seconds, self.hundredths) = (time.minutes, time.seconds, time.hundredths);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Winner {
    pub name: [u8; NAME_SIZE],
    pub races: i32, // that were needed to beat the Adversary
    pub difficulty: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Configuration {
    pub music_volume: i32, // from 0 to 0x10000
    pub effects_volume: i32,
    com_port: i32,
    pub difficulty: i32,
    pub uses_gamepad: i32,

    // For the games over a modem or a cable. Only the original has them.
    phone_number: [u8; PHONE_SIZE],
    modem_start: [u8; PHONE_SIZE],
    has_tone_dialing: i32,
    com_port_number: i32,
    com_port_address: i32,
    com_port_irq: i32,

    pub records: [[CircuitRecord; CIRCUITS]; CAR_TYPES],
    pub hall_of_fame: [Winner; PLACES],
    pub keys: [i32; KEYS],       // scancodes
    pub buttons: [i32; BUTTONS], // see `computer::CONTROLS`
    pub times_played: i32,
    header: [u8; HEADER_SIZE], // the start of the file. The original does not look at it
}

//--- The default values -----------------------------------------------------

/// Seconds and hundredths, for each circuit from the first car to the last one.
const DEFAULT_RECORDS: [[(i32, i32); CAR_TYPES]; CIRCUITS] = [
    [(15, 55), (14, 49), (14, 13), (13, 89), (13, 22), (11, 36)],
    [(18, 16), (17, 8), (16, 23), (15, 52), (14, 51), (13, 36)],
    [(27, 89), (25, 85), (24, 58), (24, 2), (22, 15), (20, 38)],
    [(12, 83), (12, 21), (11, 95), (11, 88), (11, 2), (10, 42)],
    [(26, 79), (26, 42), (25, 55), (24, 82), (21, 80), (19, 91)],
    [(13, 42), (12, 81), (12, 1), (11, 66), (10, 96), (9, 66)],
    [(15, 90), (14, 89), (14, 0), (13, 12), (12, 5), (10, 86)],
    [(27, 80), (26, 96), (24, 50), (22, 78), (21, 30), (19, 58)],
    [(17, 57), (16, 72), (15, 62), (14, 15), (13, 85), (13, 1)],
    [(15, 42), (14, 63), (14, 1), (13, 76), (13, 14), (11, 48)],
    [(18, 0), (16, 98), (16, 11), (15, 62), (14, 52), (13, 31)],
    [(27, 49), (25, 63), (24, 22), (23, 76), (21, 91), (20, 25)],
    [(12, 68), (12, 11), (11, 98), (11, 71), (11, 14), (10, 31)],
    [(26, 82), (26, 37), (25, 61), (24, 96), (21, 91), (19, 69)],
    [(13, 36), (12, 62), (12, 24), (11, 71), (11, 8), (9, 81)],
    [(16, 8), (14, 67), (14, 24), (13, 1), (11, 85), (10, 78)],
    [(27, 98), (26, 82), (24, 62), (22, 57), (21, 33), (19, 47)],
    [(17, 42), (16, 86), (15, 45), (13, 98), (13, 79), (12, 94)],
];

const DEFAULT_WINNERS: [&str; PLACES] = [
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
];

fn name<const N: usize>(text: &str) -> [u8; N] {
    let mut name = [0; N];
    write_name(&mut name, text);
    name
}

impl Default for Configuration {
    fn default() -> Configuration {
        let mut default = Configuration {
            music_volume: 0x8000,
            effects_volume: 0xC000,
            com_port: 0,
            difficulty: MEDIUM,
            uses_gamepad: 0,
            phone_number: [0; _],
            modem_start: name("atz"),
            has_tone_dialing: 1,
            com_port_number: 0,
            com_port_address: 0,
            com_port_irq: 0,
            records: std::array::from_fn(|car| {
                DEFAULT_RECORDS.map(|times| {
                    let (seconds, hundredths) = times[car];
                    CircuitRecord { name: name("REMEDY"), minutes: 0, seconds, hundredths }
                })
            }),
            hall_of_fame: std::array::from_fn(|i| Winner {
                name: name(DEFAULT_WINNERS[i]),
                races: 50 + 16 * i as i32,
                difficulty: MEDIUM,
            }),
            keys: [keys::A, keys::Z, keys::GREY_LEFT, keys::GREY_RIGHT, keys::LEFT_SHIFT, keys::CTRL, keys::ALT, keys::SPACE]
                .map(|key| key as i32),
            buttons: [5, 4, 1, 2, 6, 7, 8],
            times_played: 0,
            header: [0; _],
        };
        default.choose_com_port();
        default
    }
}

impl Configuration {
    /// The usual addresses of COM1 to COM4.
    fn choose_com_port(&mut self) {
        const PORTS: [(i32, i32); 4] = [(0x3F8, 4), (0x2F8, 3), (0x3E8, 4), (0x2E8, 3)];
        if let Some((address, irq)) = usize::try_from(self.com_port).ok().and_then(|port| PORTS.get(port)) {
            self.com_port_number = self.com_port;
            self.com_port_address = *address;
            self.com_port_irq = *irq;
        }
    }

    pub fn record(&self, circuit: usize, car: usize) -> &CircuitRecord {
        &self.records[car][circuit]
    }

    pub fn record_mut(&mut self, circuit: usize, car: usize) -> &mut CircuitRecord {
        &mut self.records[car][circuit]
    }
}

//--- The file ---------------------------------------------------------------

impl Configuration {
    /// The original writes a `random` number in front of it.
    pub fn write(&mut self, random: i32) -> Vec<u8> {
        self.header[HEADER_SIZE - 1] = random as u8;
        self.to_bytes()
    }

    fn to_bytes(self) -> Vec<u8> {
        let mut bytes = self.header.to_vec();
        let add = |bytes: &mut Vec<u8>, numbers: &[i32]| bytes.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
        add(&mut bytes, &[self.music_volume, self.effects_volume, self.com_port, self.difficulty, self.uses_gamepad]);
        bytes.extend(self.phone_number);
        bytes.extend(self.modem_start);
        add(&mut bytes, &[self.has_tone_dialing, self.com_port_number, self.com_port_address, self.com_port_irq]);
        for record in self.records.as_flattened() {
            bytes.extend(record.name);
            add(&mut bytes, &[record.minutes, record.seconds, record.hundredths]);
        }
        for winner in &self.hall_of_fame {
            bytes.extend(winner.name);
            add(&mut bytes, &[winner.races, winner.difficulty]);
        }
        add(&mut bytes, &self.keys);
        add(&mut bytes, &self.buttons);
        add(&mut bytes, &[self.times_played]);
        bytes
    }

    /// What a short file does not have keeps its default value. `None` if it has nothing.
    pub fn read(file: &[u8]) -> Option<Configuration> {
        if file.len() < HEADER_SIZE {
            return None;
        }
        let mut bytes = Configuration::default().to_bytes();
        let size = file.len().min(bytes.len());
        bytes[..size].copy_from_slice(&file[..size]);
        let from = &mut Reader(&bytes);
        let header = from.bytes();
        let mut config = Configuration {
            music_volume: from.number(),
            effects_volume: from.number(),
            com_port: from.number(),
            difficulty: from.number(),
            uses_gamepad: from.number(),
            phone_number: from.bytes(),
            modem_start: from.bytes(),
            has_tone_dialing: from.number(),
            com_port_number: from.number(),
            com_port_address: from.number(),
            com_port_irq: from.number(),
            records: [(); _].map(|_| {
                [(); _].map(|_| CircuitRecord {
                    name: from.bytes(),
                    minutes: from.number(),
                    seconds: from.number(),
                    hundredths: from.number(),
                })
            }),
            hall_of_fame: [(); _].map(|_| Winner { name: from.bytes(), races: from.number(), difficulty: from.number() }),
            keys: [(); _].map(|_| from.number()),
            buttons: [(); _].map(|_| from.number()),
            times_played: from.number(),
            header,
        };
        config.choose_com_port();
        Some(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_file_keeps_the_default_values() {
        let mut config = Configuration::default();
        config.keys[HORN] = 77;
        config.times_played = 3;
        let file = config.write(0x1234);
        assert_eq!((file.len(), file[7]), (2942, 0x34));
        assert_eq!(Configuration::read(&file), Some(config));
        let short = Configuration::read(&file[..2942 - 4 - 4 * BUTTONS - 2]).unwrap();
        assert_eq!((short.times_played, short.buttons, short.keys), (0, Configuration::default().buttons, config.keys));
        assert!(Configuration::read(&file[..7]).is_none());
    }
}
