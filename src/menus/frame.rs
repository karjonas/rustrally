//! What every menu does: wait for the next frame, read the keys, show what was drawn, fade and wipe.

use super::Menus;
use super::colours::*;
use super::screen::{BOX_COLOUR, SIZE, Screen, WIDTH};
use super::sounds::VOLUME_OF_BRIGHTNESS;
use crate::computer::{MENU_WIDTH, keys};
use std::ops::Range;

pub const FADE_STEP: i32 = 2;
const QUICK_FADE_STEP: usize = 4;

/// What the song does during a wipe.
#[derive(Clone, Copy, PartialEq)]
pub enum Music {
    FadesOut,
    Stays,
}

/// From black on. The full brightness comes with what follows.
pub fn rising() -> impl Iterator<Item = i32> {
    (0..FULL_BRIGHTNESS).step_by(FADE_STEP as usize)
}

pub fn falling() -> impl Iterator<Item = i32> {
    (0..=FULL_BRIGHTNESS).rev().step_by(FADE_STEP as usize)
}

/// Animations go on at every second step of a fade.
pub fn is_odd(brightness: i32) -> bool {
    brightness / FADE_STEP % 2 == 1
}

impl Menus {
    //--- Frames -------------------------------------------------------------

    pub(super) fn wait_for_step(&mut self) {
        self.report();
        self.computer.wait_for_step();
    }

    /// Also animates the colours. F6 saves a snapshot.
    pub(super) fn next_frame(&mut self) {
        if self.computer.keyboard.is_down(keys::F6) {
            self.computer.save_snapshot(&self.screen.points, MENU_WIDTH);
        }
        self.wait_for_step();
        for (number, colour) in self.colours.animate(self.pictures) {
            self.computer.set_colour(number, colour);
        }
    }

    pub(super) fn wait_frames(&mut self, frames: i32) {
        (0..frames).for_each(|_| self.next_frame());
    }

    //--- Keys ---------------------------------------------------------------

    /// The scancode of the last key, 0 if there is none.
    pub(super) fn last_key(&mut self) -> usize {
        let key = self.computer.last_key();
        self.config.uses_gamepad = self.computer.gamepad_use();
        key as usize
    }

    /// The grey arrows and the enter of the keypad count as the normal ones.
    pub(super) fn read_key(&mut self) -> usize {
        match self.last_key() {
            keys::GREY_UP => keys::UP,
            keys::GREY_DOWN => keys::DOWN,
            keys::GREY_LEFT => keys::LEFT,
            keys::GREY_RIGHT => keys::RIGHT,
            keys::KEYPAD_ENTER => keys::ENTER,
            key => key,
        }
    }

    pub(super) fn forget_keys(&mut self) {
        self.last_key();
    }

    /// The colours of the menu stand still.
    pub(super) fn wait_for_any_key(&mut self) {
        self.forget_keys();
        while self.last_key() == 0 {
            self.wait_for_step();
        }
        self.forget_keys();
    }

    //--- The window ---------------------------------------------------------

    pub(super) fn show_screen(&mut self) {
        self.computer.window.points[..SIZE].copy_from_slice(&self.screen.points);
    }

    /// Shows only this part.
    pub(super) fn show_area(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let window = &mut self.computer.window.points;
        for line in y..y + height {
            let start = (WIDTH * line + x) as usize;
            let points = start..start + width as usize;
            window[points.clone()].copy_from_slice(&self.screen.points[points]);
        }
    }

    pub(super) fn show_some_colours(&mut self, numbers: Range<usize>, brightness: i32) {
        for number in numbers {
            self.computer.set_colour(number, self.colours.shown(number, brightness));
        }
    }

    pub(super) fn show_colours(&mut self, brightness: i32) {
        self.show_some_colours(0..COLOURS, brightness);
    }

    /// The logo stays as it is.
    pub(super) fn show_colours_without_logo(&mut self, brightness: i32) {
        self.show_some_colours(0..COLOURS_OF_LOGO.start, brightness);
        self.show_some_colours(COLOURS_OF_LOGO.end..COLOURS, brightness);
    }

    /// A car in any colour, only in the window.
    pub(super) fn show_colour_of_car(&mut self, colour: usize) {
        for (number, colour) in colours_of_car(self.pictures.player_colours[colour]) {
            self.computer.set_colour(number, colour);
        }
    }

    /// The colours of the menu, the player and the background as they are now.
    pub(super) fn rebuild_colours(&mut self) {
        self.colours.rebuild(self.pictures, self.game.player().colour as usize);
    }

    //--- Fades --------------------------------------------------------------

    pub(super) fn fade_in_quickly(&mut self) {
        for brightness in (0..FULL_BRIGHTNESS).step_by(QUICK_FADE_STEP) {
            self.wait_for_step();
            self.show_colours(brightness);
        }
    }

    pub(super) fn fade_out_quickly(&mut self) {
        for brightness in (0..=FULL_BRIGHTNESS).rev().step_by(QUICK_FADE_STEP) {
            self.wait_for_step();
            self.show_colours(brightness);
        }
    }

    /// Together with the music.
    pub(super) fn fade_out_all(&mut self, step: usize) {
        for brightness in (0..=FULL_BRIGHTNESS).rev().step_by(step) {
            self.wait_for_step();
            self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            self.show_colours(brightness);
        }
    }

    //--- Wipes --------------------------------------------------------------

    /// What is drawn now comes in from left to right over the screen `before`, between the title and
    /// the news.
    pub(super) fn wipe_menu(&mut self, before: Screen, music: Music) {
        self.wipe(before, 75, 22, music);
    }

    /// Everything below the title.
    pub(super) fn wipe_screen(&mut self, before: Screen, music: Music) {
        self.wipe(before, 73, 27, music);
        self.next_frame();
    }

    fn wipe(&mut self, before: Screen, top: i32, rows: i32, music: Music) {
        const CELL: i32 = 15;
        const STAGES: i32 = 10;
        const STEPS: i32 = 43;
        const VOLUME_STEP: i32 = 1524;
        let after = std::mem::replace(&mut self.screen, before);
        for step in 0..STEPS {
            let left = CELL * step;
            self.next_frame();
            for row in 0..rows {
                for stage in 0..STAGES {
                    self.wipe_cell(&after, stage, left + CELL * stage, top + CELL * row, CELL);
                }
            }
            self.show_area(left, top, (CELL * STAGES).min(WIDTH - left), CELL * rows);
            if music == Music::FadesOut {
                self.computer.set_volume(VOLUME_STEP * (STEPS - step));
            }
        }
        self.forget_keys();
    }

    /// Copies the points that are already seen at a stage.
    fn wipe_cell(&mut self, after: &Screen, stage: i32, x: i32, y: i32, size: i32) {
        let columns = (WIDTH - x).clamp(0, size) as usize;
        for (seen, y) in self.pictures.wipe.at(stage as usize).points.chunks(size as usize).zip(y..) {
            let start = (WIDTH * y + x) as usize;
            for (i, _) in seen[..columns].iter().enumerate().filter(|(_, is_seen)| **is_seen != 0) {
                self.screen.points[start + i] = after.points[start + i];
            }
        }
    }

    //--- The cursor ---------------------------------------------------------
    // It turns next to what is selected.

    pub(super) fn draw_cursor(&mut self, x: i32, y: i32) {
        self.screen.draw(self.pictures.cursor.at(self.cursor_picture), x, y);
    }

    /// Draws its next picture and shows it.
    pub(super) fn turn_cursor(&mut self, x: i32, y: i32) {
        const SIZE: i32 = 20;
        self.screen.fill(x, y, SIZE, SIZE, BOX_COLOUR);
        self.draw_cursor(x, y);
        self.show_area(x, y, SIZE, SIZE);
        self.cursor_picture = (self.cursor_picture + 1) % self.pictures.cursor.count();
    }

    pub(super) fn turn_cursor_of_popup(&mut self) {
        self.turn_cursor(164, 321);
    }

    /// Until "CONTINUE" is chosen.
    pub(super) fn wait_for_popup(&mut self) {
        const FRAMES_BEFORE_KEYS: i32 = 10;
        self.forget_keys();
        for frame in 0.. {
            let key = if frame > FRAMES_BEFORE_KEYS { self.read_key() } else { 0 };
            self.wait_frames(2);
            self.turn_cursor_of_popup();
            if matches!(key, keys::ENTER | keys::ESCAPE) {
                break;
            }
        }
        self.forget_keys();
    }
}
