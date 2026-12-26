//! Plays a module of Scream Tracker 3. Only the effects that the songs of the game use are there:
//! A B C D E F G H K O Q T and SDx.

use super::voice::{Sample, VoicePair};
use std::sync::Arc;

pub const CHANNELS: usize = 32;
pub const ROWS: usize = 64;
pub const ORDER_SKIP: u8 = 254; // "++" and "--" separate the parts of a song
const NOTE_NONE: u8 = 255;
const NOTE_CUT: u8 = 254;
const VOLUME_NONE: u8 = 255;
const LOUDEST: i32 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub note: u8,
    pub instrument: u8,
    pub volume: u8,
    pub effect: u8, // 1 is the effect A
    pub param: u8,
}

impl Cell {
    pub const EMPTY: Cell = Cell { note: NOTE_NONE, instrument: 0, volume: VOLUME_NONE, effect: 0, param: 0 };

    fn letter(&self) -> u8 {
        self.effect.wrapping_add(b'@')
    }
}

/// What the file has.
pub struct Module {
    pub orders: Vec<u8>, // the patterns that follow each other
    pub samples: Vec<Arc<Sample>>,
    pub patterns: Vec<[[Cell; CHANNELS]; ROWS]>,
    pub global_volume: i32,
    pub first_speed: i32,
    pub first_tempo: i32,
    pub pans: [Option<i32>; CHANNELS], // none: the channel is not used
}

/// What a row can change for all the channels.
struct Flow {
    speed: i32, // ticks of a row
    tempo: i32,
    next_order: Option<usize>, // jumps
    next_row: Option<usize>,
    rate: i32, // of the output, in Hz
}

#[derive(Default)]
struct Channel {
    sample: Option<Arc<Sample>>,
    period: i32,
    target_period: i32,
    volume: i32,
    pan: i32,
    last_param: i32, // shared by most effects, as in Scream Tracker 3
    slide_speed: i32,
    vibrato_speed: i32,
    vibrato_depth: i32,
    vibrato_position: i32,
    offset: usize,
    retrigger_count: i32,
    voices: VoicePair,
}

pub struct Song {
    module: Module,
    is_playing: bool,
    order: usize,
    row: usize,
    tick: i32,
    flow: Flow,
    frames_left: usize, // until the next tick
    channels: [Channel; CHANNELS],
}

//--- A channel --------------------------------------------------------------

/// `None` for notes that do not exist.
fn period_of(note: u8, sample: &Sample) -> Option<i32> {
    const PERIODS: [i64; 12] = [1712, 1616, 1524, 1440, 1356, 1280, 1208, 1140, 1076, 1016, 960, 907];
    let period = PERIODS.get(note as usize & 15)?;
    let period = (8363 * 16 * period / (1 << (note >> 4))).checked_div(sample.middle_c as i64)?;
    (period != 0).then_some(period as i32)
}

impl Channel {
    fn start_note(&mut self, module: &Module, cell: &Cell) {
        if let Some(sample) = (cell.instrument as usize).checked_sub(1).and_then(|number| module.samples.get(number)) {
            self.volume = sample.volume;
            self.sample = Some(sample.clone());
        }
        if cell.note == NOTE_CUT {
            self.voices.stop();
        } else if cell.note != NOTE_NONE
            && let Some(period) = self.sample.as_ref().and_then(|sample| period_of(cell.note, sample))
        {
            self.target_period = period;
            if cell.letter() != b'G' || self.voices.playing.sample().is_none() {
                if cell.letter() == b'O' && cell.param != 0 {
                    self.offset = cell.param as usize * 256;
                }
                self.period = period;
                self.vibrato_position = 0;
                self.retrigger_count = 0;
                self.voices.start(self.sample.as_ref(), if cell.letter() == b'O' { self.offset } else { 0 });
            }
        }
        if cell.volume as i32 <= LOUDEST {
            self.volume = cell.volume as i32;
        }
    }

    fn slide_volume(&mut self, param: i32, tick: i32) {
        let (up, down) = (param >> 4, param & 15);
        if down == 15 && up != 0 {
            // Fine slides, only once per row.
            if tick == 0 {
                self.volume += up;
            }
        } else if up == 15 && down != 0 {
            if tick == 0 {
                self.volume -= down;
            }
        } else if tick != 0 || down == 15 || up == 15 {
            // The fastest slides also run on the first tick.
            self.volume += if down != 0 { -down } else { up };
        }
        self.volume = self.volume.clamp(0, LOUDEST);
    }

    fn slide_period(&mut self, amount: i32) {
        if self.period != 0 {
            self.period = (self.period + amount).clamp(64, 32767);
        }
    }

    fn slide_pitch(&mut self, param: i32, tick: i32, sign: i32) {
        match param {
            0xF0.. if tick == 0 => self.slide_period(sign * (param & 15) * 4), // fine
            0xE0..0xF0 if tick == 0 => self.slide_period(sign * (param & 15)), // extra fine
            0xE0.. => (),
            _ if tick != 0 => self.slide_period(sign * param * 4),
            _ => (),
        }
    }

    fn slide_to_note(&mut self) {
        let speed = self.slide_speed * 4;
        if self.period < self.target_period {
            self.period = (self.period + speed).min(self.target_period);
        } else if self.target_period != 0 {
            self.period = (self.period - speed).max(self.target_period);
        }
    }

    fn retrigger(&mut self, param: i32) {
        const ADD: [i32; 16] = [0, -1, -2, -4, -8, -16, 0, 0, 0, 1, 2, 4, 8, 16, 0, 0];
        let (change, interval) = (param >> 4, param & 15);
        if interval == 0 {
            return;
        }
        self.retrigger_count += 1;
        if self.retrigger_count <= interval {
            return;
        }
        self.retrigger_count = 1;
        let volume = match change {
            6 => self.volume * 2 / 3,
            7 => self.volume / 2,
            14 => self.volume * 3 / 2,
            15 => self.volume * 2,
            _ => self.volume + ADD[change as usize],
        };
        self.volume = volume.clamp(0, LOUDEST);
        self.voices.start(self.sample.as_ref(), 0);
    }

    /// Returns what it adds to the period.
    fn vibrato(&mut self) -> i32 {
        const ANGLE: f64 = std::f64::consts::PI / 32.0;
        let delta = (libm::sin(self.vibrato_position as f64 * ANGLE) * 255.0 * self.vibrato_depth as f64) as i32 / 32;
        self.vibrato_position = (self.vibrato_position + self.vibrato_speed) & 63;
        delta
    }

    /// What an effect sets on the first tick of a row.
    fn start_effect(&mut self, cell: &Cell, flow: &mut Flow) {
        let param = cell.param as i32;
        if param != 0 {
            self.last_param = param;
        }
        match cell.letter() {
            b'A' if param != 0 => flow.speed = param,
            b'B' => flow.next_order = Some(param as usize),
            b'C' => flow.next_row = Some(((param >> 4) * 10 + (param & 15)) as usize),
            b'G' if param != 0 => self.slide_speed = param,
            b'H' => {
                if param >> 4 != 0 {
                    self.vibrato_speed = param >> 4;
                }
                if param & 15 != 0 {
                    self.vibrato_depth = param & 15;
                }
            }
            b'T' if param > 32 => flow.tempo = param,
            _ => (),
        }
    }

    fn tick(&mut self, module: &Module, flow: &mut Flow, cell: &Cell, tick: i32) {
        let is_delayed = cell.letter() == b'S' && cell.param >> 4 == 0xD;
        if tick == if is_delayed { cell.param as i32 & 15 } else { 0 } {
            self.start_note(module, cell);
        }
        if tick == 0 {
            self.start_effect(cell, flow);
        }
        let param = if cell.param != 0 { cell.param as i32 } else { self.last_param };
        let mut vibrato = 0;
        match cell.letter() {
            b'D' => self.slide_volume(param, tick),
            b'E' => self.slide_pitch(param, tick, 1),
            b'F' => self.slide_pitch(param, tick, -1),
            b'G' if tick != 0 => self.slide_to_note(),
            // K is a volume slide on top of the vibrato.
            effect @ (b'H' | b'K') => {
                if effect == b'K' {
                    self.slide_volume(param, tick);
                }
                if tick != 0 {
                    vibrato = self.vibrato();
                }
            }
            b'Q' => self.retrigger(param),
            _ => (),
        }
        if self.voices.playing.sample().is_some() && self.period != 0 {
            let volume = (self.volume as f64 / 64.0 * module.global_volume as f64 / 64.0) as f32;
            let period = (self.period + vibrato).clamp(64, 32767);
            self.voices.playing.set_frequency(14317056.0 / period as f64, flow.rate);
            self.voices.playing.set_volume(volume, self.pan);
        }
    }
}

//--- The song ---------------------------------------------------------------

impl Song {
    pub fn new(module: Module, rate: i32) -> Song {
        let flow = Flow { speed: module.first_speed, tempo: module.first_tempo, next_order: None, next_row: None, rate };
        let channels = std::array::from_fn(|i| Channel { pan: module.pans[i].unwrap_or(-1), ..Channel::default() });
        Song { module, is_playing: false, order: 0, row: 0, tick: 0, flow, frames_left: 0, channels }
    }

    /// The place in the list of patterns.
    pub fn position(&self) -> usize {
        self.order
    }

    /// At the position that was set before.
    pub fn start(&mut self) {
        self.is_playing = true;
        (self.flow.speed, self.flow.tempo) = (self.module.first_speed, self.module.first_tempo);
        self.go_to(self.order);
    }

    pub fn stop(&mut self) {
        self.go_to(0);
        self.is_playing = false;
    }

    pub fn go_to(&mut self, order: usize) {
        self.channels.iter_mut().for_each(|channel| channel.voices.stop());
        (self.row, self.tick, self.frames_left) = (0, 0, 0);
        (self.flow.next_order, self.flow.next_row) = (None, None);
        self.is_playing &= self.find_order(order);
    }

    /// Moves to the next one that has a pattern. Returns whether there is one.
    fn find_order(&mut self, order: usize) -> bool {
        let orders = &self.module.orders;
        let first = if order < orders.len() { order } else { 0 };
        let found = (first..orders.len()).chain(0..first).find(|order| orders[*order] < ORDER_SKIP);
        self.order = found.unwrap_or(self.order);
        found.is_some()
    }

    fn next_tick(&mut self) {
        let pattern = self.module.patterns.get(self.module.orders[self.order] as usize);
        let row = pattern.map_or(&[Cell::EMPTY; CHANNELS], |pattern| &pattern[self.row]);
        for (i, channel) in self.channels.iter_mut().enumerate() {
            if self.module.pans[i].is_some() {
                channel.tick(&self.module, &mut self.flow, &row[i], self.tick);
            }
        }
        self.tick += 1;
        if self.tick >= self.flow.speed {
            self.tick = 0;
            self.next_row();
        }
    }

    fn next_row(&mut self) {
        let (order, row) = (self.flow.next_order.take(), self.flow.next_row.take());
        if order.is_some() || row.is_some() {
            self.find_order(order.unwrap_or(self.order + 1));
            self.row = row.filter(|row| *row < ROWS).unwrap_or(0);
        } else if self.row + 1 < ROWS {
            self.row += 1;
        } else {
            self.row = 0;
            self.find_order(self.order + 1);
        }
    }

    /// Adds to `output`, left and right in turns.
    pub fn mix(&mut self, mut output: &mut [f32], gain: f32) {
        while !output.is_empty() {
            if self.frames_left == 0 {
                if self.is_playing {
                    self.next_tick();
                }
                self.frames_left = (self.flow.rate * 5 / (2 * self.flow.tempo)) as usize;
            }
            let frames = self.frames_left.min(output.len() / 2);
            let (now, later) = output.split_at_mut(2 * frames);
            self.channels.iter_mut().for_each(|channel| channel.voices.mix(now, gain));
            self.frames_left -= frames;
            output = later;
        }
    }
}
