//! The song and the sounds of the game.

pub mod files;
pub mod song;
pub mod voice;

use song::{Module, Song};
use std::sync::Arc;
use voice::{Sample, VoicePair};

pub const CHANNELS: usize = 64;
pub const FULL_VOLUME: i32 = 0x10000;

pub const CLASSIC_RATE: i32 = 44100;
const BUFFER: usize = 1024; // sample frames that are mixed at once

/// The volumes go from 0 to 256, like in the original.
pub struct Player {
    rate: i32, // sample frames in a second
    song: Option<Song>,
    effects: Vec<Arc<Sample>>,
    channels: [VoicePair; CHANNELS], // one sound plays in each
    song_volume: i32,                // these two are settings of the player
    effects_volume: i32,
    volume: i32, // of everything, to fade
}

impl Player {
    pub fn new(rate: i32) -> Player {
        Player {
            rate,
            song: None,
            effects: Vec::new(),
            channels: std::array::from_fn(|_| VoicePair::default()),
            song_volume: 255,
            effects_volume: 255,
            volume: 255,
        }
    }
}

/// From `FULL_VOLUME` and the like.
fn level_of(volume: i32) -> i32 {
    (volume >> 8).clamp(0, 256)
}

impl Player {
    /// Everything that was there before stops.
    pub fn load(&mut self, song: Option<Module>, effects: Vec<Arc<Sample>>) {
        self.free();
        self.song = song.map(|song| Song::new(song, self.rate));
        self.effects = effects;
        self.volume = 255;
    }

    pub fn free(&mut self) {
        self.channels.fill_with(VoicePair::default);
        self.song = None;
        self.effects.clear();
    }

    /// Writes the next sample frames, left and right in turns.
    pub fn mix(&mut self, output: &mut [i16]) {
        let song_gain = ((self.volume * self.song_volume) >> 9) as f32 / 256.0;
        let effects_gain = ((self.volume * self.effects_volume) >> 8) as f32 / 256.0;
        for output in output.chunks_mut(2 * BUFFER) {
            let mix = &mut [0.0; 2 * BUFFER][..output.len()];
            if let Some(song) = &mut self.song {
                song.mix(mix, song_gain);
            }
            self.channels.iter_mut().for_each(|channel| channel.mix(mix, effects_gain));
            for (output, value) in output.iter_mut().zip(mix) {
                *output = *value as i16;
            }
        }
    }

    //--- The song

    pub fn play_song(&mut self) {
        if let Some(song) = &mut self.song {
            song.start();
        }
    }

    pub fn stop_song(&mut self) {
        if let Some(song) = &mut self.song {
            song.stop();
        }
    }

    /// The parts of a song follow each other in one list. This is the place in it.
    pub fn song_position(&self) -> i32 {
        self.song.as_ref().map_or(0, |song| song.position() as i32)
    }

    pub fn set_song_position(&mut self, position: i32) {
        if let Some(song) = &mut self.song {
            song.go_to(position.max(0) as usize);
        }
    }

    //--- Volumes

    pub fn set_song_volume(&mut self, volume: i32) {
        self.song_volume = level_of(volume);
    }

    pub fn set_effects_volume(&mut self, volume: i32) {
        self.effects_volume = level_of(volume);
    }

    pub fn set_volume(&mut self, volume: i32) {
        self.volume = level_of(volume);
    }

    //--- The sounds of the game

    fn channel(&mut self, number: i32) -> Option<&mut VoicePair> {
        self.channels.get_mut(usize::try_from(number).ok()?.checked_sub(1)?)
    }

    /// Channels and sounds are numbered from 1.
    pub fn play(&mut self, channel: i32, sound: i32, volume: i32, pitch: i32) {
        let sample = usize::try_from(sound - 1).ok().and_then(|sound| self.effects.get(sound)).cloned();
        if let Some(voices) = self.channel(channel) {
            voices.start(sample.as_ref(), 0);
        }
        self.change(channel, volume, pitch);
    }

    /// While it plays. 65536 units of pitch are 6 semitones.
    pub fn change(&mut self, channel: i32, volume: i32, pitch: i32) {
        let rate = self.rate;
        let Some(voice) = self.channel(channel).map(|voices| &mut voices.playing) else { return };
        let Some(sample) = voice.sample().cloned() else { return };
        let note = pitch as f64 / 65536.0 * 6.0 + 46.0 + sample.relative as f64 + sample.finetune as f64 / 128.0;
        voice.set_frequency(8363.0 * libm::pow(2.0, (note - 48.0) / 12.0), rate);
        voice.set_volume((volume >> 10).clamp(0, 64) as f32 / 64.0, sample.pan);
    }

    pub fn stop(&mut self, channel: i32) {
        if let Some(voices) = self.channel(channel) {
            voices.stop();
        }
    }
}
