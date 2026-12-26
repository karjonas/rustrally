//! Checks that a change does not alter the game: it plays scripted sessions on a clock of their own,
//! so the same program always does the same. Needs the files of the original game.
//!
//!   cargo run --release --example replay -- check             compare the checksums with replay.golden
//!   cargo run --release --example replay -- record FOLDER     write down what the game does
//!   cargo run --release --example replay -- compare FOLDER    name the first difference of every session
//!   cargo run --release --example replay -- picture 12 3456   save picture.bmp of session 12, record 3456
//!
//! Sessions 1 to 40 are menus and races on every track in both directions. From 101 on the races are
//! skipped and end with made-up results. Options: `--data FOLDER` (Debug), `--sessions 1-40,101-220`,
//! `--polls 30000` (how long they are). Each record has checksums of the picture, the cars or the
//! drivers and the palette, and every sound is written down.

use rustrally::archive::{find_file, read_file};
use rustrally::computer::{CONTROLS, Computer, Window, keys};
use rustrally::files::Files;
use rustrally::game::Game;
use rustrally::game::cars::{CAR_TYPES, MODELS, PARTS};
use rustrally::game::config::Configuration;
use rustrally::menus::Menus;
use rustrally::race::car::{CARS, Car, Equipment, Participant};
use rustrally::race::laps::LapTime;
use rustrally::race::sounds::Sound;
use rustrally::race::{Moment, start::PALETTE_SIZE};
use rustrally::race_loop::{RaceResult, RaceSetup};
use rustrally::snapshot::bmp_file;
use rustrally::system::{Event, RaceReport, Report, SoundCall, System};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::mem::offset_of;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/replay.golden");
const MINES: i32 = 8; // like at the dealer
const UNKNOWN: &str = "-"; // nobody can look at it at this moment

//--- Checksums --------------------------------------------------------------

const FACTOR: u64 = 0x9E37_79B9_7F4A_7C15;

fn checksum(bytes: &[u8]) -> u64 {
    bytes.as_chunks().0.iter().fold(bytes.len() as u64, |sum, word| {
        let sum = (sum ^ u64::from_le_bytes(*word)).wrapping_mul(FACTOR);
        sum ^ sum >> 29
    })
}

fn add(sum: u64, value: u64) -> u64 {
    sum.wrapping_mul(FACTOR).wrapping_add(value)
}

/// The bytes of structures that only have numbers of 32 bits and bytes, without gaps between them.
fn bytes_of<T>(values: &[T]) -> &[u8] {
    // SAFETY: those that are used here have no gaps, see `bytes_of_car` for the other one.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values)) }
}

/// Two small numbers are followed by a gap, which counts as 0.
fn bytes_of_car(car: &Car) -> Vec<u8> {
    const GAP: std::ops::Range<usize> = offset_of!(Car, race_position) + 1..offset_of!(Car, has_finished);
    let mut bytes = vec![0; size_of::<Car>()];
    let start = (car as *const Car).cast::<u8>();
    for part in [0..GAP.start, GAP.end..offset_of!(Car, computer_honks) + 4] {
        // SAFETY: the parts are inside of the car and have no gaps.
        bytes[part.clone()].copy_from_slice(unsafe { std::slice::from_raw_parts(start.add(part.start), part.len()) });
    }
    bytes
}

fn checksum_of_cars(cars: &[Car], equipment: &[Equipment; CARS]) -> u64 {
    const PARTS: [std::ops::Range<usize>; 4] = [
        0..offset_of!(Car, computer_brake_timer),
        offset_of!(Car, computer_brake_timer)..offset_of!(Car, wall_type),
        offset_of!(Car, wall_type)..offset_of!(Car, engine_pitch_range),
        offset_of!(Car, engine_pitch_range)..offset_of!(Car, computer_honks) + 4,
    ];
    const GUNS: usize = offset_of!(Equipment, weapon_distance);
    const FLAMES: usize = offset_of!(Equipment, weapon_flame_type);
    let mut sum = 0;
    for (car, equipment) in cars.iter().zip(equipment) {
        let (car, equipment) = (bytes_of_car(car), bytes_of(std::slice::from_ref(equipment)));
        sum = PARTS.into_iter().fold(sum, |sum, part| add(sum, checksum(&car[part])));
        sum = [&equipment[..GUNS], &equipment[GUNS..FLAMES], &equipment[FLAMES..]]
            .iter()
            .fold(sum, |sum, part| add(sum, checksum(part)));
    }
    sum
}

fn describe_race(race: &Moment, report: &RaceReport) -> String {
    let progress = &race.progress;
    let objects = checksum(bytes_of(race.pedestrians))
        ^ checksum(bytes_of(race.power_ups)).wrapping_mul(3)
        ^ checksum(bytes_of(race.mines)).wrapping_mul(5);
    let (mut frame, mut view) = (UNKNOWN.to_string(), [UNKNOWN; 4].join(" "));
    if let Some((picture, seen)) = report.drawing {
        let sum = (0..200).fold(0, |sum, y| add(sum, checksum(picture.row(0, y, 320))));
        frame = format!("{sum:x}");
        view = format!("{} {} {} {}", seen.width, seen.left, seen.x, seen.y);
    }
    let switches = &report.switches;
    let state = [report.is_over, progress.is_finished, progress.all_computer_driven].into_iter().chain([
        switches.music,
        switches.effects,
        switches.status_bar,
        switches.shadows,
        switches.pictures,
    ]);
    let values = [
        progress.frame,
        progress.ticks_to_simulate,
        progress.tick as i32,
        progress.pending_ticks,
        progress.race_tick,
        progress.steps_after_end,
        progress.record_delay,
        progress.total_ticks,
        progress.lap_ticks,
        progress.engine_pitch,
        progress.skid_volume,
        race.player as i32,
        progress.mine_count,
    ];
    let mut text = format!("frame {frame} cars {:x} objects {objects:x} values", checksum_of_cars(race.cars, race.equipment));
    values.into_iter().chain(state.map(i32::from)).for_each(|value| _ = write!(text, " {value}"));
    text + " view " + &view
}

/// Without the window.
fn checksum_of_menus(game: &Game, config: &Configuration) -> u64 {
    let controls = [&config.keys[..], &config.buttons[..], &[config.times_played]].concat();
    let settings = config.music_volume + 3 * config.effects_volume + 5 * config.difficulty + 7 * config.uses_gamepad;
    checksum(bytes_of(&game.drivers)).wrapping_mul(3)
        ^ checksum(bytes_of(&config.records)).wrapping_mul(5)
        ^ checksum(bytes_of(&controls)).wrapping_mul(7)
        ^ (settings as u64).wrapping_mul(11)
}

//--- What becomes of the records --------------------------------------------

enum Output {
    Checksum(u64),
    File(BufWriter<std::process::ChildStdin>, Child),
    Comparison { other: Box<dyn BufRead + Send>, child: Child, difference: Option<String> },
    Picture { at: u64 },
}

/// The recordings are packed by gzip. They have some 100 bytes 70 times a second.
fn gzip(option: &str, input: Stdio, output: Stdio) -> Child {
    Command::new("gzip").arg(option).stdin(input).stdout(output).spawn().expect("gzip is needed")
}

impl Output {
    fn record(path: &Path) -> Output {
        let mut child = gzip("-1", Stdio::piped(), std::fs::File::create(path).unwrap().into());
        Output::File(BufWriter::with_capacity(1 << 16, child.stdin.take().unwrap()), child)
    }

    fn compare(path: &Path) -> Output {
        let mut child = gzip("-dc", std::fs::File::open(path).expect("no such recording").into(), Stdio::piped());
        let other = Box::new(BufReader::new(child.stdout.take().unwrap()));
        Output::Comparison { other, child, difference: None }
    }

    fn write(&mut self, line: &str) {
        match self {
            Output::Checksum(sum) => *sum = add(*sum, checksum(line.as_bytes()) ^ line.bytes().map(u64::from).sum::<u64>()),
            Output::File(file, _) => writeln!(file, "{line}").unwrap(),
            Output::Comparison { other, difference: difference @ None, .. } => {
                let mut expected = String::new();
                other.read_line(&mut expected).unwrap();
                if expected.trim_end() != line {
                    *difference = Some(format!("\n  old: {}\n  new: {line}", expected.trim_end()));
                }
            }
            _ => (),
        }
    }

    /// Returns what is to say about the session, and whether it is not the same.
    fn finish(self) -> (String, bool) {
        match self {
            Output::Checksum(sum) => (format!("{sum:016x}"), false),
            Output::File(file, mut child) => {
                drop(file.into_inner().unwrap());
                (String::new(), !child.wait().unwrap().success())
            }
            Output::Comparison { mut other, mut child, mut difference } => {
                let mut rest = String::new();
                if difference.is_none() && other.read_line(&mut rest).unwrap() > 0 {
                    difference = Some(format!("the old one goes on with {rest}"));
                }
                drop(other);
                _ = child.wait();
                (difference.clone().unwrap_or_default(), difference.is_some())
            }
            Output::Picture { .. } => ("there is no such record".into(), true),
        }
    }
}

//--- The player -------------------------------------------------------------

struct Random(u32);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        self.0 >> 16 & 0x7FFF
    }

    fn choose(&mut self, choices: i32) -> i32 {
        self.next() as i32 % choices
    }

    fn pick(&mut self, keys: &[u8]) -> usize {
        keys[self.next() as usize % keys.len()] as usize
    }
}

struct Keyboard {
    is_held: [bool; 128],
    tapped: usize,
    answer_in: i32, // until the question whether to leave the race is answered
}

impl Keyboard {
    fn tap(&mut self, key: usize) -> Option<Event> {
        self.tapped = key;
        Some(Event::KeyPressed(key))
    }

    /// `frame` is the number of the picture, in a race.
    fn next(&mut self, random: &mut Random, frame: Option<i32>) -> Option<Event> {
        // Mostly enter, so that the player gets far.
        const MENU_KEYS: [u8; 35] = [
            28, 28, 28, 28, 28, 28, 28, 57, 80, 80, 80, 80, 80, 72, 72, 75, 77, 75, 77, 1, 1, 30, 44, 21, 49, 14, 59, 60, 2, 3,
            16, 42, 29, 56, 15,
        ];
        const DRIVE_KEYS: [u8; 16] = [72, 72, 72, 72, 75, 77, 75, 77, 80, 29, 56, 57, 30, 44, 16, 18];
        const RACE_KEYS: [u8; 11] = [59, 60, 61, 62, 63, 64, 25, 15, 15, 1, 1]; // F1 to F6, P, Tab, Esc
        let tapped = std::mem::take(&mut self.tapped);
        if tapped != 0 {
            if frame.is_some() && tapped == keys::ESCAPE {
                self.answer_in = 3;
            }
            return Some(Event::KeyReleased(tapped));
        }
        if frame.is_some_and(|frame| frame > 0) {
            return self.drive(random, &DRIVE_KEYS, &RACE_KEYS);
        }
        if let Some(key) = self.is_held.iter().position(|is_held| *is_held) {
            self.is_held[key] = false;
            return Some(Event::KeyReleased(key));
        }
        let key = random.pick(&MENU_KEYS);
        self.tap(key)
    }

    fn drive(&mut self, random: &mut Random, drive_keys: &[u8], race_keys: &[u8]) -> Option<Event> {
        if self.answer_in > 0 {
            self.answer_in -= 1;
            if self.answer_in == 0 {
                let is_staying = random.choose(12) != 0;
                return self.tap(if is_staying { keys::N } else { keys::Y });
            }
        }
        match random.choose(400) {
            0..4 => {
                let key = random.pick(race_keys);
                if key == keys::ESCAPE && random.choose(3) != 0 { None } else { self.tap(key) }
            }
            4..10 => self.tap(keys::ENTER),
            10..60 => {
                let key = random.pick(drive_keys);
                if key == keys::UP && self.is_held[key] && random.choose(6) != 0 {
                    return None; // mostly full throttle
                }
                self.is_held[key] = !self.is_held[key];
                Some(if self.is_held[key] { Event::KeyPressed(key) } else { Event::KeyReleased(key) })
            }
            _ => None,
        }
    }
}

//--- A session --------------------------------------------------------------

#[derive(Default)]
struct Summary {
    records: u64,
    races: u32,
}

/// So that `Menus::run` ends.
struct SessionIsOver;

struct Session {
    number: u32,
    data: Arc<PathBuf>,
    files: HashMap<String, Vec<u8>>, // that the game has saved
    random: Random,
    keyboard: Keyboard,
    polls: u32,
    most_polls: u32,
    time: u32,
    output: Arc<Mutex<(Output, Summary)>>,

    // What the game has reported
    window: String,
    menus: u64,
    race: Option<(String, i32)>, // and the number of the picture
    race_palettes: [[u8; PALETTE_SIZE]; 2],
    is_car_waiting: bool, // for its arms
    are_cars_armed: bool,
}

impl Session {
    fn drives_with_computer(&self) -> bool {
        self.number.is_multiple_of(3)
    }

    fn has_arms(&self) -> bool {
        matches!(self.number % 5, 1 | 4)
    }

    fn skips_races(&self) -> bool {
        self.number > 100
    }

    fn write(&self, line: &str) {
        self.output.lock().unwrap().0.write(line);
    }

    fn look_at_window(&mut self, window: &Window) {
        let points = &window.points;
        let colours = window.colours.map(|[red, green, blue]| [4 * blue, 4 * green, 4 * red, 0]);
        let [shown, track] = &self.race_palettes;
        let palette = checksum(shown) ^ checksum(track).wrapping_mul(3) ^ checksum(colours.as_flattened()).wrapping_mul(5);
        self.window = match &self.race {
            Some((race, _)) => format!("screen {:x} palette {palette:x} {race}", checksum(&points[..64000])),
            None => format!("menu {:x} palette {palette:x}", checksum(points) ^ self.menus),
        };
        let mut output = self.output.lock().unwrap();
        if matches!(output.0, Output::Picture { at } if at == output.1.records) {
            let (width, height) = window.size();
            let colours = window.colours.map(|colour| colour.map(|part| 4 * part));
            let picture = points[..width * height].iter().map(|point| colours[*point as usize]).collect::<Vec<_>>();
            std::fs::write("picture.bmp", bmp_file(&picture, width)).unwrap();
            output.0 = Output::Checksum(0);
            drop(output);
            resume_unwind(Box::new(SessionIsOver));
        }
    }

    /// So that the menus see rich and poor players, every car, and the last race.
    fn change_player(&mut self, game: &mut Game) {
        let random = &mut self.random;
        let player = game.player_mut();
        if random.choose(3) == 0 {
            player.money = if random.choose(2) != 0 { random.choose(1000) } else { 17 * random.choose(32768) };
        }
        if random.choose(4) == 0 {
            player.car_type = random.choose(CAR_TYPES as i32);
            let model = &MODELS[player.car_type as usize];
            player.car_money_cost = model.cost;
            [player.engine, player.tire, player.armour] = PARTS.map(|part| random.choose(model.prices(part).len() as i32 + 1));
        }
        if random.choose(4) == 0 {
            player.points = if random.choose(4) != 0 { random.choose(130) } else { 400 };
        }
        if random.choose(6) == 0 {
            player.loan_type = random.choose(6) - 1;
            player.loan_races = if player.loan_type < 0 { -1 } else { 1 + random.choose(4) };
        }
    }
}

impl Files for Session {
    fn read(&mut self, archive: &str, file: &str) -> Vec<u8> {
        read_file(&self.data.join(archive), file).unwrap_or_else(|error| panic!("{file} of {archive}: {error}"))
    }
}

impl System for Session {
    fn milliseconds(&mut self) -> u32 {
        self.time += 1;
        let mut output = self.output.lock().unwrap();
        let line = format!("T {} {}", output.1.records, self.window);
        output.0.write(&line);
        output.1.records += 1;
        self.time
    }

    fn delay(&mut self, milliseconds: u32) {
        self.time += milliseconds;
    }

    fn show(&mut self, _: &Window) {}

    fn events(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        loop {
            self.polls += 1;
            if self.polls > self.most_polls {
                resume_unwind(Box::new(SessionIsOver));
            }
            if !self.polls.is_multiple_of(2) {
                return events;
            }
            let frame = self.race.as_ref().map(|race| race.1);
            self.is_car_waiting |= self.keyboard.tapped == 0 && frame.is_some_and(|frame| frame > 0);
            match self.keyboard.next(&mut self.random, frame) {
                Some(event) => events.push(event),
                None => return events,
            }
        }
    }

    fn read_gamepad(&mut self) -> Option<[bool; CONTROLS]> {
        None
    }

    fn sound(&mut self, call: SoundCall) {
        self.write(&match call {
            SoundCall::Load { song, effects } => format!("load {song} {effects}"),
            SoundCall::Free => "free".into(),
            SoundCall::PlaySong => "play song".into(),
            SoundCall::StopSong => "stop song".into(),
            SoundCall::SetSongPosition(position) => format!("song position {position}"),
            SoundCall::SetSongVolume(volume) => format!("song volume {volume}"),
            SoundCall::SetEffectsVolume(volume) => format!("effects volume {volume}"),
            SoundCall::SetVolume(volume) => format!("volume {volume}"),
            SoundCall::Sound(Sound::Play { channel, number, volume, pitch }) => {
                format!("play {channel} {number} {volume} {pitch}")
            }
            SoundCall::Sound(Sound::Change { channel, volume, pitch }) => format!("change {channel} {volume} {pitch}"),
            SoundCall::Sound(Sound::Stop { channel }) => format!("stop {channel}"),
        });
    }

    fn song_position(&mut self) -> i32 {
        self.write("get song position");
        (self.output.lock().unwrap().1.records % 70) as i32
    }

    fn load_file(&mut self, name: &str) -> Option<Vec<u8>> {
        // What somebody has saved there does not belong to the session.
        let is_animation = name.to_ascii_lowercase().ends_with(".haf");
        let original = || is_animation.then(|| std::fs::read(find_file(self.data.join(name))).ok()).flatten();
        self.files.get(name).cloned().or_else(original)
    }

    fn save_file(&mut self, name: &str, bytes: &[u8]) {
        self.write(&format!("save {name} {} {:x}", bytes.len(), checksum(bytes)));
        self.files.insert(name.into(), bytes.into());
    }

    fn variable(&mut self, name: &str) -> Option<String> {
        let number = self.number;
        let is_on = match name {
            "RUSTRALLY_FORCE_TRACK" => {
                let track = number % 10;
                let is_reversed = !(number / 10).is_multiple_of(2) && track != 0; // the last track has no reverse
                return Some(format!("TR{track}{}", if is_reversed { "R" } else { "" }));
            }
            "RUSTRALLY_FORCE_MUSHROOM" => number % 4 == 1,
            "RUSTRALLY_FORCE_EVENTS" => number > 100 && number.is_multiple_of(3), // an offer before every race
            "RUSTRALLY_FORCE_ENDING" => number > 100 && number % 20 == 5,
            _ => false,
        };
        is_on.then(|| "1".into())
    }

    fn report(&mut self, report: Report) {
        match report {
            Report::Window(window) => self.look_at_window(window),
            Report::Menus(game, config) => {
                self.race = None;
                self.menus = checksum_of_menus(game, config);
            }
            Report::Race(race, report) => {
                self.race = Some((describe_race(race, report), race.progress.frame));
                self.race_palettes = [*report.shown_palette, *report.track_palette];
            }
        }
    }

    fn change_race(&mut self, race: &mut Moment) {
        if !std::mem::take(&mut self.is_car_waiting) {
            return;
        }
        race.progress.all_computer_driven |= self.drives_with_computer();
        if self.has_arms() && !self.are_cars_armed {
            for car in race.equipment.iter_mut() {
                (car.rocket, car.spikes, car.mines) = (1, 1, MINES);
            }
        }
        self.are_cars_armed = true;
    }

    fn skip_race(&mut self, setup: &RaceSetup, cars: &mut [Participant; CARS], game: &mut Game) -> Option<RaceResult> {
        self.output.lock().unwrap().1.races += 1;
        self.are_cars_armed = false;
        if !self.skips_races() {
            return None;
        }
        let (player, count) = (setup.player, setup.cars as i32);
        let participants = cars.iter().fold(0, |sum, car| add(sum, checksum(bytes_of(std::slice::from_ref(car)))));
        self.write(&format!("race {player} of {count}\nparticipants {participants:x}"));
        let random = &mut self.random;
        let first = random.choose(count);
        let step = if random.choose(2) != 0 { 1 } else { count - 1 };
        let are_others_wrecked = random.choose(6) == 0;
        for (i, car) in cars.iter_mut().enumerate().take(setup.cars) {
            car.race_position = (first + i as i32 * step) % count + 1;
            car.damage = if are_others_wrecked && i != player || random.choose(4) == 0 {
                100
            } else if random.choose(3) == 0 {
                random.choose(4)
            } else {
                random.choose(100)
            };
            car.money_picked = if random.choose(3) != 0 { 0 } else { random.choose(8) };
        }
        cars[0].drug_picked = random.choose(2);
        let was_lapped = random.choose(6) == 0;
        let minutes = (random.choose(8) == 0) as i32;
        let mut best_lap = LapTime { minutes, seconds: 8 + random.choose(52), hundredths: random.choose(100) };
        let total = LapTime { minutes: 1 + random.choose(4), seconds: random.choose(60), hundredths: random.choose(100) };
        if random.choose(3) == 0 {
            (best_lap.minutes, best_lap.seconds) = (0, 5 + random.choose(4)); // a record
        }
        let points = game.player().points;
        self.change_player(game);
        game.player_mut().points = points; // they only change after a race
        Some(RaceResult { total, best_lap, was_lapped })
    }

    /// The game goes on after the menu: the license or a loaded game.
    fn enter_shop(&mut self, game: &mut Game) {
        if !self.skips_races() || self.random.choose(2) == 0 {
            return;
        }
        self.change_player(game);
        if game.explains.welcome {
            game.player_mut().points = 0; // the first race of a game comes before the shop
        }
        game.rank_drivers();
    }
}

fn play(number: u32, options: &Options, output: Output) -> (Output, Summary) {
    let output = Arc::new(Mutex::new((output, Summary::default())));
    let session = Session {
        number,
        data: options.data.clone(),
        files: HashMap::new(),
        random: Random(number * 7919 + 1),
        keyboard: Keyboard { is_held: [false; _], tapped: 0, answer_in: 0 },
        polls: 0,
        most_polls: options.polls,
        time: 0,
        output: output.clone(),
        window: String::new(),
        menus: 0,
        race: None,
        race_palettes: [[0; PALETTE_SIZE]; 2],
        is_car_waiting: false,
        are_cars_armed: false,
    };
    let game = AssertUnwindSafe(|| Menus::new(Computer::new(Box::new(session))).run());
    if let Err(reason) = catch_unwind(game)
        && !reason.is::<SessionIsOver>()
    {
        eprintln!("session {number} has stopped");
        std::process::exit(1);
    }
    Arc::into_inner(output).unwrap().into_inner().unwrap()
}

//--- All sessions -----------------------------------------------------------

struct Options {
    data: Arc<PathBuf>,
    sessions: Vec<u32>,
    polls: u32,
}

fn numbers_of(text: &str) -> Vec<u32> {
    let range = |part: &str| {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        first.parse().unwrap()..=last.parse().unwrap()
    };
    text.split(',').flat_map(range).collect()
}

/// Returns what each session says and whether something is wrong with it.
fn play_all(options: &Options, output: impl Fn(u32) -> Output + Sync) -> Vec<(u32, String, bool)> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |threads| threads.get());
    let (records, races) = (Mutex::new(0), Mutex::new(0));
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(number) = options.sessions.get(next.fetch_add(1, Relaxed)) {
                    let (output, summary) = play(*number, options, output(*number));
                    let (text, is_wrong) = output.finish();
                    *records.lock().unwrap() += summary.records;
                    *races.lock().unwrap() += summary.races;
                    results.lock().unwrap().push((*number, text, is_wrong));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort();
    let wrong = results.iter().filter(|result| result.2).count();
    let (records, races) = (records.into_inner().unwrap(), races.into_inner().unwrap());
    println!("{} sessions, {races} races, {records} records, {wrong} with a difference", results.len());
    results
}

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let mut option = |name: &str| {
        let place = arguments.iter().position(|argument| argument == name)?;
        arguments.drain(place..(place + 2).min(arguments.len())).nth(1)
    };
    let options = Options {
        data: Arc::new(option("--data").unwrap_or("Debug".into()).into()),
        sessions: numbers_of(&option("--sessions").unwrap_or("1-40,101-220".into())),
        polls: option("--polls").map_or(30000, |polls| polls.parse().unwrap()),
    };
    let arguments = arguments.iter().map(String::as_str).collect::<Vec<_>>();
    let path = |folder: &str, number| Path::new(folder).join(format!("session-{number}.gz"));
    let results = match arguments[..] {
        ["record", folder] => {
            std::fs::create_dir_all(folder).unwrap();
            play_all(&options, |number| Output::record(&path(folder, number)))
        }
        ["compare", folder] => play_all(&options, |number| Output::compare(&path(folder, number))),
        ["picture", session, record] => {
            let options = Options { sessions: numbers_of(session), ..options };
            let at = record.parse().unwrap();
            play_all(&options, |_| Output::Picture { at })
        }
        ["check"] | ["checksums"] => {
            let mut results = play_all(&options, |_| Output::Checksum(0));
            if arguments == ["checksums"] {
                results.iter().for_each(|(number, sum, _)| println!("{number} {sum}"));
                return ExitCode::SUCCESS;
            }
            let golden = std::fs::read_to_string(GOLDEN).unwrap();
            for (number, sum, is_wrong) in &mut results {
                *is_wrong = !golden.lines().any(|line| line == format!("{number} {sum}"));
                *sum = "the checksum is not the one of examples/replay.golden".into();
            }
            results
        }
        _ => {
            eprintln!("see the start of examples/replay.rs");
            return ExitCode::FAILURE;
        }
    };
    let wrong = results.iter().filter(|result| result.2).collect::<Vec<_>>();
    wrong.iter().for_each(|(number, text, _)| println!("session {number}: {text}"));
    if wrong.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
