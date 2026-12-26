//! What the launcher remembers between starts, in `rustrally.cfg` in the folder of the player. The settings of the
//! game itself stay in `dr.cfg`, as in the original.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Sound {
    #[default]
    On,
    MusicOnly,
    Off,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub data: Option<PathBuf>, // the folder with the files of the game, if the player chose one
    pub is_wide: bool,
    pub has_cutout: bool, // see `System::has_cutout`
    pub sound: Sound,
    pub language: Option<String>, // such as langEs
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { data: None, is_wide: false, has_cutout: true, sound: Sound::On, language: None }
    }
}

const FILE: &str = "rustrally.cfg";

impl Settings {
    fn read(text: &str) -> Settings {
        let mut settings = Settings::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let (key, value) = (key.trim(), value.trim());
            let text = (!value.is_empty()).then(|| value.to_string());
            match key {
                "data" => settings.data = text.map(PathBuf::from),
                "wide" => settings.is_wide = value == "yes",
                "cutout" => settings.has_cutout = value != "no",
                "sound" => {
                    settings.sound = match value {
                        "music only" => Sound::MusicOnly,
                        "off" => Sound::Off,
                        _ => Sound::On,
                    }
                }
                "language" => settings.language = text,
                _ => (),
            }
        }
        settings
    }

    fn text(&self) -> String {
        let yes = |is_yes: bool| if is_yes { "yes" } else { "no" };
        let sound = match self.sound {
            Sound::On => "on",
            Sound::MusicOnly => "music only",
            Sound::Off => "off",
        };
        let data = self.data.as_ref().map(|data| data.display().to_string()).unwrap_or_default();
        format!(
            "data={data}\nwide={}\ncutout={}\nsound={sound}\nlanguage={}\n",
            yes(self.is_wide),
            yes(self.has_cutout),
            self.language.as_deref().unwrap_or_default(),
        )
    }

    /// The defaults if there is no file yet.
    pub fn load(folder: Option<&Path>) -> Settings {
        let text = folder.and_then(|folder| std::fs::read_to_string(folder.join(FILE)).ok());
        text.map_or_else(Settings::default, |text| Settings::read(&text))
    }

    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        std::fs::write(folder.join(FILE), self.text())
    }

    /// Those of `self` that the player changed since `before`, the others as in `saved`: what was only given in the
    /// command line is not kept.
    pub fn changes(&self, before: &Settings, saved: &Settings) -> Settings {
        Settings {
            data: if self.data != before.data { self.data.clone() } else { saved.data.clone() },
            is_wide: if self.is_wide != before.is_wide { self.is_wide } else { saved.is_wide },
            has_cutout: if self.has_cutout != before.has_cutout { self.has_cutout } else { saved.has_cutout },
            sound: if self.sound != before.sound { self.sound } else { saved.sound },
            language: if self.language != before.language { self.language.clone() } else { saved.language.clone() },
        }
    }
}

/// As the launcher shows it.
pub fn language_name(language: Option<&str>) -> String {
    match language.map(str::to_ascii_lowercase).as_deref() {
        None => "English".into(),
        Some("langes") => "Español".into(),
        Some("langbr") => "Português".into(),
        Some("langit") => "Italiano".into(),
        Some(_) => language.unwrap_or_default().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_as_they_were_saved() {
        let settings = Settings {
            data: Some(PathBuf::from("/games/Death Rally")),
            is_wide: true,
            has_cutout: false,
            sound: Sound::MusicOnly,
            language: Some("langEs".into()),
        };
        assert_eq!(Settings::read(&settings.text()), settings);
        assert_eq!(Settings::read("nonsense\nwide=yes"), Settings { is_wide: true, ..Settings::default() });
    }

    #[test]
    fn only_changes_of_the_player_are_kept() {
        let saved = Settings { language: Some("langIt".into()), ..Settings::default() };
        let before = Settings { is_wide: true, ..saved.clone() }; // -wide in the command line
        let after = Settings { sound: Sound::Off, ..before.clone() };
        assert_eq!(after.changes(&before, &saved), Settings { sound: Sound::Off, ..saved });
    }
}
