//! Deflate (RFC 1951), as zlib packs. NSIS 2 left out one thing: its blocks that are stored as they are lack the
//! copy of their length with all bits turned around. The usual libraries refuse them for that.

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Standard,
    Nsis,
}

struct Bits<'a> {
    bytes: &'a [u8],
    position: usize, // of the next byte
    byte: u32,
    left: u32, // bits of `byte` not read yet
}

impl Bits<'_> {
    fn bit(&mut self) -> Option<u32> {
        if self.left == 0 {
            self.byte = *self.bytes.get(self.position)? as u32;
            self.position += 1;
            self.left = 8;
        }
        let bit = self.byte & 1;
        self.byte >>= 1;
        self.left -= 1;
        Some(bit)
    }

    /// The first bit is the lowest.
    fn bits(&mut self, count: u32) -> Option<usize> {
        (0..count).try_fold(0, |value, place| Some(value | (self.bit()? as usize) << place))
    }

    /// The rest of the byte is left out.
    fn bytes(&mut self, count: usize) -> Option<&[u8]> {
        self.left = 0;
        let bytes = self.bytes.get(self.position..self.position + count)?;
        self.position += count;
        Some(bytes)
    }
}

/// The codes of each length follow each other, in the order of their symbols.
struct Code {
    counts: [usize; 16], // of each length
    symbols: Vec<usize>,
}

impl Code {
    fn new(lengths: &[usize]) -> Code {
        let mut counts = [0; 16];
        lengths.iter().for_each(|length| counts[*length] += 1);
        counts[0] = 0;
        let symbols = (1..16).flat_map(|length| (0..lengths.len()).filter(move |symbol| lengths[*symbol] == length));
        Code { counts, symbols: symbols.collect() }
    }

    fn symbol(&self, bits: &mut Bits) -> Option<usize> {
        let (mut code, mut first, mut index) = (0, 0, 0); // the first code of the length and its symbol
        for count in &self.counts[1..] {
            code |= bits.bit()? as usize;
            if code < first + count {
                return self.symbols.get(index + code - first).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

const LENGTHS: [usize; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_BITS: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DISTANCES: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193,
    12289, 16385, 24577,
];
const DISTANCE_BITS: [u32; 30] =
    [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

fn fixed_codes() -> (Code, Code) {
    let lengths: Vec<usize> =
        [(144, 8), (112, 9), (24, 7), (8, 8)].iter().flat_map(|(count, length)| vec![*length; *count]).collect();
    (Code::new(&lengths), Code::new(&[5; 30]))
}

fn dynamic_codes(bits: &mut Bits) -> Option<(Code, Code)> {
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let (letters, distances, lengths_of_lengths) = (bits.bits(5)? + 257, bits.bits(5)? + 1, bits.bits(4)? + 4);
    let mut of_lengths = [0; 19];
    for place in &ORDER[..lengths_of_lengths] {
        of_lengths[*place] = bits.bits(3)?;
    }
    let of_lengths = Code::new(&of_lengths);
    let mut lengths = Vec::new();
    while lengths.len() < letters + distances {
        let (length, repeats) = match of_lengths.symbol(bits)? {
            symbol @ 0..16 => (symbol, 1),
            16 => (*lengths.last()?, 3 + bits.bits(2)?),
            17 => (0, 3 + bits.bits(3)?),
            _ => (0, 11 + bits.bits(7)?),
        };
        lengths.extend(std::iter::repeat_n(length, repeats));
    }
    let distance_lengths = lengths.get(letters..letters + distances)?;
    Some((Code::new(&lengths[..letters]), Code::new(distance_lengths)))
}

/// `None` if the data is damaged.
pub fn inflate(packed: &[u8], variant: Variant) -> Option<Vec<u8>> {
    let mut bits = Bits { bytes: packed, position: 0, byte: 0, left: 0 };
    let mut unpacked = Vec::new();
    loop {
        let is_last = bits.bit()? == 1;
        let (letters, distances) = match bits.bits(2)? {
            0 => {
                let length = bits.bytes(2)?;
                let length = u16::from_le_bytes([length[0], length[1]]) as usize;
                if variant == Variant::Standard {
                    bits.bytes(2)?;
                }
                unpacked.extend_from_slice(bits.bytes(length)?);
                if is_last {
                    return Some(unpacked);
                }
                continue;
            }
            1 => fixed_codes(),
            2 => dynamic_codes(&mut bits)?,
            _ => return None,
        };
        loop {
            match letters.symbol(&mut bits)? {
                byte @ 0..256 => unpacked.push(byte as u8),
                256 => break,
                symbol => {
                    let index = symbol - 257;
                    let length = LENGTHS.get(index)? + bits.bits(*LENGTH_BITS.get(index)?)?;
                    let index = distances.symbol(&mut bits)?;
                    let distance = DISTANCES.get(index)? + bits.bits(*DISTANCE_BITS.get(index)?)?;
                    let start = unpacked.len().checked_sub(distance)?;
                    (start..start + length).for_each(|place| unpacked.push(unpacked[place]));
                }
            }
        }
        if is_last {
            return Some(unpacked);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_blocks_of_nsis_lack_the_second_length() {
        let standard = [0, 2, 0, 0xFD, 0xFF, b'D', b'R', 1, 1, 0, 0xFE, 0xFF, b'!'];
        let nsis = [0, 2, 0, b'D', b'R', 1, 1, 0, b'!'];
        assert_eq!(inflate(&standard, Variant::Standard).as_deref(), Some(&b"DR!"[..]));
        assert_eq!(inflate(&nsis, Variant::Nsis).as_deref(), Some(&b"DR!"[..]));
    }

    #[test]
    fn fixed_codes_as_zlib_packs_them() {
        let packed = [115, 73, 77, 44, 201, 80, 8, 74, 204, 201, 169, 212, 81, 112, 193, 193, 81, 196, 41, 67, 158, 50, 0];
        assert_eq!(inflate(&packed, Variant::Nsis), Some(b"Death Rally, Death Rally, Death Rally! ".repeat(3)));
    }

    #[test]
    fn dynamic_codes_as_zlib_packs_them() {
        let packed = [
            61, 143, 219, 17, 68, 49, 8, 66, 107, 229, 97, 255, 45, 44, 104, 238, 250, 225, 24, 129, 227, 4, 6, 73, 16, 208, 72,
            0, 6, 110, 75, 101, 175, 72, 213, 64, 157, 82, 107, 102, 194, 67, 206, 236, 74, 162, 107, 178, 40, 95, 114, 190, 80,
            0, 69, 64, 24, 30, 179, 190, 168, 61, 181, 119, 74, 227, 121, 219, 188, 209, 0, 212, 80, 208, 144, 61, 203, 63, 192,
            49, 240, 120, 95, 113, 236, 236, 19, 163, 159, 94, 66, 127, 0, 254, 147, 91, 250, 198, 14, 107, 142, 39, 105, 45,
            187, 151, 196, 103, 239, 23, 207, 184, 239, 31,
        ];
        let mut seed = 1u32;
        let letters: Vec<u8> = (0..300)
            .map(|_| {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345) & 0x7FFF_FFFF;
                b"aaaaaaaabbbbccde"[(seed >> 16) as usize % 16]
            })
            .collect();
        assert_eq!(inflate(&packed, Variant::Standard), Some(letters));
    }

    #[test]
    fn damaged_data_gives_nothing() {
        assert_eq!(inflate(&[], Variant::Nsis), None);
        assert_eq!(inflate(&[0, 9, 0, b'D'], Variant::Nsis), None); // too short
        assert_eq!(inflate(&[7], Variant::Nsis), None); // a block of the kind 3
    }
}
