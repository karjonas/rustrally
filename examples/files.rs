//! Looks into the files of the original game and the saved games.

use rustrally::archive::{find_file, read_all};
use rustrally::files::Reader;
use rustrally::game::drivers::{DRIVERS, Driver, NAME_SIZE, read_name, write_name};
use rustrally::game::savegame::{DRIVER_SIZE, HEADER_SIZE, SIZE, hide, reveal};
use rustrally::logo::{self, Logo};
use rustrally::lzw::unpack_picture;
use rustrally::snapshot::bmp_file;
use rustrally::sound::files::unscrambled;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "\
cargo run --release --example files -- COMMAND

  install INSTALLER FOLDER          extract the files that the game needs from DeathRallyWin_10.exe
  list ARCHIVE                      what is in an archive, such as MENU.BPA
  unpack ARCHIVE FOLDER             extract all files from it
  picture FILE PALETTE WIDTH BMP    turn a file .BPK into a picture, with the colours of a file .PAL
  logo BMP                          the logo of Rust Rally, which needs no files of the game
  music FILE MODULE                 turn a file .CMF into a module (.s3m, or .xm for sound effects)
  show SAVEGAME [all]               the player of a saved game, or all drivers
  set SAVEGAME [DRIVER] NAME=VALUE...   change the player, or the driver with that number;
                                    the old file is kept with .bak at its end
  reveal SAVEGAME FILE              write a saved game without its cipher
  hide FILE SAVEGAME                and with it again";

type Result<T = ()> = std::result::Result<T, String>;

fn read(path: &str) -> Result<Vec<u8>> {
    std::fs::read(find_file(path)).map_err(|error| format!("{path}: {error}"))
}

fn write(path: impl AsRef<Path>, bytes: &[u8]) -> Result {
    let path = path.as_ref();
    std::fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

//--- The original game ------------------------------------------------------

fn files_of(archive: &str) -> Result<Vec<(String, Vec<u8>)>> {
    let file = File::open(find_file(archive)).map_err(|error| format!("{archive}: {error}"))?;
    read_all(BufReader::new(file)).map_err(|error| format!("{archive} is no archive of the game: {error}"))
}

fn unpack(archive: &str, folder: &str) -> Result {
    let files = files_of(archive)?;
    // Nothing may end up outside of the folder.
    let is_plain = |name: &str| !name.contains(['/', '\\', ':']) && Path::new(name).file_name().is_some_and(|file| file == name);
    if let Some((name, _)) = files.iter().find(|(name, _)| !is_plain(name)) {
        return Err(format!("{archive} has a file with the name {name:?}"));
    }
    std::fs::create_dir_all(folder).map_err(|error| format!("{folder}: {error}"))?;
    for (name, bytes) in &files {
        write(Path::new(folder).join(name), bytes)?;
    }
    println!("{} files are in {folder}", files.len());
    Ok(())
}

fn save_picture(file: &str, palette: &str, width: &str, bmp: &str) -> Result {
    let points = unpack_picture(&read(file)?, 0, usize::MAX);
    let colours = read(palette)?;
    let width = width.parse().ok().filter(|width| *width > 0).ok_or("the width is a number of points")?;
    if points.is_empty() || !points.len().is_multiple_of(width) {
        return Err(format!("{file} has {} points, which are no lines of {width}", points.len()));
    }
    let colour = |point: &u8| {
        let colour = colours.as_chunks().0.get(*point as usize).copied().unwrap_or_default();
        colour.map(|part: u8| part.saturating_mul(4))
    };
    write(bmp, &bmp_file(&points.iter().map(colour).collect::<Vec<[u8; 3]>>(), width))?;
    println!("{bmp} has {width}x{} points", points.len() / width);
    Ok(())
}

fn save_logo(bmp: &str) -> Result {
    let font = fontdue::Font::from_bytes(&include_bytes!("../assets/fonts/OpenSans-Bold.ttf")[..], Default::default())?;
    write(bmp, &bmp_file(&Logo::new(&font).picture(), logo::WIDTH))?;
    println!("{bmp} has {}x{} points", logo::WIDTH, logo::HIGH);
    Ok(())
}

fn save_music(file: &str, module: &str) -> Result {
    let bytes = unscrambled(read(file)?);
    let kind = if bytes.get(44..48) == Some(b"SCRM") {
        "music for Scream Tracker 3 (.s3m)"
    } else if bytes.starts_with(b"Extended Module:") {
        "sound effects for FastTracker 2 (.xm)"
    } else {
        return Err(format!("{file} is no music of the game"));
    };
    write(module, &bytes)?;
    println!("{module} has {kind}");
    Ok(())
}

//--- Saved games ------------------------------------------------------------

/// With the right size, and without the cipher if `is_hidden`.
fn read_game(path: &str, is_hidden: bool) -> Result<Vec<u8>> {
    let mut bytes = read(path)?;
    if bytes.len() != SIZE {
        return Err(format!("{path} has {} bytes, but a saved game of the full version has {SIZE}", bytes.len()));
    }
    if is_hidden {
        reveal(&mut bytes);
    }
    Ok(bytes)
}

fn place_of(driver: usize) -> std::ops::Range<usize> {
    let start = HEADER_SIZE + DRIVER_SIZE * driver;
    start..start + DRIVER_SIZE
}

fn show(game: &[u8], has_all: bool) {
    let (player, uses_weapons, difficulty) = (game[1] as usize, game[2] != 0, game[3]);
    let weapons = if uses_weapons { "with" } else { "without" };
    println!("{:?}, difficulty {difficulty}, {weapons} weapons", read_name(&game[4..HEADER_SIZE]));
    for number in (0..DRIVERS).filter(|number| has_all || *number == player) {
        let mut driver = Driver::read(&mut Reader(&game[place_of(number)]));
        let mark = if number == player { '*' } else { ' ' };
        print!("{mark}{number:2} {:11}", driver.name());
        driver.numbers().iter().for_each(|(name, value)| print!(" {name}={value}"));
        println!();
    }
}

fn change(driver: &mut Driver, setting: &str) -> Result {
    let (name, value) = setting.split_once('=').ok_or_else(|| format!("{setting} is not like money=5000"))?;
    if name == "name" {
        if !value.is_ascii() || value.len() >= NAME_SIZE {
            return Err(format!("a name has up to {} letters without accents", NAME_SIZE - 1));
        }
        driver.name = [0; _];
        write_name(&mut driver.name, value);
        return Ok(());
    }
    let mut numbers = driver.numbers();
    let names = || numbers.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");
    let Some(place) = numbers.iter().position(|(other, _)| *other == name) else {
        return Err(format!("there is no {name}, only name, {}", names()));
    };
    *numbers[place].1 = value.parse().map_err(|_| format!("{value:?} is no number for {name}"))?;
    Ok(())
}

/// Everything else stays as it is, also the key.
fn set(path: &str, settings: &[&str]) -> Result {
    let mut game = read_game(path, true)?;
    let (number, settings) = match settings {
        [number, settings @ ..] if !number.contains('=') => (number.parse().unwrap_or(DRIVERS), settings),
        _ => (game[1] as usize, settings),
    };
    if number >= DRIVERS {
        return Err(format!("the drivers have the numbers 0 to {}", DRIVERS - 1));
    }
    if settings.is_empty() {
        return Err("what should change? For example money=5000".into());
    }
    let mut driver = Driver::read(&mut Reader(&game[place_of(number)]));
    settings.iter().try_for_each(|setting| change(&mut driver, setting))?;
    let mut bytes = Vec::new();
    driver.write(&mut bytes);
    game[place_of(number)].copy_from_slice(&bytes);
    show(&game, number != game[1] as usize);
    hide(&mut game);
    write(format!("{path}.bak"), &read(path)?)?;
    write(find_file(path), &game)
}

//----------------------------------------------------------------------------

fn run(arguments: &[&str]) -> Result {
    match arguments {
        ["install", installer, folder] => {
            rustrally::install::install(Path::new(installer), Path::new(folder))?.iter().for_each(|name| println!("{name}"));
            Ok(())
        }
        ["list", archive] => {
            files_of(archive)?.iter().for_each(|(name, bytes)| println!("{:8} {name}", bytes.len()));
            Ok(())
        }
        ["unpack", archive, folder] => unpack(archive, folder),
        ["picture", file, palette, width, bmp] => save_picture(file, palette, width, bmp),
        ["logo", bmp] => save_logo(bmp),
        ["music", file, module] => save_music(file, module),
        ["show", game] => read_game(game, true).map(|game| show(&game, false)),
        ["show", game, "all"] => read_game(game, true).map(|game| show(&game, true)),
        ["set", game, settings @ ..] => set(game, settings),
        ["reveal", game, file] => write(file, &read_game(game, true)?),
        ["hide", file, game] => {
            let mut bytes = read_game(file, false)?;
            hide(&mut bytes);
            write(game, &bytes)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    match run(&arguments.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
