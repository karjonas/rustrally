//! The sounds that a race asks for.

use super::Race;
use crate::numbers::to_int;

/// They have fixed channels.
pub const CHANNEL_ENGINE: i32 = 1;
pub const CHANNEL_VOICE: i32 = 2;
pub const CHANNEL_PEDESTRIAN: i32 = 3;
pub const CHANNEL_MINE: i32 = 4;
pub const CHANNEL_HIT: i32 = 5;
pub const CHANNEL_SKID: i32 = 6;
pub const CHANNEL_GUN: i32 = 9;
pub const CHANNEL_OTHER_CARS: i32 = 10;
pub const CHANNEL_HORN: i32 = 11; // and the three behind it, one for each car
pub const CHANNELS: i32 = 14;

pub const FULL_VOLUME: i32 = 0x10000;
pub const EVENT_VOLUME: i32 = 0x9000;
const LOST_PER_POINT: i32 = 75;
const QUIETEST: i32 = 4096;

pub const LOW_PITCH: i32 = 0x21000;
pub const NORMAL_PITCH: i32 = 0x28000;
pub const VOICE_PITCH: i32 = 0x50000;

// Their numbers in GEN-EFE.CMF.
pub const CRITICAL_DAMAGE: i32 = 1;
pub const FINAL_LAP: i32 = 2;
pub const GET_READY: i32 = 3;
pub const LAP_RECORD: i32 = 4;
pub const RACE_OVER: i32 = 5;
pub const MUSHROOM: i32 = 6;
pub const FIRST_SCREAM: i32 = 7; // of three
pub const HIT_21: i32 = 10;
pub const HIT_02: i32 = 11;
pub const METAL: i32 = 13;
pub const GLASS: i32 = 15;
pub const HIT_31: i32 = 16;
pub const MONSTER: i32 = 17; // while a message flies in
pub const MINE: i32 = 18; // also when something is picked up
pub const FIRST_SHOT: i32 = 19; // of two
pub const EXPLOSION: i32 = 21;
pub const LAPPED: i32 = 22;
pub const MINE_EXPLOSION: i32 = 23;
pub const FIRST_ENGINE: i32 = 25; // one for each type of car
pub const HAIL_TO_THE_KING: i32 = 31;
pub const THIS_SUCKS: i32 = 32;
pub const HORN: i32 = 33;
pub const HORN_2: i32 = 34;
pub const BRAKES: i32 = 37;
pub const BEEP: i32 = 44;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Play { channel: i32, number: i32, volume: i32, pitch: i32 },
    Change { channel: i32, volume: i32, pitch: i32 },
    Stop { channel: i32 },
}

impl Race<'_> {
    /// How loud the player hears what happens to this car: `EVENT_VOLUME` for the own car, less the
    /// further away another one is, and `None` if it is too far. `loudest` is the volume at no distance.
    pub(super) fn volume_from(&self, index: usize, loudest: i32) -> Option<i32> {
        if index == self.player {
            return Some(EVENT_VOLUME);
        }
        let (car, player) = (&self.cars[index], &self.cars[self.player]);
        let dx = to_int(car.x as f64 - player.x as f64);
        let dy = to_int(car.y as f64 - player.y as f64);
        let volume = loudest - LOST_PER_POINT * to_int(((dx * dx + dy * dy) as f64).sqrt());
        (volume > QUIETEST).then_some(volume)
    }

    pub fn play(&mut self, channel: i32, number: i32, volume: i32, pitch: i32) {
        self.host.play(Sound::Play { channel, number, volume, pitch });
    }

    pub(super) fn stop(&mut self, channel: i32) {
        self.host.play(Sound::Stop { channel });
    }

    pub fn play_voice(&mut self, number: i32) {
        self.play(CHANNEL_VOICE, number, FULL_VOLUME, VOICE_PITCH);
    }
}
