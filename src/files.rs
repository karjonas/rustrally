//! The files of the original game. They are in archives, most of them packed.

use crate::lzw::unpack_picture;

pub trait Files {
    /// As it is in the archive.
    fn read(&mut self, archive: &str, file: &str) -> Vec<u8>;

    /// What is at `start` of the unpacked file. Bytes that it does not have are 0.
    fn unpacked(&mut self, packed: &[u8], start: usize, size: usize) -> Vec<u8> {
        let mut bytes = unpack_picture(packed, start, size);
        bytes.resize(size, 0);
        bytes
    }

    fn picture(&mut self, archive: &str, file: &str, size: usize) -> Vec<u8> {
        let packed = self.read(archive, file);
        self.unpacked(&packed, 0, size)
    }
}

/// Numbers of 32 bits.
pub fn numbers(bytes: &[u8]) -> Vec<i32> {
    bytes.as_chunks().0.iter().map(|bytes| i32::from_le_bytes(*bytes)).collect()
}

/// A table with a known size. What the file does not have is 0.
pub fn table<T: Copy + Default, const N: usize>(values: &[T]) -> [T; N] {
    std::array::from_fn(|i| values.get(i).copied().unwrap_or_default())
}

/// Takes one value after the other from the bytes of a file. What it does not have is 0.
pub struct Reader<'a>(pub &'a [u8]);

impl Reader<'_> {
    pub fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let (bytes, rest) = self.0.split_at(N.min(self.0.len()));
        self.0 = rest;
        table(bytes)
    }

    pub fn number(&mut self) -> i32 {
        i32::from_le_bytes(self.bytes())
    }
}
