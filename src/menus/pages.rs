//! The screens that fill the whole window: the start, the credits and the end.

use super::Menus;
use super::frame::FADE_STEP;
use super::lists::ListId;
use super::pictures::{ARCHIVE, Colour};
use super::screen::{HEIGHT, SIZE, WIDTH};
use crate::animations;
use crate::computer::Mode;
use crate::diagnostics::log;
use crate::files::Files;
use crate::texts::is_switched_on;

/// The colours and the points of a BMP file with 256 colours that is as large as the window.
fn read_bitmap(file: &[u8]) -> Option<(Vec<Colour>, Vec<u8>)> {
    const FILE_HEADER: usize = 14;
    let number = |at: usize| Some(u32::from_le_bytes(*file.get(at..)?.first_chunk()?) as usize);
    let (points, header) = (number(10)?, number(14)?);
    let bits_and_planes = number(26)?;
    if !file.starts_with(b"BM") || (number(18)?, number(22)?) != (WIDTH as usize, HEIGHT as usize) {
        return None;
    }
    if bits_and_planes != 8 << 16 | 1 || number(30)? != 0 {
        return None; // not packed
    }
    let colours = file.get(FILE_HEADER + header..points)?;
    let colours = colours.as_chunks().0.iter().map(|[blue, green, red, _]| [red >> 2, green >> 2, blue >> 2]);
    let lines = file.get(points..points + SIZE)?.chunks(WIDTH as usize);
    Some((colours.collect(), lines.rev().flatten().copied().collect()))
}

impl Menus {
    fn show_page(&mut self, name: &str) {
        let palette = self.computer.read(ARCHIVE, &format!("{name}.pal"));
        self.colours.load(palette.as_chunks().0);
        self.screen.points = self.computer.picture(ARCHIVE, &format!("{name}.bpk"), SIZE);
        self.show_screen();
        self.fade_in_quickly();
    }

    pub(super) fn show_start(&mut self) {
        if !is_switched_on("FEATURE_SKIP_START_SCREEN") {
            self.show_colours(0);
            self.show_page("startscr");
        }
    }

    pub(super) fn show_credits(&mut self) {
        let before = self.screen.clone();
        self.rebuild_colours();
        self.fade_out_with_cursor(ListId::Main, true);
        for name in ["credit1", "credit2"] {
            self.show_page(name);
            while self.last_key() == 0 {
                self.wait_for_step();
            }
            self.fade_out_quickly();
        }
        self.rebuild_colours();
        self.screen = before;
        self.show_screen();
        self.fade_in_with_cursor(ListId::Main, true);
    }

    /// When the game is closed. The data of the Windows version has no such picture.
    pub(super) fn show_end(&mut self) {
        const LONGEST_WAIT: i32 = 560;
        const STEP: usize = 4;
        self.rebuild_colours();
        self.fade_out_quickly();
        let Some((colours, points)) = self.computer.system.load_file("end.bmp").and_then(|file| read_bitmap(&file)) else {
            log("end screen: there is no end.bmp");
            return;
        };
        self.colours.load(&colours);
        self.screen.points = points;
        self.show_screen();
        self.fade_in_quickly();
        for _ in 0..LONGEST_WAIT {
            self.wait_for_step();
            if self.last_key() != 0 {
                break;
            }
        }
        self.fade_out_all(STEP);
    }

    //--- The animations -----------------------------------------------------

    pub(super) fn start_song(&mut self) {
        self.computer.load_sounds("MEN-MUS.CMF", "MEN-SAM.CMF");
        self.computer.set_song_volume(self.config.music_volume);
        self.computer.play_song();
    }

    fn play_animation(&mut self, file: &str, effects: &str) {
        self.report();
        animations::play_animation(&mut self.computer, file, effects);
        self.config.uses_gamepad = self.computer.gamepad_use();
    }

    /// For who has more points than all others.
    pub(super) fn show_congratulations(&mut self) {
        self.computer.stop_song();
        self.computer.free_sounds();
        self.play_animation("ENDANI0.HAF", "endani0e.cmf");
        self.computer.stop_song();
        self.computer.free_sounds();
        self.start_song();
        self.computer.show_mode(Mode::Menus);
        self.rebuild_colours();
        self.restart_clock();
    }

    /// For who has beaten the Adversary.
    pub(super) fn show_ending(&mut self) {
        self.play_animation("ENDANI.haf", "endani-e.cmf");
        self.computer.show_mode(Mode::Menus);
        self.restart_clock();
        self.show_start();
        self.reset_menus();
        self.fade_out_quickly();
        self.show_hall_of_fame_of_winner();
        self.rebuild_colours();
        self.fade_out_all(FADE_STEP as usize);
        self.computer.stop_song();
        self.computer.free_sounds();
        self.start_song();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_a_bitmap_start_at_the_bottom() {
        let mut file = b"BM".to_vec();
        for number in [0, 0, 54 + 1024, 40, WIDTH as u32, HEIGHT as u32, 8 << 16 | 1, 0, 0, 0, 0, 0, 0] {
            file.extend(number.to_le_bytes());
        }
        file.extend([4, 8, 12, 0].repeat(256));
        file.extend((0..SIZE).map(|i| (i / WIDTH as usize) as u8));
        let (colours, points) = read_bitmap(&file).unwrap();
        assert_eq!((colours.len(), colours[255]), (256, [3, 2, 1]));
        assert_eq!((points.len(), points[0], points[SIZE - 1]), (SIZE, (HEIGHT - 1) as u8, 0));
        assert!(read_bitmap(&file[..5000]).is_none());
    }
}
