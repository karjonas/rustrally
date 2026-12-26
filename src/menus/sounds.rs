//! The sounds of the menus.

use super::Menus;
use crate::race::sounds::Sound;

// Their numbers in MEN-SAM.CMF.
pub const DIFFICULTY: i32 = 1; // a voice for each of the three
pub const A_NEW_CAR: i32 = 4;
pub const SPECIAL_EVENT: i32 = 5;
pub const DUKE: i32 = 6;
pub const BRAKE: i32 = 21;
pub const CLICK_1: i32 = 22;
pub const LAUGHTER: i32 = 23;
pub const ENGINE: i32 = 24;
pub const CLICK_2: i32 = 25;
pub const CLICK_3: i32 = 26;
pub const CLICK_4: i32 = 28;
pub const WRONG: i32 = 29;
pub const ANVIL: i32 = 31;

pub const NORMAL_PITCH: i32 = 0x28000;
pub const LOW_PITCH: i32 = 0x25500;
pub const LOWER_PITCH: i32 = 0x24500;
const VOICE_PITCH: i32 = 0x24000;

pub const CHANNEL_MENU: i32 = 1;
const CHANNEL_REFUSAL: i32 = 2;
const CHANNEL_VOICE: i32 = 5;

pub const FULL_VOLUME: i32 = 0x10000;
pub const VOLUME_OF_BRIGHTNESS: i32 = 655;

impl Menus {
    fn play(&mut self, channel: i32, number: i32, pitch: i32) {
        self.computer.play(Sound::Play { channel, number, volume: self.config.effects_volume, pitch });
    }

    pub(super) fn play_click(&mut self, number: i32) {
        self.play(CHANNEL_MENU, number, NORMAL_PITCH);
    }

    pub(super) fn laugh(&mut self) {
        self.play(CHANNEL_MENU, LAUGHTER, LOWER_PITCH);
    }

    /// For a cheat.
    pub(super) fn laugh_deeply(&mut self) {
        const VOLUME: i32 = 62720;
        const PITCH: i32 = 0x1E500;
        self.computer.play(Sound::Play { channel: CHANNEL_REFUSAL, number: LAUGHTER, volume: VOLUME, pitch: PITCH });
    }

    /// The laughter when something is not possible.
    pub(super) fn refuse(&mut self) {
        self.play(CHANNEL_REFUSAL, LAUGHTER, LOW_PITCH);
    }

    pub(super) fn stop_voice(&mut self) {
        self.computer.play(Sound::Stop { channel: CHANNEL_VOICE });
    }

    pub(super) fn say(&mut self, voice: i32) {
        self.play(CHANNEL_VOICE, voice, VOICE_PITCH);
    }
}
