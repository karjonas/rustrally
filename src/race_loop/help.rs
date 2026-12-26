//! What F1 shows during a race.

use super::Scene;
use crate::drawing::fades::{FADE_STEPS, Palette, dimmed};
use crate::drawing::frame::{VIEW_WIDTH, WINDOW_SIZE};
use crate::files::{Files, table};
use crate::menus::settings::{button_in_race, key_in_race};

const X: usize = 60;
const VALUE_X: usize = X + 6 * 16;
const LINE: usize = 6;
const GENERAL: [&str; 7] = [
    "   TAB.............STATUS BAR",
    "   F1.............INFO SCREEN",
    "   F2............MUSIC ON/OFF",
    "   F3..............SFX ON/OFF",
    "   F4................TEXTURES",
    "   F5.................SHADOWS",
    "   P....................PAUSE",
];
const ACTIONS: [&str; 8] = [
    "   ACCELERATE...",
    "   BRAKE........",
    "   STEER LEFT...",
    "   STEER RIGHT..",
    "   TURBO BOOST..",
    "   MACHINE GUN..",
    "   DROP MINE....",
    "   HORN.........",
];

impl Scene<'_> {
    fn fade(&mut self, palette: &Palette, brightness: impl Iterator<Item = i32>) {
        for brightness in brightness {
            self.wait_for_step();
            self.computer.window.set_palette(&dimmed(palette, brightness));
        }
    }

    fn fade_in(&mut self) {
        self.fade(&{ self.memory.shown_palette }, 1..=FADE_STEPS);
    }

    fn fade_out(&mut self) {
        self.fade(&{ self.memory.shown_palette }, (0..FADE_STEPS).rev());
    }

    /// Its colours are not seen yet.
    fn load_screen(&mut self, name: &str) {
        let picture = self.computer.picture("ENGINE.BPA", &format!("{name}.BPK"), WINDOW_SIZE);
        self.computer.window.points_of_race().copy_from_slice(&picture);
        self.memory.shown_palette = table(&self.computer.read("ENGINE.BPA", &format!("{name}.PAL")));
    }

    fn wait_for_any_key(&mut self) {
        self.computer.keyboard.release_all();
        loop {
            self.computer.press_keys_of_gamepad();
            let is_pressed = self.computer.keyboard.is_any_down();
            self.clock();
            if is_pressed {
                return;
            }
            self.computer.system.rest();
        }
    }

    fn write_keys(&mut self) {
        let window = self.computer.window.points_of_race();
        let letters = &self.drawing.letters;
        let mut write = |text: &str, x, y| letters.write(window, VIEW_WIDTH as usize, text.as_bytes(), x, y);
        write("     GLOBAL KEY-DEFINITIONS", X, 8);
        for (i, line) in GENERAL.iter().enumerate() {
            write(line, X, 20 + LINE * i);
        }
        write("      KEYBOARD DEFINITIONS", X, 72);
        for (i, (action, key)) in ACTIONS.iter().zip(self.config.keys).enumerate() {
            write(action, X, 84 + LINE * i);
            write(&key_in_race(key), VALUE_X, 84 + LINE * i);
        }
        write("      GAMEPAD DEFINITIONS", X, 142);
        // The horn has none.
        for (i, (action, button)) in ACTIONS.iter().zip(self.config.buttons).enumerate() {
            write(action, X, 154 + LINE * i);
            write(&button_in_race(button), VALUE_X, 154 + LINE * i);
        }
    }

    /// The screen of the race comes back afterwards.
    pub(super) fn show_help_screens(&mut self) {
        let race = self.computer.window.points_of_race().to_vec();
        self.fade_out();
        let modern = self.computer.window.modern.take();
        for (number, name) in ["KEYCOM3", "INFO2"].into_iter().enumerate() {
            self.load_screen(name);
            if number == 0 {
                self.write_keys();
            }
            self.fade_in();
            self.wait_for_any_key();
            self.fade_out();
        }
        self.computer.window.points_of_race().copy_from_slice(&race);
        self.computer.window.modern = modern;
        self.memory.shown_palette = self.palette;
        self.fade_in();
        self.computer.keyboard.release_all();
    }
}
