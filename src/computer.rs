//! The computer as the game sees it: a window with 256 colours, a keyboard, loudspeakers, and a clock
//! that goes on in 70 steps per second. What differs between real computers is behind a `System`.

use crate::drawing::modern::ModernPicture;
use crate::files::Files;
use crate::game::Game;
use crate::game::config::Configuration;
use crate::race::sounds::Sound;
use crate::random::Random;
use crate::snapshot::pcx_file;
use crate::system::{Event, Report, SoundCall, System};
use std::sync::Arc;

/// Scancodes of the PC. The arrows between the letters and the numbers have numbers of their own in
/// the original. Here both have the same ones, except those of the gamepad.
pub mod keys {
    pub const ESCAPE: usize = 1;
    pub const BACKSPACE: usize = 14;
    pub const TAB: usize = 15;
    pub const Y: usize = 21;
    pub const P: usize = 25;
    pub const ENTER: usize = 28;
    pub const CTRL: usize = 29;
    pub const A: usize = 30;
    pub const LEFT_SHIFT: usize = 42;
    pub const Z: usize = 44;
    pub const N: usize = 49;
    pub const ALT: usize = 56;
    pub const SPACE: usize = 57;
    pub const F1: usize = 59;
    pub const F2: usize = 60;
    pub const F3: usize = 61;
    pub const F4: usize = 62;
    pub const F5: usize = 63;
    pub const F6: usize = 64;
    pub const F7: usize = 65;
    pub const F10: usize = 68;
    pub const UP: usize = 72;
    pub const LEFT: usize = 75;
    pub const RIGHT: usize = 77;
    pub const DOWN: usize = 80;
    pub const F11: usize = 87;
    pub const F12: usize = 88;
    pub const KEYPAD_ENTER: usize = 0x9C;
    pub const GREY_UP: usize = 0xC8;
    pub const GREY_LEFT: usize = 0xCB;
    pub const GREY_RIGHT: usize = 0xCD;
    pub const GREY_DOWN: usize = 0xD0;
    pub const COUNT: usize = 256;
}

//--- The window -------------------------------------------------------------

pub const MENU_WIDTH: usize = 640;
pub const MENU_HEIGHT: usize = 480;
pub const RACE_WIDTH: usize = 320; // also for the animations
pub const RACE_HEIGHT: usize = 200;
pub const COLOURS: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode {
    #[default]
    Menus,
    Race,
}

#[derive(Clone)]
pub struct Window {
    pub mode: Mode,
    pub points: Vec<u8>,                       // enough for the menus. A race uses the first ones
    pub colours: [[u8; 3]; COLOURS],           // red, green and blue, each from 0 to 63
    pub modern: Option<ModernPicture>,         // what a modern window shows instead
    pub menu_background: Option<Arc<Vec<u8>>>, // which goes on beside the menus in a wide window: see menus/wide.rs
}

impl Default for Window {
    fn default() -> Window {
        Window {
            mode: Mode::Menus,
            points: vec![0; MENU_WIDTH * MENU_HEIGHT],
            colours: [[0; 3]; _],
            modern: None,
            menu_background: None,
        }
    }
}

impl Window {
    pub fn size(&self) -> (usize, usize) {
        match self.mode {
            Mode::Menus => (MENU_WIDTH, MENU_HEIGHT),
            Mode::Race => (RACE_WIDTH, RACE_HEIGHT),
        }
    }

    pub fn points_of_race(&mut self) -> &mut [u8] {
        &mut self.points[..RACE_WIDTH * RACE_HEIGHT]
    }

    pub fn palette(&self) -> [u8; 3 * COLOURS] {
        std::array::from_fn(|i| self.colours[i / 3][i % 3])
    }

    pub fn set_palette(&mut self, palette: &[u8; 3 * COLOURS]) {
        self.colours.copy_from_slice(palette.as_chunks().0);
    }
}

//--- The keyboard -----------------------------------------------------------

pub struct Keyboard {
    is_down: [bool; keys::COUNT],
    last: u8,
}

impl Keyboard {
    pub fn is_down(&self, key: usize) -> bool {
        self.is_down.get(key).is_some_and(|is_down| *is_down)
    }

    pub fn is_any_down(&self) -> bool {
        self.is_down.contains(&true)
    }

    /// Only once each time.
    pub fn was_pressed(&mut self, key: usize) -> bool {
        let is_down = self.is_down(key);
        self.set(key, false);
        is_down
    }

    pub fn set(&mut self, key: usize, is_down: bool) {
        if let Some(target) = self.is_down.get_mut(key) {
            *target = is_down;
        }
    }

    pub fn release_all(&mut self) {
        self.is_down = [false; _];
    }
}

//--- The gamepad ------------------------------------------------------------

/// Nothing, left, right, up, down and four buttons, as in the configuration.
pub const CONTROLS: usize = 9;
const DIRECTIONS: usize = 5; // the first controls

const KEYS_OF_CONTROLS: [usize; CONTROLS] =
    [0, keys::GREY_LEFT, keys::GREY_RIGHT, keys::GREY_UP, keys::GREY_DOWN, keys::ENTER, keys::ESCAPE, keys::ENTER, keys::ESCAPE];

#[derive(Default)]
struct Gamepad {
    use_: i32, // the setting of the player. 0 again if there is none
    counts_as_keys: bool,
    is_down: [bool; CONTROLS],
    // When, in milliseconds
    last_press: i32,
    last_read: i32,
    repeats_at: i32,
}

//--- The computer -----------------------------------------------------------

pub struct Computer {
    pub system: Box<dyn System>,
    pub window: Window,
    pub keyboard: Keyboard,
    pub random: Random,
    gamepad: Gamepad,
    step: i32,
    shown_step: i32,
    pub is_window_held: bool, // then it stays as it is, and no keys are read
}

impl Files for Computer {
    fn read(&mut self, archive: &str, file: &str) -> Vec<u8> {
        self.system.read(archive, file)
    }

    fn picture(&mut self, archive: &str, file: &str, size: usize) -> Vec<u8> {
        self.system.picture(archive, file, size)
    }
}

impl Computer {
    pub fn new(system: Box<dyn System>) -> Computer {
        Computer {
            system,
            window: Window::default(),
            keyboard: Keyboard { is_down: [false; _], last: 0 },
            random: Random::new(1),
            gamepad: Gamepad { counts_as_keys: true, ..Gamepad::default() },
            step: 0,
            shown_step: 0,
            is_window_held: false,
        }
    }

    //--- The clock ----------------------------------------------------------

    pub fn milliseconds(&mut self) -> u32 {
        self.system.report(Report::Window(&self.window));
        self.system.milliseconds()
    }

    fn step_of_now(&mut self) -> i32 {
        const STEP_TIME: u32 = 14;
        (self.milliseconds() / STEP_TIME) as i32
    }

    /// The time that passed until now does not count.
    pub fn restart_clock(&mut self) {
        self.step = self.step_of_now();
    }

    /// Returns whether a step has passed, at most one each time. Otherwise the window is shown.
    pub fn advance_clock(&mut self) -> bool {
        let is_over = self.step < self.step_of_now();
        if is_over {
            self.step += 1;
        } else {
            self.show_window();
        }
        is_over
    }

    pub fn step(&self) -> i32 {
        self.step
    }

    /// The number of the step that it is now.
    pub fn clock(&mut self) -> i32 {
        self.advance_clock();
        self.step
    }

    /// Meanwhile the window is shown and the keys are read.
    pub fn wait_for_step(&mut self) {
        let first = self.clock();
        while self.clock() == first {
            self.system.delay(1);
        }
    }

    pub fn wait_until(&mut self, step: i32) {
        while self.clock() < step {
            self.system.rest();
        }
    }

    //--- The window ---------------------------------------------------------

    /// It is black at first.
    pub fn show_mode(&mut self, mode: Mode) {
        self.window.points.fill(0);
        self.window.mode = mode;
        self.window.modern = None;
    }

    pub fn set_colour(&mut self, number: usize, parts: [u8; 3]) {
        self.window.colours[number] = parts;
    }

    /// Once in a step.
    fn show_window(&mut self) {
        if self.is_window_held || self.shown_step == self.step {
            return;
        }
        self.shown_step = self.step;
        self.system.delay(1);
        self.system.show(&self.window);
        for event in self.system.events() {
            self.handle(event);
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::KeyPressed(key) => {
                self.keyboard.last = key as u8;
                self.keyboard.set(key, true);
            }
            Event::KeyReleased(key) => self.keyboard.set(key, false),
            Event::FocusLost => {
                self.keyboard.release_all();
                self.keyboard.last = 0;
            }
        }
    }

    /// Writes a picture in the colours of the window to HS-PIC00.PCX, HS-PIC01.PCX etc.
    pub fn save_snapshot(&mut self, picture: &[u8], width: usize) {
        const SNAPSHOTS: usize = 100; // with all of them taken the last one is overwritten
        let file = pcx_file(picture, width, &self.window.palette().map(|part| part << 2));
        let mut names = (0..SNAPSHOTS).map(|number| format!("HS-PIC{number:02}.PCX"));
        let is_free = |name: &String| self.system.load_file(name).is_none_or(|file| file.is_empty());
        let name = names.find(is_free).unwrap_or_else(|| format!("HS-PIC{}.PCX", SNAPSHOTS - 1));
        self.system.save_file(&name, &file);
    }

    //--- The keys -----------------------------------------------------------

    /// The last key that was pressed, only once; 0 without one. What is held at the gamepad counts once,
    /// and after a while again and again.
    pub fn last_key(&mut self) -> u8 {
        const PAUSE: i32 = 400;
        const TIME_TO_REPEAT: i32 = 700;
        let typed = std::mem::take(&mut self.keyboard.last);
        if self.gamepad.use_ <= 0 || !self.read_gamepad() {
            return typed;
        }
        let now = self.system.milliseconds() as i32;
        let pad = &mut self.gamepad;
        let held = (1..CONTROLS).rev().find(|control| pad.counts_as_keys && pad.is_down[*control]);
        let is_new = now - pad.last_press >= PAUSE && now - pad.last_read < PAUSE;
        pad.last_read = now;
        pad.last_press = if held.is_some() { now } else { now - PAUSE };
        if now < pad.repeats_at {
            if held.is_some() {
                return 0;
            }
            pad.repeats_at = now;
        }
        let Some(control) = held else { return typed };
        if is_new {
            pad.repeats_at = now + TIME_TO_REPEAT;
        }
        KEYS_OF_CONTROLS[control] as u8
    }

    //--- The gamepad --------------------------------------------------------

    /// Whether the controls of the gamepad count as keys too.
    pub fn set_gamepad(&mut self, is_used: i32, counts_as_keys: bool) {
        (self.gamepad.use_, self.gamepad.counts_as_keys) = (is_used, counts_as_keys);
    }

    /// 0 if there is none, whatever was set.
    pub fn gamepad_use(&self) -> i32 {
        self.gamepad.use_
    }

    /// Returns whether there is one.
    pub fn read_gamepad(&mut self) -> bool {
        let controls = self.system.read_gamepad();
        self.gamepad.is_down = controls.unwrap_or_default();
        if controls.is_none() {
            self.gamepad.use_ = 0;
        }
        controls.is_some()
    }

    pub fn is_button_down(&self, button: usize) -> bool {
        button > 0 && self.gamepad.is_down.get(button).is_some_and(|is_down| *is_down)
    }

    /// Its directions, as if they were pressed at the keyboard.
    pub fn press_keys_of_gamepad(&mut self) {
        if self.gamepad.use_ <= 0 || !self.read_gamepad() {
            return;
        }
        for control in (1..DIRECTIONS).filter(|control| self.gamepad.is_down[*control]) {
            self.keyboard.set(KEYS_OF_CONTROLS[control], true);
        }
    }

    //--- The sound ----------------------------------------------------------

    /// The song and the sounds that are played from now on.
    pub fn load_sounds(&mut self, song: &str, effects: &str) {
        self.system.sound(SoundCall::Load { song, effects });
    }

    pub fn free_sounds(&mut self) {
        self.system.sound(SoundCall::Free);
    }

    pub fn play_song(&mut self) {
        self.system.sound(SoundCall::PlaySong);
    }

    pub fn stop_song(&mut self) {
        self.system.sound(SoundCall::StopSong);
    }

    pub fn song_position(&mut self) -> i32 {
        self.system.song_position()
    }

    pub fn set_song_position(&mut self, position: i32) {
        self.system.sound(SoundCall::SetSongPosition(position));
    }

    pub fn set_song_volume(&mut self, volume: i32) {
        self.system.sound(SoundCall::SetSongVolume(volume));
    }

    pub fn set_effects_volume(&mut self, volume: i32) {
        self.system.sound(SoundCall::SetEffectsVolume(volume));
    }

    pub fn set_volume(&mut self, volume: i32) {
        self.system.sound(SoundCall::SetVolume(volume));
    }

    pub fn play(&mut self, sound: Sound) {
        self.system.sound(SoundCall::Sound(sound));
    }

    //--- For who watches the game -------------------------------------------

    pub fn report_menus(&mut self, game: &Game, config: &Configuration) {
        self.system.report(Report::Menus(game, config));
    }
}
