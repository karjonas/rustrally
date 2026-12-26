//! The program: a window, loudspeakers, a keyboard and a gamepad for the game, which is in lib.rs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // no console behind the window

mod desktop;

use desktop::settings::{Settings, Sound};
use desktop::window::{Start, run};
use rustrally::diagnostics::{log, open_log};
use rustrally::{archive, install, texts};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What the player asks for in the command line.
#[derive(Default)]
pub struct Options {
    data: Option<String>,      // the folder with the files of the original game
    installer: Option<String>, // of the original game, to extract its files from
    is_silent: bool,
    has_no_effects: bool,
    is_wide: bool,  // races are as wide as the window
    is_solid: bool, // the scenery has no hole above the car, see `System::has_cutout`
    language: Option<String>,
    mod_folder: Option<String>,
    skips_launcher: bool, // -play
}

impl Options {
    /// Those of the original that do not matter any more are accepted: -window and -gl, and also -smooth and
    /// -launcher of earlier versions.
    fn read(arguments: impl Iterator<Item = String>) -> Options {
        let mut options = Options::default();
        for argument in arguments {
            let (name, value) = argument.split_once('=').unwrap_or((&argument, ""));
            let value = (!value.is_empty()).then(|| value.to_string());
            match name {
                "-data" => options.data = value,
                "-install" => options.installer = value,
                "-nosound" => options.is_silent = true,
                "-noeffect" => options.has_no_effects = true,
                "-wide" => options.is_wide = true,
                "-solid" => options.is_solid = true,
                "-lang" => options.language = value,
                "-mod" => options.mod_folder = value,
                "-play" => options.skips_launcher = true,
                // On Windows, a file dropped on the program comes like this.
                _ if !argument.starts_with('-') && argument.to_ascii_lowercase().ends_with(".exe") => {
                    options.installer = Some(argument)
                }
                _ => (),
            }
        }
        options
    }

    /// What the launcher shows: the saved settings, and the command line over them.
    fn settings(&self, saved: &Settings) -> Settings {
        Settings {
            is_wide: self.is_wide || saved.is_wide,
            has_cutout: !self.is_solid && saved.has_cutout,
            sound: match (self.is_silent, self.has_no_effects) {
                (true, _) => Sound::Off,
                (false, true) => Sound::MusicOnly,
                (false, false) => saved.sound,
            },
            language: self.language.clone().or_else(|| saved.language.clone()),
            ..saved.clone()
        }
    }

    fn take(&mut self, settings: &Settings) {
        self.is_wide = settings.is_wide;
        self.is_solid = !settings.has_cutout;
        self.is_silent = settings.sound == Sound::Off;
        self.has_no_effects = settings.sound == Sound::MusicOnly;
        self.language = settings.language.clone();
    }

    /// Makes the folder with the files of the game the current one; without -data, it is where the game is started,
    /// where the program is, the one chosen in the launcher or the folder of the player. With -install, the files are first extracted from the
    /// installer, into the folder of -data or of the player. Without the files, an installer of the game in one of
    /// those places or in Downloads is only offered: the player decides.
    fn find_data(&self, chosen: Option<&Path>) -> Result<Data, String> {
        const ARCHIVE: &str = "ENGINE.BPA";
        let has_data = |folder: &Path| archive::find_file(folder.join(ARCHIVE)).exists();
        let player = player_folder();
        let program = std::env::current_exe().ok().and_then(|path| path.parent().map(Path::to_path_buf));
        let folder = match (&self.data, &self.installer) {
            (Some(data), _) => Some(PathBuf::from(data)),
            (None, Some(_)) => player.clone(),
            (None, None) if has_data(Path::new(".")) => None,
            (None, None) => {
                let chosen = chosen.map(Path::to_path_buf);
                [&program, &chosen, &player].into_iter().flatten().find(|folder| has_data(folder)).cloned()
            }
        };
        if has_data(folder.as_deref().unwrap_or(Path::new("."))) && self.installer.is_none() {
            if let Some(folder) = &folder {
                std::env::set_current_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
            }
            return Ok(Data::Ready(None));
        }
        let target = folder.or(player).ok_or("There is no folder for the files of the game: name one with -data=FOLDER.")?;
        let places = [Some(PathBuf::from(".")), program, home().map(|home| home.join("Downloads"))];
        let Some(installer) = &self.installer else {
            let found = places.into_iter().flatten().find_map(|place| find_installer(&place));
            return Ok(Data::Missing { folder: target, found });
        };
        println!("Extracting the files of the game from {installer} into {}", target.display());
        install_from(Path::new(installer), &target).map(|installed| Data::Ready(Some(installed)))
    }
}

/// Where the files of the game are.
enum Data {
    /// In the current folder, and what was installed there.
    Ready(Option<String>),
    /// They have to go into the folder, maybe from an installer that was found.
    Missing { folder: PathBuf, found: Option<PathBuf> },
}

/// Makes the folder the current one and returns what to log, once there is a log.
pub(crate) fn install_from(installer: &Path, folder: &Path) -> Result<String, String> {
    let names = install::install(installer, folder)?;
    std::env::set_current_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let name = installer.file_name().unwrap_or_default().to_string_lossy(); // the log has no folders of the player
    Ok(format!("installed {} files from {name}", names.len()))
}

/// Once the files of the game are in the current folder.
pub(crate) fn prepare(options: &Options, installed: Option<String>) {
    open_log();
    if let Some(installed) = installed {
        log(&installed);
    }
    texts::load(options.language.as_deref(), options.mod_folder.as_deref());
}

fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from)
}

pub(crate) fn home() -> Option<PathBuf> {
    variable(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
}

/// Where each system keeps the data of the programs of a player.
pub(crate) fn player_folder() -> Option<PathBuf> {
    if cfg!(windows) {
        variable("APPDATA").map(|folder| folder.join("Rust Rally"))
    } else if cfg!(target_os = "macos") {
        home().map(|home| home.join("Library/Application Support/Rust Rally"))
    } else {
        let data = variable("XDG_DATA_HOME").filter(|folder| folder.is_absolute());
        data.or_else(|| home().map(|home| home.join(".local/share"))).map(|folder| folder.join("rustrally"))
    }
}

/// A name like DeathRallyWin_10.exe or "Death Rally (1).exe", as browsers may change it.
fn is_installer(name: &str) -> bool {
    let letters: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    letters.starts_with("deathrally") && letters.ends_with("exe")
}

fn find_installer(folder: &Path) -> Option<PathBuf> {
    let entries = folder.read_dir().ok()?.flatten();
    let installers = entries.filter(|entry| entry.file_name().to_str().is_some_and(is_installer));
    installers.map(|entry| entry.path()).find(|path| path.is_file())
}

fn main() -> ExitCode {
    let mut options = Options::read(std::env::args().skip(1));
    let saved = Settings::load(player_folder().as_deref());
    let before = options.settings(&saved);
    options.take(&before);
    let result = options.find_data(saved.data.as_deref()).and_then(|data| match data {
        Data::Ready(installed) if !options.skips_launcher => run(options, Start::Launcher { saved, before, installed }),
        Data::Ready(installed) => {
            prepare(&options, installed);
            run(options, Start::Game)
        }
        Data::Missing { folder, found } => run(options, Start::Missing { folder, found, saved, before }),
    });
    if let Err(error) = result {
        log(&format!("ERROR {error}"));
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    log("the program ends");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_have_values() {
        let arguments = ["-window", "-mod=turbo", "-play", "-lang=", "C:\\Downloads\\DeathRallyWin_10.EXE"];
        let options = Options::read(arguments.map(String::from).into_iter());
        assert_eq!(options.mod_folder.as_deref(), Some("turbo"));
        assert_eq!(options.installer.as_deref(), Some("C:\\Downloads\\DeathRallyWin_10.EXE"));
        assert!(options.skips_launcher && !options.is_silent && options.language.is_none());
    }

    #[test]
    fn installers_are_known_by_their_name() {
        let names = ["DeathRallyWin_10.exe", "deathrally-win-10 (1).EXE", "Death Rally.exe"];
        assert!(names.iter().all(|name| is_installer(name)));
        assert!(!["DeathRally.txt", "dr.exe", "rally.exe", "DeathRallyWin_10.exe.part"].iter().any(|name| is_installer(name)));
    }
}
