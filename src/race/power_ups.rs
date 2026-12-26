//! What lies on the track to be picked up.

use super::Race;
use super::car::{Car, Equipment, FULL_BAR};
use super::sounds::{self, *};
use super::track::Track;
use crate::diagnostics::log;
use crate::numbers::to_int;

pub const POWER_UPS: usize = 16;
pub const SIZE: usize = 16;
const PICTURE_SIZE: usize = SIZE * SIZE;

// The small ones come and go; the big ones and the drugs are there from the start of the race.
const SMALL: usize = 12;
const FIRST_BIG: usize = 12; // two places each
const FIRST_DRUGS: usize = 14;
const MOST_SMALL_AT_ONCE: usize = 4;

const TICKS_SHOWN: i32 = 2000;
const TICKS_BLINKING: i32 = 480;
const BLINK_TICKS: i32 = 10;
const LABEL_TICKS: i32 = 140;
const MUSHROOM_TICKS: i32 = 560;

const PERCENT: i32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(i32)]
enum Kind {
    Shots = 1,
    Turbo = 2,
    SmallMoney = 3,
    Mushroom = 4,
    SmallRepair = 5,
    Drugs = 6,
    BigMoney = 7,
    BigRepair = 8,
}

const KINDS: [Kind; 8] =
    [Kind::Shots, Kind::Turbo, Kind::SmallMoney, Kind::Mushroom, Kind::SmallRepair, Kind::Drugs, Kind::BigMoney, Kind::BigRepair];

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PowerUp {
    pub x: i32, // its middle on the track, 0 if the track does not have this one
    pub y: i32,
    pub kind: i32,         // 0 while there is nothing
    pub respawn_time: i32, // ticks until it can appear again
    pub time_shown: i32,   // ticks since it appeared
    pub label_time: i32,   // ticks the label is still shown
    pub label_kind: i32,   // what was picked up
    pub repair_percentage: i32,
    pub background: [[u8; SIZE]; SIZE], // the track under it
}

//--- On the track -----------------------------------------------------------

impl PowerUp {
    fn corner(&self) -> (i32, i32) {
        (self.x - SIZE as i32 / 2, self.y - SIZE as i32 / 2)
    }

    fn line<'a>(&self, track: &'a mut Track, line: usize) -> Option<&'a mut [u8]> {
        let (x, y) = self.corner();
        let start = usize::try_from(track.offset(x, y + line as i32)).ok()?;
        track.picture.get_mut(start..start + SIZE)
    }

    fn draw(&self, track: &mut Track, pictures: &[u8]) {
        let (x, y) = self.corner();
        track.draw(&pictures[PICTURE_SIZE * (self.kind - 1) as usize..], SIZE as i32, x, y);
    }

    fn erase(&self, track: &mut Track) {
        for (number, background) in self.background.iter().enumerate() {
            if let Some(line) = self.line(track, number) {
                line.copy_from_slice(background);
            }
        }
    }

    fn place(&mut self, kind: Kind, track: &mut Track, pictures: &[u8]) {
        self.kind = kind as i32;
        for number in 0..SIZE {
            if let Some(line) = self.line(track, number) {
                self.background[number].copy_from_slice(line);
            }
        }
        self.draw(track, pictures);
        log(&format!("power-up: id={} at {},{}", self.kind, self.x, self.y));
    }

    /// What the player sees for a while when it is picked up.
    pub fn label(&self, money_of_bag: i32) -> String {
        const SMALL_MONEY: i32 = Kind::SmallMoney as i32;
        const BIG_MONEY: i32 = Kind::BigMoney as i32;
        const SMALL_REPAIR: i32 = Kind::SmallRepair as i32;
        const BIG_REPAIR: i32 = Kind::BigRepair as i32;
        match self.label_kind {
            SMALL_MONEY => format!("${money_of_bag}"),
            BIG_MONEY => format!("${}", 10 * money_of_bag),
            SMALL_REPAIR | BIG_REPAIR => format!("{}%", self.repair_percentage),
            _ => String::new(),
        }
    }

    fn take_away(&mut self) {
        self.kind = 0;
        self.time_shown = 0;
    }

    /// Whether the middle of the car touches it.
    fn touches(&self, car: &Car, car_pictures: &[u8]) -> bool {
        let dx = to_int(car.x as f64 - self.x as f64);
        let dy = to_int(car.y as f64 - self.y as f64);
        dx.abs() <= SIZE as i32
            && dy.abs() <= SIZE as i32
            && [(-2, -2), (2, -2), (-2, 2), (2, 2)].iter().any(|(x, y)| car.has_bodywork_at(car_pictures, dx + x, dy + y))
    }
}

//--- Coming and going -------------------------------------------------------

/// Counts down while there is time left; it may go below 0 for one round.
fn pass(time: &mut i32, ticks: i32) {
    *time = if *time > 0 { *time - ticks } else { 0 };
}

impl Race<'_> {
    /// Before a race.
    pub fn place_first_power_ups(&mut self) {
        for power_up in self.power_ups.iter_mut() {
            power_up.take_away();
            power_up.label_time = 0;
            power_up.label_kind = 0;
            power_up.repair_percentage = 0;
            power_up.respawn_time = self.host.random() % 50 + 100;
        }
        self.progress.power_up_wait = 350;
        if self.host.random() % 4 == 0 {
            let number = FIRST_BIG + self.host.random() as usize % 2;
            if self.power_ups[number].x > 0 {
                let kind = if self.host.random() % 2 != 0 { Kind::BigRepair } else { Kind::BigMoney };
                self.place_power_up(number, kind);
            }
        }
        // They are to be found in this race.
        if self.participants[0].drug_picked == 1 {
            let number = FIRST_DRUGS + self.host.random() as usize % 2;
            if self.power_ups[number].x > 0 {
                self.place_power_up(number, Kind::Drugs);
            }
            self.participants[0].drug_picked = 0;
        }
    }

    /// Once per picture: the small ones appear, blink and disappear.
    pub fn update_power_ups(&mut self) {
        pass(&mut self.progress.power_up_wait, self.progress.ticks_since_last_picture);
        for power_up in &mut self.power_ups[..SMALL] {
            if power_up.time_shown < TICKS_SHOWN && power_up.kind != 0 {
                power_up.time_shown += self.progress.ticks_since_last_picture;
            }
        }
        if self.progress.power_up_wait == 0 && !self.progress.is_finished {
            self.place_small_power_ups();
        }
        for number in 0..SMALL {
            self.update_small_power_up(number);
        }
    }

    fn place_power_up(&mut self, number: usize, kind: Kind) {
        self.power_ups[number].place(kind, self.track, &self.pictures.power_ups);
    }

    /// Looks at all the places, in any order, and fills those that have been empty for long enough.
    fn place_small_power_ups(&mut self) {
        let mut was_looked_at = [false; SMALL];
        let mut on_track = self.power_ups[..SMALL].iter().filter(|power_up| power_up.kind > 0).count();
        for _ in 0..SMALL {
            let number = loop {
                let number = self.host.random() as usize % SMALL;
                if !was_looked_at[number] {
                    break number;
                }
            };
            was_looked_at[number] = true;
            let power_up = &mut self.power_ups[number];
            pass(&mut power_up.respawn_time, self.progress.ticks_since_last_picture);
            let is_free = power_up.kind == 0 && power_up.x > 0 && power_up.respawn_time == 0;
            if is_free && on_track < MOST_SMALL_AT_ONCE {
                let kind = self.choose_small_power_up();
                self.place_power_up(number, kind);
                on_track += 1;
            }
        }
    }

    fn choose_small_power_up(&mut self) -> Kind {
        let number = self.host.random() % 100;
        if self.only_mushrooms {
            return Kind::Mushroom;
        }
        if self.equipment[self.player].use_weapons != 0 {
            return match number {
                0..30 => Kind::Shots,
                30..65 => Kind::Turbo,
                65..80 => Kind::SmallMoney,
                80..85 => Kind::Mushroom,
                _ => Kind::SmallRepair,
            };
        }
        match number {
            0..45 => Kind::Turbo,
            45..80 => Kind::SmallMoney,
            80..90 => Kind::Mushroom,
            _ => Kind::SmallRepair,
        }
    }

    /// It blinks before it disappears.
    fn update_small_power_up(&mut self, number: usize) {
        let power_up = &mut self.power_ups[number];
        let time = power_up.time_shown;
        if time >= TICKS_SHOWN {
            power_up.erase(self.track);
            power_up.take_away();
            self.progress.power_up_wait = 280;
            power_up.respawn_time = self.host.random() % 200 + 300;
        } else if time > TICKS_SHOWN - TICKS_BLINKING && time % BLINK_TICKS != 0 {
            if time / BLINK_TICKS % 2 != 0 {
                power_up.draw(self.track, &self.pictures.power_ups);
            } else {
                power_up.erase(self.track);
            }
        }
    }
}

//--- Picking up -------------------------------------------------------------

fn fill(bar: &mut i32, percentage: i32) {
    *bar = (*bar + percentage * PERCENT).min(FULL_BAR);
}

impl PowerUp {
    fn repair(&mut self, equipment: &mut Equipment, percentage: i32) {
        self.repair_percentage = percentage; // for the label
        fill(&mut equipment.damage_bar, percentage);
    }
}

impl Race<'_> {
    pub fn pick_up_power_ups(&mut self, index: usize) {
        for number in 0..POWER_UPS {
            let power_up = &self.power_ups[number];
            if power_up.kind <= 0 || !power_up.touches(&self.cars[index], &self.pictures.cars) {
                continue;
            }
            if let Some(volume) = self.volume_from(index, EVENT_VOLUME) {
                let channel = if index == self.player { CHANNEL_MINE } else { CHANNEL_OTHER_CARS };
                self.play(channel, sounds::MINE, volume, LOW_PITCH);
            }
            self.power_ups[number].erase(self.track);
            self.use_power_up(number, index);
            let power_up = &mut self.power_ups[number];
            power_up.label_time = LABEL_TICKS;
            power_up.label_kind = power_up.kind;
            power_up.take_away();
            self.progress.power_up_wait = 240;
            power_up.respawn_time = self.host.random() % 150 + 200;
        }
    }

    fn use_power_up(&mut self, number: usize, index: usize) {
        let power_up = &mut self.power_ups[number];
        let equipment = &mut self.equipment[index];
        let is_player = index == self.player;
        match KINDS[power_up.kind as usize - 1] {
            Kind::Shots => fill(&mut equipment.weapons_bar, 30),
            Kind::Turbo => fill(&mut equipment.turbo_bar, 15),
            Kind::SmallMoney => equipment.money_picked += 1,
            Kind::BigMoney => equipment.money_picked += 10,
            Kind::SmallRepair => power_up.repair(equipment, self.host.random() % 4 + 2),
            Kind::BigRepair => power_up.repair(equipment, 20),
            Kind::Mushroom => {
                self.cars[index].mushroom_time = MUSHROOM_TICKS;
                if is_player {
                    self.play_voice(sounds::MUSHROOM);
                }
            }
            Kind::Drugs => {
                if is_player {
                    self.participants[0].drug_picked = 1;
                }
            }
        }
    }
}
