//! Plays in the menus with made-up pictures and keys. They have to draw, play and decide the same as
//! when the recordings of examples/replay.rs were the same as those of the C game.

use rustrally::computer::{CONTROLS, Computer, Window};
use rustrally::files::Files;
use rustrally::game::Game;
use rustrally::game::cars::{CAR_TYPES, MODELS, PARTS};
use rustrally::menus::Menus;
use rustrally::race::car::{CARS, Participant};
use rustrally::race::laps::LapTime;
use rustrally::race::sounds::Sound;
use rustrally::race_loop::{RaceResult, RaceSetup};
use rustrally::system::{Event, SoundCall, System};
use std::cell::RefCell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;

const STEPS: u32 = 40000;
const STEPS_FOR_PICTURE: u32 = 20;

struct Random(u32);

impl Random {
    fn below(&mut self, choices: i32) -> i32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 16 & 0x7FFF) as i32 % choices
    }

    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.below(values.len() as i32) as usize]
    }
}

/// What can be seen and heard, and how often the player got somewhere.
#[derive(Default)]
struct Report {
    checksum: u64,
    steps: u32,
    races: u32,
    animations: u32,
    saved_games: u32,
}

impl Report {
    fn add(&mut self, value: u64) {
        self.checksum = (self.checksum ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.checksum ^= self.checksum >> 29;
    }

    fn add_all(&mut self, values: &[i32]) {
        values.iter().for_each(|value| self.add(*value as u64));
    }
}

struct MadeUpComputer {
    keys: Random,
    player: Random, // what the races bring
    files: HashMap<String, Vec<u8>>,
    key: usize, // that is held
    time: u32,
    report: Rc<RefCell<Report>>,
}

/// So that `run` ends.
struct TimeIsOver;

impl MadeUpComputer {
    fn new(seed: u32, report: Rc<RefCell<Report>>) -> MadeUpComputer {
        MadeUpComputer { keys: Random(seed), player: Random(seed + 1000), files: HashMap::new(), key: 0, time: 0, report }
    }

    fn add(&mut self, kind: i32, values: &[i32]) {
        let mut report = self.report.borrow_mut();
        report.add_all(&[kind]);
        report.add_all(values);
    }
}

/// Always the same ones for a file.
fn random_of_file(file: &str) -> Random {
    Random(file.bytes().fold(7, |seed, letter| seed.wrapping_mul(31).wrapping_add(letter as u32)))
}

/// Pictures with a few points each, packed like in the original: codes of 9 bits.
fn film(random: &mut Random) -> Vec<u8> {
    const END: i32 = 256;
    const START: i32 = 257;
    let mut film = Vec::new();
    for _ in 0..3 + random.below(4) {
        let mut codes = vec![START];
        codes.extend([(); 60].map(|_| random.below(256)));
        codes.push(END);
        let mut bits = codes.iter().flat_map(|code| (0..9).map(move |bit| code >> bit & 1)).collect::<Vec<_>>();
        bits.resize(bits.len().next_multiple_of(8), 0);
        film.extend(bits.chunks(8).map(|bits| bits.iter().rev().fold(0, |byte, bit| byte << 1 | *bit as u8)));
    }
    film
}

impl Files for MadeUpComputer {
    fn read(&mut self, _: &str, file: &str) -> Vec<u8> {
        let random = &mut random_of_file(file);
        if file.ends_with(".pal") { (0..1536).map(|_| random.below(64) as u8).collect() } else { film(random) }
    }

    /// Runs of points, and half of them can be looked through.
    fn picture(&mut self, _: &str, file: &str, size: usize) -> Vec<u8> {
        let random = &mut random_of_file(file);
        let mut picture = Vec::with_capacity(size + 64);
        while picture.len() < size {
            let colour = if random.below(2) == 0 { 0 } else { random.below(256) as u8 };
            picture.resize(picture.len() + 1 + random.below(40) as usize, colour);
        }
        picture.truncate(size);
        picture
    }
}

impl System for MadeUpComputer {
    /// Half a step passes whenever somebody looks at the clock.
    fn milliseconds(&mut self) -> u32 {
        self.time += 7;
        self.time
    }

    fn delay(&mut self, _: u32) {}

    fn show(&mut self, window: &Window) {
        let mut report = self.report.borrow_mut();
        report.steps += 1;
        for (number, colour) in window.colours.iter().enumerate() {
            assert!(colour.iter().all(|part| *part < 64), "colour {number}: {colour:?}");
        }
        window.colours.as_flattened().as_chunks().0.iter().for_each(|colours| report.add(u64::from_le_bytes(*colours)));
        if report.steps.is_multiple_of(STEPS_FOR_PICTURE) {
            window.points.as_chunks().0.iter().for_each(|points| report.add(u64::from_le_bytes(*points)));
        }
        if report.steps == STEPS {
            drop(report);
            resume_unwind(Box::new(TimeIsOver));
        }
    }

    /// Mostly enter, so that the player gets far.
    fn events(&mut self) -> Vec<Event> {
        const KEYS: [usize; 35] = [
            28, 28, 28, 28, 28, 28, 28, 57, 80, 80, 80, 80, 80, 72, 72, 75, 77, 75, 77, 1, 1, 30, 44, 21, 49, 14, 59, 60, 2, 3,
            16, 42, 29, 15, 64,
        ];
        if self.key != 0 {
            return vec![Event::KeyReleased(std::mem::take(&mut self.key))];
        }
        self.key = self.keys.pick(&KEYS);
        vec![Event::KeyPressed(self.key)]
    }

    fn read_gamepad(&mut self) -> Option<[bool; CONTROLS]> {
        None
    }

    fn sound(&mut self, call: SoundCall) {
        match call {
            SoundCall::Load { song, effects } => self.add(2, &[song.len() as i32, effects.len() as i32]),
            SoundCall::Free => self.add(3, &[]),
            SoundCall::PlaySong => self.add(4, &[]),
            SoundCall::StopSong => self.add(5, &[]),
            SoundCall::SetSongPosition(position) => self.add(6, &[position]),
            SoundCall::SetSongVolume(volume) => self.add(7, &[volume]),
            SoundCall::SetEffectsVolume(volume) => self.add(8, &[volume]),
            SoundCall::SetVolume(volume) => self.add(9, &[volume]),
            SoundCall::Sound(Sound::Play { channel, number, volume, pitch }) => {
                self.add(10, &[channel, number, volume, pitch]);
            }
            SoundCall::Sound(Sound::Change { channel, volume, pitch }) => self.add(11, &[channel, volume, pitch]),
            SoundCall::Sound(Sound::Stop { channel }) => self.add(12, &[channel]),
        }
    }

    fn song_position(&mut self) -> i32 {
        self.report.borrow().steps as i32 % 70
    }

    /// The animations do not have a single picture.
    fn load_file(&mut self, name: &str) -> Option<Vec<u8>> {
        if name.to_ascii_lowercase().ends_with(".haf") {
            self.report.borrow_mut().animations += 1;
            return Some(vec![0, 0]);
        }
        self.files.get(name).cloned()
    }

    fn save_file(&mut self, name: &str, bytes: &[u8]) {
        self.add(13, &bytes.iter().map(|byte| *byte as i32).collect::<Vec<_>>());
        self.report.borrow_mut().saved_games += name.starts_with("DR.SG") as u32;
        self.files.insert(name.into(), bytes.into());
    }

    fn skip_race(&mut self, setup: &RaceSetup, participants: &mut [Participant; CARS], _: &mut Game) -> Option<RaceResult> {
        let RaceSetup { laps, player, cars, money_of_bag, record, .. } = *setup;
        self.add(14, &[laps, player as i32, cars as i32, money_of_bag, record.seconds]);
        self.report.borrow_mut().races += 1;
        let random = &mut self.player;
        let first = random.below(cars as i32) as usize;
        for (i, car) in participants[..cars].iter_mut().enumerate() {
            car.race_position = ((first + i) % cars) as i32 + 1;
            car.damage = if random.below(4) == 0 { 100 } else { random.below(100) };
            car.money_picked = random.below(8);
        }
        participants[0].drug_picked = random.below(2);
        let mut time = || LapTime { minutes: random.below(2), seconds: 8 + random.below(52), hundredths: random.below(100) };
        Some(RaceResult { total: time(), best_lap: time(), was_lapped: random.below(6) == 0 })
    }

    /// Rich and poor players, and every car.
    fn enter_shop(&mut self, game: &mut Game) {
        let random = &mut self.player;
        let car = random.below(CAR_TYPES as i32);
        let levels = PARTS.map(|part| random.below(MODELS[car as usize].prices(part).len() as i32 + 1));
        let (money, points) = (random.below(0x8000), random.pick(&[0, 10, 80, 130, 400]));
        let player = game.player_mut();
        (player.car_type, player.money, player.points) = (car, money, points);
        [player.engine, player.tire, player.armour] = levels;
        game.rank_drivers();
    }
}

/// Whenever the player leaves the game, it starts again.
fn play(seed: u32) -> Report {
    let report = Rc::new(RefCell::new(Report::default()));
    for round in 0.. {
        let computer = MadeUpComputer::new(100 * seed + round, report.clone());
        if let Err(reason) = catch_unwind(AssertUnwindSafe(|| Menus::new(Computer::new(Box::new(computer))).run())) {
            assert!(reason.is::<TimeIsOver>(), "session {seed} stopped after {} steps", report.borrow().steps);
            break;
        }
    }
    report.take()
}

#[test]
fn the_menus_stay_as_they_are() {
    let golden = include_str!("menus.golden").lines().collect::<Vec<_>>();
    let sessions = std::thread::scope(|scope| {
        let threads = golden.iter().zip(1..).map(|(_, seed)| scope.spawn(move || play(seed))).collect::<Vec<_>>();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect::<Vec<_>>()
    });
    let checksums = sessions.iter().map(|session| format!("{:016x}", session.checksum)).collect::<Vec<_>>();
    let sum = |count: fn(&Report) -> u32| sessions.iter().map(count).sum::<u32>();
    println!("{}", checksums.join("\n"));
    assert!(sum(|session| session.races) > 20);
    assert!(sum(|session| session.animations) > 2);
    assert!(sum(|session| session.saved_games) > 5);
    assert_eq!(checksums, golden);
}
