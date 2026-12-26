//! Messages for the log of the game.

use crate::{COMMIT, NAME, VERSION};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Write;
use std::sync::Mutex;
use std::time::SystemTime;

static FILE: Mutex<Option<File>> = Mutex::new(None);

/// A value that is not finite would stay in a car for the rest of the race, so it is replaced, and
/// reported once for every `place`.
pub fn finite_or(value: f64, otherwise: f64, place: &'static str) -> f64 {
    if value.is_finite() {
        return value;
    }
    static REPORTED: Mutex<BTreeSet<&str>> = Mutex::new(BTreeSet::new());
    if REPORTED.lock().unwrap().insert(place) {
        log(&format!("ERROR value is not finite: {place}; it is {otherwise:.6} now"));
    }
    otherwise
}

fn seconds() -> u64 {
    SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_secs())
}

/// Every start of the program has a file of its own in `logs/`. Without it nothing is written.
pub fn open_log() {
    let name = format!("logs/session-{}-{}.log", seconds(), std::process::id());
    match fs::create_dir_all("logs").and_then(|_| File::create(name)) {
        Ok(file) => *FILE.lock().unwrap() = Some(file),
        Err(error) => eprintln!("Cannot write a log: {error}"),
    }
    let show = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        log(&format!("ERROR {panic}"));
        show(panic);
    }));
    let (system, processor) = (std::env::consts::OS, std::env::consts::ARCH);
    log(&format!("{NAME} session started; version={VERSION} commit={COMMIT} system={system} processor={processor}"));
}

pub fn log(message: &str) {
    // Not even a panic while it was written stops it.
    if let Some(file) = FILE.lock().unwrap_or_else(|error| error.into_inner()).as_mut() {
        _ = writeln!(file, "[{}] {message}", seconds());
    }
}
