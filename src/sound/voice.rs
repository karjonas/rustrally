//! What plays one sample: a note of the song or a sound of the game.

use std::sync::Arc;

const RAMP: i32 = 128; // sample frames that a volume change takes, so that it does not click
const ONE: f64 = 4294967296.0; // positions have 32 bits of fraction

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Loop {
    #[default]
    Off,
    Forward,
    Bidirectional,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    pub data: Vec<i16>, // until the end of the loop if it has one; empty if there is nothing to play
    pub loop_start: usize,
    pub loop_type: Loop,
    pub volume: i32,   // from 0 to 64
    pub pan: i32,      // 0 left, 255 right
    pub middle_c: i32, // of songs: the speed of C-4 in Hz
    pub relative: i32, // of effects: semitones
    pub finetune: i32, // of effects: 1/128 semitones
}

#[derive(Clone, Debug, Default)]
pub struct Voice {
    sample: Option<Arc<Sample>>, // none: silent
    position: i64,
    step: i64, // negative while a bidirectional loop goes backwards
    left: f32,
    right: f32,
    left_target: f32,
    right_target: f32,
    left_step: f32,
    right_step: f32,
    ramp_left: i32,
    stops_after_ramp: bool,
}

impl Voice {
    pub fn sample(&self) -> Option<&Arc<Sample>> {
        self.sample.as_ref()
    }

    /// `volume` goes from 0 to 1.
    pub fn set_volume(&mut self, volume: f32, pan: i32) {
        // Half the volume, as FMOD, and the pan splits it between both sides.
        let side = |part: i32| (volume as f64 * 0.5 * part as f64 / 255.0) as f32;
        let (left, right) = (side(255 - pan), side(pan));
        if left == self.left_target && right == self.right_target {
            return;
        }
        let step = |from: f32, to: f32| ((to as f64 - from as f64) / RAMP as f64) as f32;
        (self.left_target, self.right_target) = (left, right);
        (self.left_step, self.right_step) = (step(self.left, left), step(self.right, right));
        self.ramp_left = RAMP;
    }

    /// Of the samples, in Hz. `rate` is the one of what is mixed.
    pub fn set_frequency(&mut self, frequency: f64, rate: i32) {
        let step = (frequency / rate as f64 * ONE) as i64;
        self.step = if self.step < 0 { -step } else { step };
    }

    /// Returns whether the sample goes on.
    fn wrap_position(&mut self, sample: &Sample) -> bool {
        let (start, end) = ((sample.loop_start as i64) << 32, (sample.data.len() as i64) << 32);
        if if self.step >= 0 { self.position < end } else { self.position >= start } {
            return true;
        }
        match sample.loop_type {
            Loop::Off => return false,
            Loop::Forward => self.position = start + (self.position - start) % (end - start),
            // Reflect on the side that was crossed, as many times as needed.
            Loop::Bidirectional => {
                while self.position >= end || self.position < start {
                    self.position = 2 * (if self.position >= end { end } else { start }) - self.position - 1;
                    self.step = -self.step;
                }
            }
        }
        true
    }

    /// Returns whether it is still heard.
    fn ramp(&mut self) -> bool {
        if self.ramp_left > 0 {
            self.left += self.left_step;
            self.right += self.right_step;
            self.ramp_left -= 1;
            if self.ramp_left == 0 {
                (self.left, self.right) = (self.left_target, self.right_target);
                return !self.stops_after_ramp;
            }
        }
        true
    }

    /// Adds to `output`, left and right in turns.
    fn mix(&mut self, output: &mut [f32], gain: f32) {
        let Some(sample) = self.sample.clone() else { return };
        for [left, right] in output.as_chunks_mut().0 {
            let index = (self.position >> 32) as usize;
            let fraction = (self.position as u32 as f64 / ONE) as f32;
            let next = match sample.loop_type {
                _ if index + 1 < sample.data.len() => index + 1,
                Loop::Forward => sample.loop_start,
                _ => index,
            };
            let (a, b) = (sample.data[index] as f64, sample.data[next] as f64);
            let value = (a + (b - a) * fraction as f64) as f32 as f64;
            *left = (*left as f64 + value * self.left as f64 * gain as f64) as f32;
            *right = (*right as f64 + value * self.right as f64 * gain as f64) as f32;
            let is_heard = self.ramp();
            self.position += self.step;
            if !is_heard || !self.wrap_position(&sample) {
                self.sample = None;
                return;
            }
        }
    }
}

/// When a sound replaces another one, the old one moves to `fading` and ramps down there.
#[derive(Clone, Debug, Default)]
pub struct VoicePair {
    pub playing: Voice,
    fading: Voice,
}

impl VoicePair {
    pub fn start(&mut self, sample: Option<&Arc<Sample>>, mut offset: usize) {
        self.stop();
        let Some(sample) = sample.filter(|sample| !sample.data.is_empty()) else { return };
        if offset >= sample.data.len() {
            if sample.loop_type == Loop::Off {
                return;
            }
            offset = sample.loop_start;
        }
        self.playing.sample = Some(sample.clone());
        self.playing.position = (offset as i64) << 32;
    }

    pub fn stop(&mut self) {
        let voice = std::mem::take(&mut self.playing);
        if voice.sample.is_some() {
            self.fading = voice;
            self.fading.set_volume(0.0, 128);
            self.fading.stops_after_ramp = true;
            // Already at volume 0 there is no ramp to wait for.
            if self.fading.ramp_left == 0 {
                self.fading.sample = None;
            }
        }
    }

    pub fn mix(&mut self, output: &mut [f32], gain: f32) {
        self.playing.mix(output, gain);
        self.fading.mix(output, gain);
    }
}
