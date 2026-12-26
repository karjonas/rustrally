//! The picture behind the launcher: the background of the menus, from the files of the game. The logo of Rust Rally
//! covers its band at the top (see logo.rs).

use rustrally::archive::read_file;
use rustrally::lzw::unpack_picture;
use rustrally::menus::wide;
use std::path::Path;

pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 480;
pub type Rgb = [u8; 3];

/// `WIDTH` × `HEIGHT` points, and what it needs to go on beside them in a wide window, like the menus of the game.
pub struct Backdrop {
    picture: Vec<Rgb>,
    edges: Vec<u8>, // see menus/wide.rs
    palette: Vec<Rgb>,
}

impl Backdrop {
    /// Also left and right of the picture.
    pub fn colour(&self, x: isize, y: usize) -> Rgb {
        match x {
            0..640 => self.picture[y * WIDTH + x as usize],
            _ => self.palette[wide::beside(&self.edges, x, y) as usize],
        }
    }
}

impl std::fmt::Debug for Backdrop {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("Backdrop")
    }
}

/// None if the files are not there or not as expected.
pub fn load(folder: &Path) -> Option<Backdrop> {
    let archive = folder.join("MENU.BPA");
    let palette = read_file(&archive, "MENU.PAL").ok()?;
    let packed = read_file(&archive, "MENUBG5.BPK").ok()?;
    let points = unpack_picture(&packed, 0, WIDTH * HEIGHT);
    if palette.len() < 768 || points.len() < WIDTH * HEIGHT {
        return None;
    }
    let palette: Vec<Rgb> =
        palette.as_chunks::<3>().0.iter().take(256).map(|colour| colour.map(|part| part.min(63) << 2)).collect();
    let picture: Vec<Rgb> = points.iter().map(|point| palette[*point as usize]).collect();
    Some(Backdrop { picture, edges: wide::edges(&points), palette })
}
