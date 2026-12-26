//! Pictures of the screen: as the original saves them, in the format PCX, and BMP files.

const RUN: u8 = 0xC0;
const LONGEST_RUN: usize = 63;

/// Points of the same colour are written as their number and the colour.
fn pack_line(line: &[u8], file: &mut Vec<u8>) {
    for same in line.chunk_by(|a, b| a == b).flat_map(|same| same.chunks(LONGEST_RUN)) {
        let colour = same[0];
        if same.len() > 1 || colour >= RUN {
            file.push(RUN | same.len() as u8);
        }
        file.push(colour);
    }
}

/// `palette` has red, green and blue from 0 to 255.
pub fn pcx_file(picture: &[u8], width: usize, palette: &[u8]) -> Vec<u8> {
    const HEADER_SIZE: usize = 128;
    const PALETTE_FOLLOWS: u8 = 12;
    let height = picture.len() / width;
    let mut file = vec![0; HEADER_SIZE];
    file[..4].copy_from_slice(&[10, 5, 1, 8]); // PCX, version, packed, bits of a point
    file[8..10].copy_from_slice(&(width as u16 - 1).to_le_bytes());
    file[10..12].copy_from_slice(&(height as u16 - 1).to_le_bytes());
    file[65] = 1; // one plane
    file[66..68].copy_from_slice(&(width as u16).to_le_bytes());
    file[68] = 1; // in colour
    picture.chunks_exact(width).for_each(|line| pack_line(line, &mut file));
    file.push(PALETTE_FOLLOWS);
    file.extend_from_slice(palette);
    file
}

/// `picture` has red, green and blue.
pub fn bmp_file(picture: &[[u8; 3]], width: usize) -> Vec<u8> {
    const FILE_HEADER: u32 = 14;
    const HEADER: u32 = 40;
    const PLANES_AND_BITS: u32 = 24 << 16 | 1;
    let line_size = (3 * width).next_multiple_of(4);
    let height = picture.len() / width;
    let start = FILE_HEADER + HEADER;
    let size = (line_size * height) as u32;
    let mut file = b"BM".to_vec();
    for number in [start + size, 0, start, HEADER, width as u32, height as u32, PLANES_AND_BITS, 0, size, 0, 0, 0, 0] {
        file.extend(number.to_le_bytes());
    }
    for line in picture.chunks_exact(width).rev() {
        file.extend(line.iter().flat_map(|[red, green, blue]| [blue, green, red]));
        file.resize(file.len() + line_size - 3 * width, 0);
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_points_are_counted() {
        let mut line = vec![5; 65];
        line.extend([200, 1]);
        let file = pcx_file(&line, 67, &[9, 9, 9]);
        assert_eq!(file[8..12], [66, 0, 0, 0]);
        assert_eq!(file[128..], [RUN | 63, 5, RUN | 2, 5, RUN | 1, 200, 1, 12, 9, 9, 9]);
    }
}
