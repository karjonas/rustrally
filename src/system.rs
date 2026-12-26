//! What the game needs from the system that it runs on. `desktop/` has the window, the loudspeakers and
//! the gamepad; the tests and the replays have systems of their own.

use crate::computer::{CONTROLS, Window};
use crate::drawing::View;
use crate::drawing::fades::Palette;
use crate::drawing::frame::Frame;
use crate::files::Files;
use crate::game::Game;
use crate::game::config::Configuration;
use crate::race::Moment;
use crate::race::car::{CARS, Participant};
use crate::race::sounds::Sound;
use crate::race_loop::{RaceResult, RaceSetup, Switches};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    KeyPressed(usize), // a scancode, see `computer::keys`
    KeyReleased(usize),
    FocusLost, // then nobody says which keys are released
}

/// All volumes go from 0 to 0x10000.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundCall<'a> {
    Load { song: &'a str, effects: &'a str },
    Free,
    PlaySong,
    StopSong,
    SetSongPosition(i32), // the parts of a song follow each other in one list
    SetSongVolume(i32),
    SetEffectsVolume(i32),
    SetVolume(i32), // of everything
    Sound(Sound),
}

/// How the game is, for somebody who watches it.
pub enum Report<'a> {
    Window(&'a Window),
    Menus(&'a Game, &'a Configuration),
    Race(&'a Moment<'a>, &'a RaceReport<'a>),
}

pub struct RaceReport<'a> {
    pub is_over: bool,
    pub switches: Switches,
    pub track_palette: &'a Palette,
    pub shown_palette: &'a Palette,
    pub drawing: Option<(&'a Frame, &'a View)>, // not while it is drawn
}

pub trait System: Files {
    fn milliseconds(&mut self) -> u32;
    fn delay(&mut self, milliseconds: u32);
    /// Called again and again while the game waits for its next step.
    fn rest(&mut self) {}

    fn show(&mut self, window: &Window);
    /// How wide a race can be in the window, if that is more than in the original.
    fn width_of_race(&self) -> Option<i32> {
        None
    }
    /// Whether the scenery above the car of the player gets a hole in the wide picture of a race.
    fn has_cutout(&self) -> bool {
        false
    }
    /// What has happened since the last time.
    fn events(&mut self) -> Vec<Event>;
    /// Which controls are held, see `computer::CONTROLS`. `None` if there is no gamepad.
    fn read_gamepad(&mut self) -> Option<[bool; CONTROLS]>;

    fn sound(&mut self, call: SoundCall);
    fn song_position(&mut self) -> i32;

    /// One that the player has, not one of an archive. `None` if it is not there.
    fn load_file(&mut self, name: &str) -> Option<Vec<u8>>;
    fn save_file(&mut self, name: &str, bytes: &[u8]);
    /// What a test asks for, see doc/DEVELOPMENT.md.
    fn variable(&mut self, _name: &str) -> Option<String> {
        None
    }

    /// For the first news, such as "1.0.0 (1234567)". Tests and replays have none, so that their pictures stay
    /// the same.
    fn version(&self) -> String {
        String::new()
    }

    // For tests and replays. They can watch the game before every look at the clock, and change it.

    fn report(&mut self, _report: Report) {}
    /// After every look at the clock during a race.
    fn change_race(&mut self, _race: &mut Moment) {}
    /// Returns how the race ended if it is not driven.
    fn skip_race(&mut self, _setup: &RaceSetup, _cars: &mut [Participant; CARS], _game: &mut Game) -> Option<RaceResult> {
        None
    }
    fn enter_shop(&mut self, _game: &mut Game) {}
}
