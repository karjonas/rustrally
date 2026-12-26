//! MUSICS.BPA holds two kinds of files, both scrambled:
//! - *-MUS.CMF: music, modules of Scream Tracker 3 (S3M).
//! - the rest: banks of sound effects, modules of FastTracker 2 (XM) with one sample for each
//!   instrument, no envelopes and empty patterns. The game plays their instruments directly.

use super::song::{CHANNELS, Cell, Module, ORDER_SKIP, ROWS};
use super::voice::{Loop, Sample};
use std::sync::Arc;

const MOST_SAMPLES: usize = 255;

/// Anything past the end reads as 0.
struct File(Vec<u8>);

/// A normal module, which other programs can play.
pub fn unscrambled(mut bytes: Vec<u8>) -> Vec<u8> {
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = byte.rotate_left(i as u32 % 7).wrapping_sub(109).wrapping_sub((i as u8).wrapping_mul(17));
    }
    bytes
}

impl File {
    fn byte(&self, offset: usize) -> usize {
        self.0.get(offset).copied().unwrap_or(0) as usize
    }

    fn signed_byte(&self, offset: usize) -> i32 {
        self.byte(offset) as u8 as i8 as i32
    }

    fn short(&self, offset: usize) -> usize {
        self.byte(offset) | self.byte(offset.saturating_add(1)) << 8
    }

    /// Sizes and places. The files are much smaller than what fits.
    fn long(&self, offset: usize) -> usize {
        self.short(offset) | self.short(offset.saturating_add(2)) << 16
    }

    fn has(&self, offset: usize, text: &[u8]) -> bool {
        self.0.get(offset..offset + text.len()) == Some(text)
    }
}

/// Where the samples are in a file, in samples.
struct Stored {
    offset: usize,
    has_16_bits: bool,
    length: usize,
    loop_start: usize,
    loop_end: usize,
    loop_type: Loop,
}

impl Stored {
    /// Checks the sizes against the file, and reads the samples with `read`, which gets values of 16 bits.
    fn load(&self, sample: &mut Sample, file: &File, mut read: impl FnMut(u16) -> i16) {
        let bytes = if self.has_16_bits { 2 } else { 1 };
        let length = self.length.min(file.0.len().saturating_sub(self.offset) / bytes);
        let loop_end = self.loop_end.min(length);
        let has_loop = self.loop_type != Loop::Off && self.loop_start < loop_end;
        if has_loop {
            (sample.loop_type, sample.loop_start) = (self.loop_type, self.loop_start);
        }
        let value = |i| match self.has_16_bits {
            true => file.short(self.offset + 2 * i) as u16,
            false => (file.byte(self.offset + i) as u16) << 8,
        };
        sample.data = (0..if has_loop { loop_end } else { length }).map(|i| read(value(i))).collect();
    }
}

//--- Songs ------------------------------------------------------------------

fn load_s3m_sample(file: &File, header: usize, is_signed: bool) -> Sample {
    const SAMPLE: usize = 1; // the others are instruments for AdLib
    if file.byte(header) != SAMPLE {
        return Sample::default();
    }
    let flags = file.byte(header + 31);
    let mut sample = Sample {
        volume: file.byte(header + 28).min(64) as i32,
        middle_c: (file.long(header + 32) & 0xFFFFFF) as i32,
        ..Sample::default()
    };
    let stored = Stored {
        offset: (file.byte(header + 13) << 16 | file.short(header + 14)) * 16,
        has_16_bits: flags & 4 != 0,
        length: file.long(header + 16),
        loop_start: file.long(header + 20),
        loop_end: file.long(header + 24),
        loop_type: if flags & 1 != 0 { Loop::Forward } else { Loop::Off },
    };
    let turn = if is_signed { 0 } else { 0x8000 };
    stored.load(&mut sample, file, |value| (value ^ turn) as i16);
    sample
}

fn load_s3m_pattern(file: &File, offset: usize) -> [[Cell; CHANNELS]; ROWS] {
    const HAS_NOTE: usize = 32;
    const HAS_VOLUME: usize = 64;
    const HAS_EFFECT: usize = 128;
    let mut pattern = [[Cell::EMPTY; CHANNELS]; ROWS];
    let mut position = offset + 2;
    if offset == 0 {
        return pattern;
    }
    for row in &mut pattern {
        while position < file.0.len() {
            let mut next = || {
                position += 1;
                file.byte(position - 1) as u8
            };
            let flags = next() as usize;
            if flags == 0 {
                break; // the end of the row
            }
            let cell = &mut row[flags % CHANNELS];
            if flags & HAS_NOTE != 0 {
                (cell.note, cell.instrument) = (next(), next());
            }
            if flags & HAS_VOLUME != 0 {
                cell.volume = next();
            }
            if flags & HAS_EFFECT != 0 {
                (cell.effect, cell.param) = (next(), next());
            }
        }
    }
    pattern
}

/// `None` if the file is something else.
pub fn load_song(scrambled: Vec<u8>) -> Option<Module> {
    const LEFT: i32 = 51;
    const MIDDLE: i32 = 128;
    const RIGHT: i32 = 204;
    const HEADER_SIZE: usize = 96;
    let file = &File(unscrambled(scrambled));
    if file.0.len() < HEADER_SIZE || !file.has(44, b"SCRM") {
        return None;
    }
    let orders = file.short(32);
    let instruments = HEADER_SIZE + orders;
    let patterns = instruments + 2 * file.short(34);
    let pans = patterns + 2 * file.short(36);
    let is_stereo = file.byte(51) & 0x80 != 0;
    let has_pans = file.byte(53) == 252;
    let is_signed = file.short(42) == 1;
    let load_sample = |i| Arc::new(load_s3m_sample(file, 16 * file.short(instruments + 2 * i), is_signed));
    Some(Module {
        orders: (0..orders).map(|i| file.byte(HEADER_SIZE + i) as u8).collect(),
        samples: (0..file.short(34).min(MOST_SAMPLES)).map(load_sample).collect(),
        patterns: (0..file.short(36).min(ORDER_SKIP as usize))
            .map(|i| load_s3m_pattern(file, 16 * file.short(patterns + 2 * i)))
            .collect(),
        global_volume: file.byte(48).min(64) as i32,
        first_speed: if file.byte(49) != 0 { file.byte(49) as i32 } else { 6 },
        first_tempo: if file.byte(50) > 32 { file.byte(50) as i32 } else { 125 },
        pans: std::array::from_fn(|i| {
            let (setting, pan) = (file.byte(64 + i), file.byte(pans + i));
            match setting {
                16.. => None,
                _ if has_pans && pan & 0x20 != 0 => Some((pan as i32 & 15) * 17),
                _ if !is_stereo => Some(MIDDLE),
                _ => Some(if setting & 8 != 0 { RIGHT } else { LEFT }),
            }
        }),
    })
}

//--- Effects ----------------------------------------------------------------

fn load_xm_sample(file: &File, header: usize, offset: usize) -> Sample {
    const LOOPS: [Loop; 4] = [Loop::Off, Loop::Forward, Loop::Bidirectional, Loop::Bidirectional];
    let flags = file.byte(header + 14);
    let has_16_bits = flags & 16 != 0;
    let in_samples = |bytes: usize| if has_16_bits { bytes / 2 } else { bytes };
    let mut sample = Sample {
        volume: file.byte(header + 12).min(64) as i32,
        finetune: file.signed_byte(header + 13),
        pan: file.byte(header + 15) as i32,
        relative: file.signed_byte(header + 16),
        ..Sample::default()
    };
    let loop_start = in_samples(file.long(header + 4));
    let stored = Stored {
        offset,
        has_16_bits,
        length: in_samples(file.long(header)),
        loop_start,
        loop_end: loop_start.saturating_add(in_samples(file.long(header + 8))),
        loop_type: LOOPS[flags & 3],
    };
    let mut sum = 0_u16; // only the differences are stored
    stored.load(&mut sample, file, |value| {
        sum = sum.wrapping_add(value);
        sum as i16
    });
    sample
}

/// `None` if the file is something else.
pub fn load_effects(scrambled: Vec<u8>) -> Option<Vec<Arc<Sample>>> {
    let file = &File(unscrambled(scrambled));
    if file.0.len() < 80 || !file.has(0, b"Extended Module:") {
        return None;
    }
    let mut position = 60 + file.long(60);
    for _ in 0..file.short(70) {
        position = position.saturating_add(file.long(position)).saturating_add(file.short(position.saturating_add(7)));
    }
    let load_instrument = |_| {
        let count = file.short(position.saturating_add(27));
        let header_size = file.long(position.saturating_add(29));
        let header = position.saturating_add(file.long(position));
        let mut data = header.saturating_add(count.saturating_mul(header_size));
        let used = file.byte(position.saturating_add(33)); // the effects always play the first note of the map
        let mut sample = Sample::default();
        for i in 0..count {
            if data >= file.0.len() {
                break;
            }
            let header = header + i * header_size;
            if i == used {
                sample = load_xm_sample(file, header, data);
            }
            data = data.saturating_add(file.long(header));
        }
        position = if count > 0 { data } else { header };
        Arc::new(sample)
    };
    Some((0..file.short(72).min(MOST_SAMPLES)).map(load_instrument).collect())
}
