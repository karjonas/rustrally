//! How the pictures and the animations are packed: like in GIF files, LZW with codes of up to 12 bits.

const MOST_BITS: u32 = 12;
const MOST_CODES: usize = 1 << MOST_BITS;

#[derive(Clone, Copy)]
pub struct Format {
    pub first_bits: u32,
    pub end_code: usize,
    pub clear_code: usize,
}

/// Of the files .BPK.
const PICTURE: Format = Format { first_bits: 9, end_code: 256, clear_code: 257 };

struct Codes<'a> {
    bytes: &'a [u8],
    position: usize, // in bits
}

impl Codes<'_> {
    /// `None` at the end of the data.
    fn next(&mut self, bits: u32) -> Option<usize> {
        let end = self.position + bits as usize;
        let bytes = self.bytes.get(self.position / 8..end.div_ceil(8))?;
        let value = bytes.iter().rev().fold(0, |value, byte| value << 8 | *byte as usize);
        let code = value >> (self.position % 8) & ((1 << bits) - 1);
        self.position = end;
        Some(code)
    }
}

/// Skips `start` bytes of the unpacked data and returns the next ones, at most `most`. Fewer if the
/// data ends or is damaged.
///
pub fn unpack(packed: &[u8], format: Format, start: usize, most: usize) -> Vec<u8> {
    unpack_codes(&mut Codes { bytes: packed, position: 0 }, format, start, most)
}

/// Every code above the first ones stands for the string of another code and one more byte.
fn unpack_codes(codes: &mut Codes, format: Format, start: usize, most: usize) -> Vec<u8> {
    let first_free = format.end_code.max(format.clear_code) + 1;
    let end = start.saturating_add(most);
    let mut strings = [(0, 0); MOST_CODES]; // the code before, and the last byte
    let mut string = Vec::new(); // backwards
    let mut unpacked = Vec::new();
    let (mut bits, mut next_free) = (format.first_bits, first_free);
    let (mut previous, mut first_byte) = (0, 0); // the code before, and the first byte of its string
    let mut is_cleared = false;
    let mut skipped = 0;

    while skipped + unpacked.len() < end {
        let Some(code) = codes.next(bits) else { break };
        if code == format.end_code {
            break;
        }
        if code == format.clear_code {
            (bits, next_free, is_cleared) = (format.first_bits, first_free, true);
            continue;
        }
        string.clear();
        if is_cleared {
            is_cleared = false;
            first_byte = if code < first_free { code as u8 } else { 0 };
            previous = first_byte as usize;
            string.push(first_byte);
        } else {
            let mut rest = code;
            if code >= next_free {
                if code > next_free {
                    break; // damaged
                }
                string.push(first_byte); // the one that is made just now
                rest = previous;
            }
            while rest >= first_free {
                let (before, last) = strings[rest];
                string.push(last);
                rest = before;
            }
            string.push(rest as u8);
            if next_free < 1 << bits {
                strings[next_free] = (previous, rest as u8);
                next_free += 1;
                previous = code;
                first_byte = rest as u8;
            }
            if next_free == 1 << bits && bits < MOST_BITS {
                bits += 1;
            }
        }
        let hidden = string.len().min(start - skipped);
        skipped += hidden;
        unpacked.extend(string.iter().rev().skip(hidden));
    }
    unpacked.truncate(most);
    unpacked
}

fn turn_bits(bytes: &mut [u8]) {
    bytes.iter_mut().for_each(|byte| *byte = byte.rotate_right(3));
}

/// A part of a file .BPK, where also the bits of every byte are turned.
pub fn unpack_picture(packed: &[u8], start: usize, most: usize) -> Vec<u8> {
    let mut bytes = unpack(packed, PICTURE, start, most);
    turn_bits(&mut bytes);
    bytes
}

/// A film: several pictures in one file, each packed for itself. What one of them does not have is 0.
pub fn unpack_film(mut packed: &[u8], size: usize) -> Vec<u8> {
    let mut pictures = Vec::new();
    while !packed.is_empty() {
        let mut codes = Codes { bytes: packed, position: 0 };
        let mut picture = unpack_codes(&mut codes, PICTURE, 0, usize::MAX); // up to its end code
        if codes.position == 0 {
            break; // too short for anything
        }
        picture.resize(size, 0);
        pictures.extend(picture);
        packed = &packed[codes.position.div_ceil(8)..];
        while let [0, rest @ ..] = packed {
            packed = rest; // some have one more byte, and no picture starts with 0
        }
    }
    turn_bits(&mut pictures);
    pictures
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(codes: &[usize]) -> Vec<u8> {
        let mut bits = codes.iter().flat_map(|code| (0..9).map(move |bit| (code >> bit & 1) as u8)).collect::<Vec<_>>();
        bits.resize(bits.len().next_multiple_of(8), 0);
        bits.chunks(8).map(|bits| bits.iter().rev().fold(0, |byte, bit| byte << 1 | bit)).collect()
    }

    #[test]
    fn strings_are_made_while_unpacking() {
        // 258 is used in the step that makes it.
        let packed = pack(&[257, 7, 258, 258, 9, 256, 1]);
        assert_eq!(unpack(&packed, PICTURE, 0, 100), [7, 7, 7, 7, 7, 9]);
        assert_eq!(unpack(&packed, PICTURE, 4, 1), [7]);
        assert_eq!(unpack(&packed, PICTURE, 5, 100), [9]);
        assert_eq!(unpack(&packed, PICTURE, 50, 100), []);
    }

    #[test]
    fn damaged_data_ends_early() {
        assert_eq!(unpack(&pack(&[257, 7, 400, 8, 256]), PICTURE, 0, 100), [7]);
        assert_eq!(unpack(&pack(&[257, 7])[..2], PICTURE, 0, 100), []);
        assert_eq!(unpack(&[], PICTURE, 0, 100), []);
    }

    #[test]
    fn the_pictures_of_a_film_follow_each_other() {
        let mut packed = pack(&[257, 8, 16, 24, 256]);
        packed.push(0);
        packed.extend(pack(&[257, 32, 256]));
        assert_eq!(unpack_film(&packed, 4), [1, 2, 3, 0, 4, 0, 0, 0]);
        assert_eq!(unpack_film(&[1], 4), []);
    }
}
