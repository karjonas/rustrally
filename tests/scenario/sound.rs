//! A made-up song with all the effects, made-up sounds, and what a game could do with them.

use super::Random;

//--- What happens -----------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub enum Act {
    Play { channel: i32, sound: i32, volume: i32, pitch: i32 },
    Change { channel: i32, volume: i32, pitch: i32 },
    Stop { channel: i32 },
    SetSongVolume(i32),
    SetEffectsVolume(i32),
    SetVolume(i32),
    PlaySong,
    StopSong,
    GoTo(i32),
    Nothing,
}

pub fn next_act(random: &mut Random) -> Act {
    let channel = random.below(12) - 1; // some do not exist
    let volume = if random.below(8) == 0 { 4 * random.next() - 30000 } else { 2 * random.next() };
    let pitch = 0x8000 + 12 * random.next();
    match random.below(40) {
        0..12 => Act::Play { channel, sound: random.below(12) - 1, volume, pitch },
        12..24 => Act::Change { channel, volume, pitch },
        24..28 => Act::Stop { channel },
        28 => Act::SetSongVolume(volume),
        29 => Act::SetEffectsVolume(volume),
        30 => Act::SetVolume(volume),
        31 => Act::GoTo(random.below(24) - 3),
        32 => Act::StopSong,
        33..35 => Act::PlaySong,
        _ => Act::Nothing,
    }
}

//--- The files --------------------------------------------------------------

/// As it is in the archive.
fn scramble(mut file: Vec<u8>) -> Vec<u8> {
    for (i, byte) in file.iter_mut().enumerate() {
        *byte = byte.wrapping_add((17 * i) as u8).wrapping_add(109).rotate_right(i as u32 % 7);
    }
    file
}

fn write(file: &mut [u8], at: usize, number: i32) {
    file[at..at + 4].copy_from_slice(&number.to_le_bytes());
}

fn wave(random: &mut Random, size: i32) -> Vec<u8> {
    let mut value = 0;
    let points = (0..size).map(|_| {
        value = (value + random.below(41) - 20).clamp(-128, 127);
        value as u8
    });
    points.collect()
}

/// Starts a block at a place that can be written as its sixteenth part.
fn start_block(file: &mut Vec<u8>, place: usize) {
    file.resize(file.len().next_multiple_of(16), 0);
    let start = file.len() / 16;
    file[place..place + 2].copy_from_slice(&(start as u16).to_le_bytes());
}

fn instrument(random: &mut Random) -> Vec<u8> {
    const HEADER: usize = 80;
    let has_16_bits = random.below(2);
    let length = random.below(3000);
    let mut block = vec![0; HEADER];
    block[0] = if random.below(10) == 0 { 2 } else { 1 };
    write(&mut block, 16, length);
    write(&mut block, 20, random.below(length + 10));
    write(&mut block, 24, random.below(length + 500));
    write(&mut block, 32, random.below(30000));
    block[28] = random.below(70) as u8;
    block[31] = (random.below(2) + 4 * has_16_bits) as u8;
    block.extend(wave(random, length << has_16_bits));
    block
}

fn pattern(random: &mut Random, instruments: i32) -> Vec<u8> {
    const EFFECTS: &[u8] = b"ABCDDEEFFGGHHKKOQQSTX";
    let mut block = vec![0; 2];
    for _row in 0..64 {
        for channel in (0..32).filter(|_| random.below(5) == 0).collect::<Vec<_>>() {
            let parts = random.below(8);
            if parts == 0 {
                continue;
            }
            block.push((parts << 5 | channel) as u8);
            if parts & 1 != 0 {
                block.push(match random.below(12) {
                    0 => 254,
                    1 => random.below(256) as u8,
                    _ => (random.below(8) << 4 | random.below(12)) as u8,
                });
                block.push(random.below(instruments + 3) as u8);
            }
            if parts & 2 != 0 {
                block.push(random.below(80) as u8);
            }
            if parts & 4 != 0 {
                let effect = EFFECTS[random.below(EFFECTS.len() as i32) as usize];
                let param = match (effect, random.below(5)) {
                    (b'A', _) => random.below(9),
                    (b'S', _) => 0xD0 + random.below(10),
                    (_, 0) => 0,
                    (_, 1) => 0xF0 | random.below(16),
                    (_, 2) => random.below(16) << 4 | 15,
                    _ => random.below(256),
                };
                block.extend([effect - b'@', param as u8]);
            }
        }
        block.push(0);
    }
    block
}

pub fn song_file(random: &mut Random) -> Vec<u8> {
    const HEADER: usize = 96;
    let (orders, instruments, patterns) = (1 + random.below(20), 1 + random.below(12), 1 + random.below(6));
    let mut file = vec![0; HEADER];
    file[44..48].copy_from_slice(b"SCRM");
    (file[32], file[34], file[36]) = (orders as u8, instruments as u8, patterns as u8);
    file[42] = 1 + random.below(2) as u8;
    file[48] = random.below(80) as u8;
    file[49] = random.below(12) as u8;
    file[50] = random.below(256) as u8;
    file[51] = (128 * random.below(2)) as u8;
    file[53] = if random.below(2) == 0 { 252 } else { 0 };
    for channel in 0..32 {
        let settings = if random.below(4) == 0 { 256 } else { 16 }; // from 16 on it is not used
        file[64 + channel] = random.below(settings) as u8;
    }
    for _ in 0..orders {
        file.push((if random.below(6) == 0 { 254 + random.below(2) } else { random.below(patterns + 1) }) as u8);
    }
    let places = file.len();
    file.resize(places + 2 * (instruments + patterns) as usize, 0);
    file.extend((0..32).map(|_| random.below(64) as u8));
    for i in 0..(instruments + patterns) as usize {
        start_block(&mut file, places + 2 * i);
        let is_instrument = i < instruments as usize;
        file.extend(if is_instrument { instrument(random) } else { pattern(random, instruments) });
    }
    scramble(file)
}

pub fn effects_file(random: &mut Random) -> Vec<u8> {
    const HEADER: i32 = 276;
    const SAMPLE_HEADER: usize = 40;
    let (patterns, instruments) = (random.below(3), 1 + random.below(10));
    let mut file = vec![0; 60 + HEADER as usize];
    file[..16].copy_from_slice(b"Extended Module:");
    write(&mut file, 60, HEADER);
    (file[70], file[72]) = (patterns as u8, instruments as u8);
    for _ in 0..patterns {
        let size = random.below(30);
        file.extend([9, 0, 0, 0, 0, 64, 0, size as u8, 0]);
        file.extend((0..size).map(|_| random.below(256) as u8));
    }
    for _ in 0..instruments {
        let start = file.len();
        let samples = random.below(3);
        let size = if samples == 0 { 29 } else { 263 };
        file.resize(start + size, 0);
        write(&mut file, start, size as i32);
        file[start + 27] = samples as u8;
        if samples > 0 {
            file[start + 29] = SAMPLE_HEADER as u8;
            file[start + 33] = random.below(samples + 1) as u8;
        }
        let mut waves = Vec::new();
        for _ in 0..samples {
            let length = random.below(2500);
            let mut header = [0; SAMPLE_HEADER];
            write(&mut header, 0, length);
            write(&mut header, 4, random.below(length + 20));
            write(&mut header, 8, random.below(2000));
            header[12] = random.below(70) as u8;
            header[13] = random.below(256) as u8;
            header[14] = (random.below(4) | random.below(2) << 4) as u8;
            header[15] = random.below(256) as u8;
            header[16] = (random.below(36) - 18) as u8;
            file.extend(header);
            waves.extend((0..length).map(|_| (random.below(9) - 4) as u8));
        }
        file.extend(waves);
    }
    scramble(file)
}

//--- The result -------------------------------------------------------------

pub struct Checksum(pub u64);

impl Checksum {
    pub fn add(&mut self, output: &[i16]) {
        for value in output {
            self.0 = (self.0 ^ *value as u16 as u64).wrapping_mul(0x100000001B3).rotate_left(5);
        }
    }
}
