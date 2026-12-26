//! The text files with lines like "key=value": the mods and the translations.

use crate::archive::find_file;
use std::sync::OnceLock;

pub struct TextTable(Vec<(String, String)>);

static TRANSLATION: OnceLock<TextTable> = OnceLock::new();
static MOD: OnceLock<TextTable> = OnceLock::new();

fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| char::from(*byte)).collect()
}

/// The fonts of the game have no letters with accents. The file can be in UTF-8 or in Latin-1.
fn without_accents(text: &[u8]) -> String {
    const PLAIN: &[u8; 64] = b"AAAAAAACEEEEIIIIDNOOOOOxOUUUUYPsaaaaaaaceeeeiiiidnooooo/ouuuuypy"; // from 0xC0 on
    let mut plain = Vec::new();
    let mut rest = text;
    while let Some((first, others)) = rest.split_first() {
        let second = others.first().copied().unwrap_or(0);
        let is_utf_8 = matches!(first, 0xC2 | 0xC3) && matches!(second, 0x80..=0xBF);
        match first {
            0xC3 if is_utf_8 => plain.push(PLAIN[second as usize - 0x80]),
            0xC0.. if !is_utf_8 => plain.push(PLAIN[*first as usize - 0xC0]),
            0..0x80 => plain.push(*first),
            _ => (), // signs like an inverted question mark
        }
        rest = &others[is_utf_8 as usize..];
    }
    text_of(&plain)
}

impl TextTable {
    fn new(file: &[u8], text_of: fn(&[u8]) -> String) -> TextTable {
        let lines = file.split(|byte| matches!(byte, b'\r' | b'\n'));
        let parts = lines.filter_map(|line| {
            let end = line.iter().position(|letter| *letter == b'=')?;
            let (key, value) = (&line[..end], &line[end + 1..]);
            (!key.is_empty() && !value.is_empty()).then(|| (self::text_of(key), text_of(value)))
        });
        TextTable(parts.collect())
    }

    /// In any case.
    fn find(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(other, _)| other.eq_ignore_ascii_case(key)).map(|(_, value)| value.as_str())
    }
}

/// Those of the folder `lang` in the program, so that they need not be beside the files of the game.
const TRANSLATIONS: [(&str, &[u8]); 3] = [
    ("langBr", include_bytes!("../lang/langBr.txt")),
    ("langEs", include_bytes!("../lang/langEs.txt")),
    ("langIt", include_bytes!("../lang/langIt.txt")),
];

/// Those built into the program and those in the folder `lang`, such as langEs.
pub fn languages() -> Vec<String> {
    let mut languages: Vec<String> = TRANSLATIONS.iter().map(|(name, _)| name.to_string()).collect();
    for entry in std::fs::read_dir("lang").into_iter().flatten().flatten() {
        let path = entry.path();
        let name = path.file_stem().and_then(|name| name.to_str()).filter(|_| path.extension().is_some_and(|end| end == "txt"));
        if let Some(name) = name.filter(|name| !languages.iter().any(|other| other.eq_ignore_ascii_case(name))) {
            languages.push(name.to_string());
        }
    }
    languages
}

/// What the player has asked for in the command line. A file in `lang` beside the files of the game comes before a
/// translation of the program with the same name.
pub fn load(language: Option<&str>, mod_folder: Option<&str>) {
    let read = |path: &str| std::fs::read(find_file(path)).map_err(|_| eprintln!("Cannot open {path}")).ok();
    if let Some(language) = language {
        let path = format!("lang/{language}.txt");
        let built_in = TRANSLATIONS.iter().find(|(name, _)| name.eq_ignore_ascii_case(language));
        let file = match built_in {
            Some((_, file)) if !find_file(&path).exists() => Some(file.to_vec()),
            _ => read(&path),
        };
        if let Some(file) = file {
            TRANSLATION.get_or_init(|| TextTable::new(&file, without_accents));
        }
    }
    if let Some(file) = mod_folder.and_then(|folder| read(&format!("mods/{folder}/config.txt"))) {
        MOD.get_or_init(|| TextTable::new(&file, text_of));
    }
}

pub fn translation_of(text: &str) -> Option<&'static str> {
    TRANSLATION.get()?.find(text)
}

/// The same text if it has no translation.
pub fn translate(text: &'static str) -> &'static str {
    translation_of(text).unwrap_or(text)
}

pub fn mod_text(name: &str, otherwise: &'static str) -> &'static str {
    MOD.get().and_then(|values| values.find(name)).unwrap_or(otherwise)
}

/// 0 for a text that does not start with a number, as in C.
fn number_in(text: &str) -> i32 {
    let text = text.trim_start();
    let end = text.char_indices().find(|(i, letter)| !(letter.is_ascii_digit() || *i == 0 && matches!(letter, '-' | '+')));
    text[..end.map_or(text.len(), |(i, _)| i)].parse().unwrap_or(0)
}

pub fn mod_number(name: &str, otherwise: i32) -> i32 {
    MOD.get().and_then(|values| values.find(name)).map_or(otherwise, number_in)
}

pub fn is_switched_on(feature: &str) -> bool {
    mod_number(feature, 0) == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_without_a_key_or_a_value_do_not_count() {
        let table = TextTable::new(b"#menus\r\nYes=si\r\n\r\nno=\n=x\nLaps=a=b\nyes=ja", text_of);
        assert_eq!(table.0.len(), 3);
        assert_eq!((table.find("YES"), table.find("no"), table.find("laps")), (Some("si"), None, Some("a=b")));
    }

    #[test]
    fn accents_are_removed_from_both_encodings() {
        assert_eq!(without_accents(b"\xBFEst\xE1s seguro?"), "Estas seguro?");
        assert_eq!(without_accents("¿Estás seguro? Ação".as_bytes()), "Estas seguro? Acao");
    }

    #[test]
    fn the_translations_of_the_program_are_read() {
        let counts = TRANSLATIONS.map(|(_, file)| TextTable::new(file, without_accents).0.len());
        assert!(counts.iter().all(|count| *count > 30), "{counts:?}");
        assert_eq!(TextTable::new(TRANSLATIONS[1].1, without_accents).find("Start Racing"), Some("Comenzar Carrera"));
    }

    #[test]
    fn numbers_are_read_like_in_c() {
        assert_eq!(["12", " -3x", "+4", "x", "", "1 2", "-"].map(number_in), [12, -3, 4, 0, 0, 1, 0]);
    }
}
