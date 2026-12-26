//! A real computer. The game runs in a thread of its own and waits for its steps there, because the
//! first thread belongs to the window on some systems.

mod backdrop;
mod gamepad;
mod keys;
mod picture;
pub mod settings;
mod setup;
mod sound;
pub mod window;

use crate::Options;
use gamepad::Gamepad;
use rustrally::archive::{find_file, read_file};
use rustrally::computer::{CONTROLS, RACE_WIDTH, Window};
use rustrally::diagnostics::log;
use rustrally::files::Files;
use rustrally::system::{Event, SoundCall, System};
use rustrally::{COMMIT, VERSION};
use sound::Loudspeakers;
use std::panic::resume_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The points of a race are a bit higher than wide: the 200 lines of them are as high as this many are wide.
const RACE_SHAPE: u32 = 240;

/// Ends the thread of the game.
struct WindowIsClosed;

/// What the window asks of the game.
struct Wishes {
    is_wide: AtomicBool,
    has_cutout: AtomicBool, // see `System::has_cutout`
    room: AtomicI32,        // how many points of the original are in a line of the window
}

impl Wishes {
    fn width_of_race(&self) -> Option<i32> {
        self.is_wide.load(Ordering::Relaxed).then(|| self.room.load(Ordering::Relaxed))
    }

    fn set_size(&self, width: u32, height: u32) {
        let room = (width * RACE_SHAPE / height.max(1)) as i32;
        self.room.store(room.max(RACE_WIDTH as i32) / 2 * 2, Ordering::Relaxed); // the waves of the mushrooms need pairs
    }
}

pub struct Desktop {
    start: Instant,
    mod_folder: Option<String>,
    window: Arc<winit::window::Window>,
    shown: Arc<Mutex<Window>>,
    wishes: Arc<Wishes>,
    events: Receiver<Event>,
    repeated: Option<(usize, Instant)>, // the key that is held, and when it counts again
    gamepad: Gamepad,
    loudspeakers: Loudspeakers,
}

impl Desktop {
    fn new(
        options: &Options,
        window: Arc<winit::window::Window>,
        shown: Arc<Mutex<Window>>,
        wishes: Arc<Wishes>,
        events: Receiver<Event>,
    ) -> Desktop {
        Desktop {
            start: Instant::now(),
            mod_folder: options.mod_folder.clone(),
            window,
            shown,
            wishes,
            events,
            repeated: None,
            gamepad: Gamepad::default(),
            loudspeakers: Loudspeakers::new(options),
        }
    }

    fn file_of_mod(&self, file: &str) -> Option<Vec<u8>> {
        let path = format!("mods/{}/files/{}", self.mod_folder.as_ref()?, file.to_ascii_uppercase());
        std::fs::read(find_file(path)).ok()
    }

    /// The same on every system, whatever the player has set there: weapons and cheats count them too.
    fn repeat_key(&mut self, event: &Event) {
        const DELAY: Duration = Duration::from_millis(500);
        match *event {
            Event::KeyPressed(key) => self.repeated = Some((key, Instant::now() + DELAY)),
            Event::KeyReleased(key) if self.repeated.is_some_and(|(repeated, _)| repeated == key) => self.repeated = None,
            Event::FocusLost => self.repeated = None,
            _ => (),
        }
    }
}

impl Files for Desktop {
    fn read(&mut self, archive: &str, file: &str) -> Vec<u8> {
        if let Some(bytes) = self.file_of_mod(file) {
            return bytes;
        }
        read_file(Path::new(archive), file).unwrap_or_else(|error| panic!("cannot read {file} from {archive}: {error}"))
    }
}

impl System for Desktop {
    fn milliseconds(&mut self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }

    fn delay(&mut self, milliseconds: u32) {
        std::thread::sleep(Duration::from_millis(milliseconds as u64));
    }

    fn rest(&mut self) {
        std::thread::sleep(Duration::from_micros(500));
    }

    fn show(&mut self, window: &Window) {
        self.shown.lock().unwrap().clone_from(window);
        self.window.request_redraw();
    }

    fn width_of_race(&self) -> Option<i32> {
        self.wishes.width_of_race()
    }

    fn has_cutout(&self) -> bool {
        self.wishes.has_cutout.load(Ordering::Relaxed)
    }

    fn version(&self) -> String {
        if COMMIT.is_empty() { VERSION.into() } else { format!("{VERSION} ({COMMIT})") }
    }

    fn events(&mut self) -> Vec<Event> {
        const INTERVAL: Duration = Duration::from_millis(30);
        self.loudspeakers.check();
        let mut events = Vec::new();
        loop {
            match self.events.try_recv() {
                Ok(event) => {
                    self.repeat_key(&event);
                    events.push(event);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => resume_unwind(Box::new(WindowIsClosed)),
            }
        }
        if let Some((key, time)) = &mut self.repeated
            && *time <= Instant::now()
        {
            *time = Instant::now() + INTERVAL;
            events.push(Event::KeyPressed(*key));
        }
        events
    }

    fn read_gamepad(&mut self) -> Option<[bool; CONTROLS]> {
        self.gamepad.read()
    }

    fn sound(&mut self, call: SoundCall) {
        if let SoundCall::Load { song, effects } = call {
            // The files are read before the sound has to wait.
            let [song_file, effects_file] = [song, effects].map(|file| self.read(sound::ARCHIVE, file));
            self.loudspeakers.load((song, song_file), (effects, effects_file));
        } else {
            self.loudspeakers.call(call);
        }
    }

    fn song_position(&mut self) -> i32 {
        self.loudspeakers.song_position()
    }

    fn load_file(&mut self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(find_file(name)).ok()
    }

    fn save_file(&mut self, name: &str, bytes: &[u8]) {
        if let Err(error) = std::fs::write(find_file(name), bytes) {
            log(&format!("ERROR {name}: {error}"));
        }
    }

    fn variable(&mut self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
}
