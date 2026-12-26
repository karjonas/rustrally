//! The animations .HAF: how many pictures there are (2 bytes), the sound that starts with each one,
//! how long each one is seen, and then the pictures: the size (2 bytes) and a GIF picture with its
//! own colours.

use crate::drawing::frame::VIEW_WIDTH;
use crate::lzw::{self, Format};
use std::io::{self, Read};

pub const PICTURE_SIZE: usize = VIEW_WIDTH as usize * 120;
const PALETTE_SIZE: usize = 768;

pub struct Animation<R> {
    file: R,
    pub sounds: Vec<u8>, // 0 for none
    pub ticks: Vec<u8>,
}

#[derive(Clone)]
pub struct Picture {
    pub palette: [u8; PALETTE_SIZE],
    pub points: Vec<u8>,
}

impl Default for Picture {
    fn default() -> Picture {
        Picture { palette: [0; _], points: vec![0; PICTURE_SIZE] }
    }
}

fn read_short(file: &mut impl Read) -> io::Result<usize> {
    let mut bytes = [0; 2];
    file.read_exact(&mut bytes)?;
    Ok(u16::from_le_bytes(bytes) as usize)
}

fn read_bytes(file: &mut impl Read, count: usize) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; count];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// The packed data comes in blocks of up to 255 bytes after their length.
fn join_blocks(mut blocks: &[u8]) -> Vec<u8> {
    let mut data = Vec::new();
    while let Some((length @ 1.., rest)) = blocks.split_first() {
        let (block, rest) = rest.split_at(rest.len().min(*length as usize));
        data.extend_from_slice(block);
        blocks = rest;
    }
    data
}

impl<R: Read> Animation<R> {
    pub fn new(mut file: R) -> io::Result<Animation<R>> {
        let pictures = read_short(&mut file)?;
        let sounds = read_bytes(&mut file, pictures)?;
        let ticks = read_bytes(&mut file, pictures)?;
        Ok(Animation { file, sounds, ticks })
    }

    /// Reads the next one. `picture` is the one before, which shows through if some points are missing.
    pub fn read_picture(&mut self, picture: &mut Picture) -> io::Result<()> {
        let size = read_short(&mut self.file)?;
        let packed = read_bytes(&mut self.file, size)?;
        let (palette, rest) = packed.split_first_chunk().ok_or(io::ErrorKind::InvalidData)?;
        let (bits @ 2..=8, blocks) = rest.split_first().ok_or(io::ErrorKind::InvalidData)? else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        let clear_code = 1 << bits;
        let format = Format { first_bits: *bits as u32 + 1, end_code: clear_code + 1, clear_code };
        let points = lzw::unpack(&join_blocks(blocks), format, 0, PICTURE_SIZE);
        picture.palette = *palette;
        picture.points[..points.len()].copy_from_slice(&points);
        Ok(())
    }
}
