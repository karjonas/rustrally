//! A race from loading to the end. Every turn of the loop advances the game by the steps that passed
//! since the last one (70 per second) and then draws one picture.

mod fades;
mod help;
mod keys;
mod messages;

use crate::computer::{Computer, Mode, keys as scancodes};
use crate::diagnostics::log;
use crate::drawing::effects::draw_mushroom_wave;
use crate::drawing::fades::Palette;
use crate::drawing::frame::VIEW_WIDTH;
use crate::drawing::message::POPUP_SIZE;
use crate::drawing::modern::Modern;
use crate::drawing::scenery::Scenery;
use crate::drawing::shadows::Shadows;
use crate::drawing::status_bar::StatusBar;
use crate::drawing::{Drawing, Options, load_letters};
use crate::files::Files;
use crate::game::cars::MODELS;
use crate::game::config::Configuration;
use crate::race::car::{CARS, Car, Equipment, MINES, Mine, Participant};
use crate::race::laps::LapTime;
use crate::race::pedestrians::{PEDESTRIANS, Pedestrian};
use crate::race::pictures::Pictures;
use crate::race::power_ups::{POWER_UPS, PowerUp};
use crate::race::sounds::{self, *};
use crate::race::start::{self, PALETTE_SIZE};
use crate::race::track::{Track, TrackInfo};
use crate::race::{Host, Moment, Progress, Race};
use crate::system::{RaceReport, Report};

const STEPS_AFTER_END: i32 = 300;

/// What the menus say about a race.
#[derive(Clone)]
pub struct RaceSetup {
    pub track: String, // how the names of its files start
    pub laps: i32,
    pub player: usize, // the number of the car
    pub cars: usize,
    pub money_of_bag: i32, // a small one
    pub record: LapTime,
    pub is_hard: bool,
    pub is_first: bool, // of the game: then it starts with a message
}

pub struct RaceResult {
    pub total: LapTime,
    pub best_lap: LapTime,
    pub was_lapped: bool,
}

/// What the player switches on and off in a race.
#[derive(Clone, Copy)]
pub struct Switches {
    pub music: bool,
    pub effects: bool,
    pub status_bar: bool,
    pub pictures: bool, // on the scenery
    pub shadows: bool,
}

/// What stays from one race to the next.
pub struct Memory {
    cars: [Car; CARS],
    equipment: [Equipment; CARS],
    mines: [Mine; MINES],
    pedestrians: [Pedestrian; PEDESTRIANS],
    power_ups: [PowerUp; POWER_UPS],
    progress: Progress,
    switches: Switches,
    track_palette: Palette,
    shown_palette: Palette, // of the track or of a help screen, at its full brightness
}

impl Default for Memory {
    fn default() -> Memory {
        Memory {
            cars: [Car::default(); _],
            equipment: [Equipment::default(); _],
            mines: [Mine::default(); _],
            pedestrians: [Pedestrian::default(); _],
            power_ups: [PowerUp::default(); _],
            progress: Progress { engine_pitch: NORMAL_PITCH, ..Progress::default() },
            switches: Switches { music: true, effects: true, status_bar: true, pictures: true, shadows: true },
            track_palette: [0; PALETTE_SIZE],
            shown_palette: [0; PALETTE_SIZE],
        }
    }
}

/// A race with all that is loaded for it.
struct Scene<'a> {
    computer: &'a mut Computer,
    config: &'a Configuration,
    setup: RaceSetup,
    participants: &'a mut [Participant; CARS],
    memory: &'a mut Memory,

    track: Track,
    palette: Palette,
    pictures: Pictures,
    drawing: Drawing,
    empty_message: Vec<u8>,

    only_mushrooms: bool,
    is_tab_held: bool,
    is_over: bool,
}

//--- The clock --------------------------------------------------------------

struct RaceHost<'a> {
    computer: &'a mut Computer,
    config: &'a Configuration,
    report: RaceReport<'a>,
}

impl Host for RaceHost<'_> {
    fn random(&mut self) -> i32 {
        self.computer.random.next_15_bits()
    }

    fn play(&mut self, sound: Sound) {
        self.computer.play(sound);
    }

    fn clock(&mut self, mut race: Moment) -> i32 {
        self.computer.system.report(Report::Race(&race, &self.report));
        if self.computer.advance_clock() {
            // 70 times a second, also while the race is drawn
            let pressed = keys::pressed_keys(self.config, self.computer);
            race.progress.add_step(&mut race.cars[race.player], pressed);
        }
        self.computer.system.change_race(&mut race);
        self.computer.step()
    }
}

/// Lends the parts of a scene. They are not behind a function, so that the others stay free.
macro_rules! host_of {
    ($scene:expr, $drawing:expr) => {
        RaceHost {
            computer: &mut *$scene.computer,
            config: $scene.config,
            report: RaceReport {
                is_over: $scene.is_over,
                switches: $scene.memory.switches,
                track_palette: &$scene.memory.track_palette,
                shown_palette: &$scene.memory.shown_palette,
                drawing: $drawing,
            },
        }
    };
}

impl Scene<'_> {
    fn with_race<T>(&mut self, action: impl FnOnce(&mut Race, &mut Drawing) -> T) -> T {
        let mut host = host_of!(self, None);
        let mut race = Race {
            cars: &mut self.memory.cars[..self.setup.cars],
            equipment: &mut self.memory.equipment,
            participants: self.participants,
            mines: &mut self.memory.mines,
            pedestrians: &mut self.memory.pedestrians,
            power_ups: &mut self.memory.power_ups,
            pictures: &self.pictures,
            track: &mut self.track,
            track_name: &self.setup.track,
            player: self.setup.player,
            laps: self.setup.laps,
            money_of_bag: self.setup.money_of_bag,
            only_mushrooms: self.only_mushrooms,
            progress: &mut self.memory.progress,
            host: &mut host,
        };
        action(&mut race, &mut self.drawing)
    }

    fn with_moment<T>(&mut self, action: impl FnOnce(&mut RaceHost, Moment) -> T) -> T {
        let mut host = host_of!(self, Some((&self.drawing.frame, &self.drawing.view)));
        let moment = Moment {
            player: self.setup.player,
            cars: &mut self.memory.cars[..self.setup.cars],
            equipment: &mut self.memory.equipment,
            mines: &self.memory.mines,
            pedestrians: &self.memory.pedestrians,
            power_ups: &self.memory.power_ups,
            progress: &mut self.memory.progress,
        };
        action(&mut host, moment)
    }

    fn clock(&mut self) -> i32 {
        self.with_moment(|host, moment| host.clock(moment))
    }

    fn wait_for_step(&mut self) {
        let first = self.clock();
        while self.clock() == first {
            self.computer.system.delay(1);
        }
    }

    fn report(&mut self) {
        self.with_moment(|host, moment| host.computer.system.report(Report::Race(&moment, &host.report)));
    }

    fn milliseconds(&mut self) -> u32 {
        self.report();
        self.computer.milliseconds()
    }

    fn wait_two_seconds(&mut self) {
        let end = self.milliseconds() + 2000;
        while self.milliseconds() < end {
            self.wait_for_step();
            self.computer.system.delay(1);
        }
    }
}

//--- Loading ----------------------------------------------------------------

/// For tests: RUSTRALLY_FORCE_TRACK=TR4 runs every race on that track, and TR4R on it in reverse.
fn forced_track(computer: &mut Computer) -> Option<(String, bool)> {
    let track = computer.system.variable("RUSTRALLY_FORCE_TRACK")?;
    let is_valid = track.is_ascii() && track.starts_with("TR") && (3..=4).contains(&track.len());
    is_valid.then(|| (track[..3].into(), track.ends_with('R')))
}

/// For tests: with RUSTRALLY_FORCE_OPPONENT_LIFE=40 the opponents start with at most 40% of life.
fn forced_life(computer: &mut Computer) -> Option<i32> {
    let life = computer.system.variable("RUSTRALLY_FORCE_OPPONENT_LIFE")?.trim().parse().ok()?;
    (1..100).contains(&life).then_some(life)
}

impl Memory {
    fn reset_race(&mut self) {
        start::reset_mines(&mut self.mines);
        self.progress.reset();
    }
}

impl<'a> Scene<'a> {
    fn load(
        computer: &'a mut Computer,
        config: &'a Configuration,
        setup: RaceSetup,
        participants: &'a mut [Participant; CARS],
        memory: &'a mut Memory,
    ) -> Scene<'a> {
        let RaceSetup { player, cars, track: name, .. } = &setup;
        let is_reversed = participants[0].is_circuit_reversed != 0;
        let info = TrackInfo::load(computer, name);
        let Memory { cars: cars_in_race, equipment, pedestrians, power_ups, .. } = &mut *memory;
        info.place(cars_in_race, power_ups, pedestrians);
        let (mut track, mut palette) = Track::load(computer, name, &info, is_reversed);
        let file_of_car = |car_type| MODELS[car_type as usize].file.into();
        let mut pictures = Pictures::load(computer, &equipment[..*cars], &file_of_car, is_reversed);
        let mut shadows = Shadows::load(computer, name);
        let mut scenery = Scenery::load(computer, name);
        let empty_message = computer.picture("ENGINE.BPA", "GEN-MES.BPK", POPUP_SIZE);
        let status_bar = StatusBar::load(computer, *player, &equipment[*player]);
        start::set_car_colours(&mut palette, equipment);
        scenery.prepare();
        if is_reversed {
            track.reverse(cars_in_race, power_ups, pedestrians);
            pictures.reverse();
            shadows.reverse(&track);
            scenery.reverse(&track);
        }
        start::place_cars(cars_in_race, equipment, participants);
        let only_mushrooms = computer.system.variable("RUSTRALLY_FORCE_MUSHROOM").is_some_and(|value| value.starts_with('1'));
        let drawing = Drawing { letters: load_letters(computer), shadows, scenery, status_bar, ..Drawing::default() };
        Scene {
            computer,
            config,
            setup,
            participants,
            memory,
            track,
            palette,
            pictures,
            drawing,
            empty_message,
            only_mushrooms,
            is_tab_held: false,
            is_over: false,
        }
    }

    /// From the menus, which are still seen, to the race, which is not seen yet.
    fn open(&mut self) {
        self.memory.track_palette = self.palette;
        self.reset_status_bar();
        self.wait_two_seconds();
        self.fade_out_menus();
        self.computer.stop_song();
        self.computer.free_sounds();
        self.computer.show_mode(Mode::Race);
        self.report();
        self.computer.restart_clock();
        log("load step: race music");
        self.start_music();
        self.computer.window.set_palette(&[0; _]);
        log(&format!("race assets ready: size={}x{}", self.track.width, self.track.height));
        self.with_race(|race, _| race.place_first_power_ups());
        self.reset_status_bar(); // again: the time that passed while loading does not count
        self.memory.reset_race();
        self.drawing.reset();
        self.with_race(|race, _| race.start_engine_sound());
        self.memory.progress.pending_ticks = 0;
        self.memory.shown_palette = self.palette; // the screen stays black until the race comes in
        log("race loop started");
    }
}

//--- Sound ------------------------------------------------------------------

impl Scene<'_> {
    fn use_music_volume(&mut self) {
        self.computer.set_song_volume(if self.memory.switches.music { self.config.music_volume } else { 0 });
    }

    fn use_effects_volume(&mut self) {
        self.computer.set_effects_volume(if self.memory.switches.effects { self.config.effects_volume } else { 0 });
    }

    fn start_music(&mut self) {
        self.computer.load_sounds(&format!("{}-MUS.CMF", self.setup.track), "GEN-EFE.CMF");
        self.computer.set_song_volume(self.config.music_volume);
        self.computer.set_effects_volume(self.config.effects_volume);
        self.computer.play_song();
        if !self.memory.switches.music {
            self.use_music_volume();
        }
        if !self.memory.switches.effects {
            self.use_effects_volume();
        }
    }

    fn stop_sounds(&mut self) {
        for channel in 1..=CHANNELS {
            self.computer.play(Sound::Stop { channel });
        }
    }
}

//--- Messages and keys ------------------------------------------------------

impl Scene<'_> {
    fn reset_status_bar(&mut self) {
        self.with_race(|race, drawing| {
            drawing.status_bar.reset(race.cars, race.player);
            race.progress.ticks_since_last_picture = 0;
            race.progress.previous_race_tick = race.progress.race_tick;
        });
    }

    fn pause(&mut self, shows_help: bool) {
        // Each song has a quiet part for the pauses.
        const PAUSE_POSITIONS: [i32; 10] = [30, 55, 45, 50, 45, 55, 50, 50, 50, 50];
        self.computer.is_window_held = false;
        self.stop_sounds();
        let position = self.computer.song_position();
        let track = self.setup.track.as_bytes()[2] - b'0';
        self.computer.set_song_position(PAUSE_POSITIONS[track as usize]);
        self.computer.set_volume(FULL_VOLUME / 2);
        if shows_help {
            self.show_help_screens();
        } else {
            self.show_paused();
        }
        self.computer.set_song_position(position);
        self.computer.set_volume(FULL_VOLUME);
        self.with_race(|race, _| race.start_engine_sound());
    }

    /// As `drawing.frame`, without the waves of a mushroom.
    fn show_modern_picture(&mut self) {
        self.computer.window.modern = self.drawing.modern.as_ref().map(|modern| modern.finished(None));
    }

    /// The player can change the window at any time.
    fn follow_wish(&mut self) {
        let wish = self.computer.system.width_of_race();
        let width = wish.map(|width| width.clamp(VIEW_WIDTH, self.track.width.max(VIEW_WIDTH)));
        if width != self.drawing.modern.as_ref().map(|modern| modern.frame.width()) {
            self.drawing.modern = width.map(Modern::new);
            self.drawing.adapt_modern_view();
        }
    }

    fn handle_keys(&mut self) {
        if self.computer.keyboard.is_down(scancodes::F6) {
            let picture = self.computer.window.points_of_race().to_vec();
            self.computer.save_snapshot(&picture, VIEW_WIDTH as usize);
        }
        if self.computer.keyboard.is_down(scancodes::F1) {
            self.pause(true);
        }
        let keyboard = &mut self.computer.keyboard;
        let switches = &mut self.memory.switches;
        let is_tab_held = std::mem::replace(&mut self.is_tab_held, keyboard.is_down(scancodes::TAB));
        switches.status_bar ^= self.is_tab_held && !is_tab_held;
        switches.status_bar |= self.memory.equipment[self.setup.player].damage_bar <= 0;
        if keyboard.was_pressed(scancodes::F2) {
            switches.music = !switches.music;
            self.use_music_volume();
        }
        if self.computer.keyboard.was_pressed(scancodes::F3) {
            self.memory.switches.effects = !self.memory.switches.effects;
            self.use_effects_volume();
        }
        self.memory.switches.pictures ^= self.computer.keyboard.was_pressed(scancodes::F4);
        self.memory.switches.shadows ^= self.computer.keyboard.was_pressed(scancodes::F5);
        if self.computer.keyboard.is_down(scancodes::P) {
            self.pause(false);
        }
    }

    fn ask_to_abort(&mut self) {
        self.computer.is_window_held = false;
        self.stop_sounds();
        self.show_question_to_abort();
        if self.is_over {
            self.with_race(|race, _| race.give_up_position());
        } else {
            self.with_race(|race, _| race.start_engine_sound());
        }
    }

    fn end(&mut self) {
        self.computer.is_window_held = false;
        self.stop_sounds();
        self.with_race(|race, _| race.play_voice(sounds::RACE_OVER));
        self.show_race_over();
        self.is_over = true;
    }

    fn start(&mut self) {
        self.computer.is_window_held = false;
        self.show_race_coming();
        if self.setup.is_first {
            self.show_welcome();
        }
    }
}

//--- The race ---------------------------------------------------------------

impl Scene<'_> {
    fn wait_for_next_step(&mut self) {
        let step = self.clock();
        while self.clock() == step {
            self.computer.system.rest();
        }
    }

    /// Returns whether the race is over.
    fn advance(&mut self) -> bool {
        let is_hard_race = self.setup.is_hard;
        self.with_race(|race, _| race.advance(is_hard_race));
        self.handle_keys();
        self.draw();
        self.memory.progress.steps_after_end > STEPS_AFTER_END
    }

    fn draw(&mut self) {
        self.follow_wish();
        let switches = &self.memory.switches;
        let cutout = self.computer.system.has_cutout();
        let options = Options { shadows: switches.shadows, pictures: switches.pictures, cutout };
        self.with_race(|race, drawing| {
            drawing.update_camera(race);
            drawing.draw_scene(race, options);
        });
        let key = self.computer.last_key();
        self.with_race(|race, drawing| {
            race.check_cheats(key);
            drawing.draw_signs(race);
        });
    }

    /// Shows what was drawn.
    fn show(&mut self) {
        let Memory { cars, progress, switches, .. } = &mut *self.memory;
        let (window, drawing) = (self.computer.window.points_of_race(), &mut self.drawing);
        let has_mushroom = cars[self.setup.player].mushroom_time > 0;
        let modern = drawing.modern.as_ref().map(|modern| modern.finished(has_mushroom.then_some(progress.mushroom_angle)));
        if has_mushroom {
            draw_mushroom_wave(window, &drawing.frame, &drawing.view, &mut progress.mushroom_angle);
        } else {
            drawing.frame.copy_to(window);
        }
        self.computer.window.modern = modern;
        let (has_status_bar, ticks) = (switches.status_bar, progress.ticks_since_last_picture);
        self.with_race(|race, drawing| {
            race.count_down_mushrooms();
            drawing.slide_status_bar(has_status_bar, ticks);
        });
    }

    /// Until it ends or the player leaves it.
    fn run(&mut self) {
        let mut is_first_picture = true;
        while !self.is_over {
            if self.advance() {
                self.end();
            }
            self.wait_for_next_step();
            self.show();
            if self.computer.keyboard.is_down(scancodes::ESCAPE) {
                self.ask_to_abort();
            }
            if std::mem::take(&mut is_first_picture) {
                self.start();
            }
            self.computer.is_window_held = false;
            self.clock();
            self.computer.is_window_held = true;
        }
    }

    fn close(&mut self) {
        const ALL: i32 = 0xFFFF;
        self.computer.is_window_held = false;
        self.show_race_going();
        self.computer.window.points_of_race().fill(0);
        self.computer.stop_song();
        self.computer.free_sounds();
        self.computer.set_volume(ALL);
        self.with_race(|race, _| race.keep_results());
        self.computer.keyboard.set(scancodes::ESCAPE, false);
    }
}

/// The participants say how it ended.
pub fn run_race(
    computer: &mut Computer,
    config: &Configuration,
    mut setup: RaceSetup,
    participants: &mut [Participant; CARS],
    memory: &mut Memory,
) -> RaceResult {
    let no_time = LapTime::default();
    let progress = memory.progress;
    memory.progress =
        Progress { record: setup.record, was_lapped: false, total: no_time, lap: no_time, best_lap: no_time, ..progress };
    start::equip_cars(&mut memory.equipment, participants, setup.cars, setup.player, forced_life(computer));
    if let Some((track, is_reversed)) = forced_track(computer) {
        setup.track = track;
        participants[0].is_circuit_reversed = is_reversed as i32;
    }
    memory.reset_race();
    let is_reversed = participants[0].is_circuit_reversed;
    log(&format!("race loading: circuit={} reversed={is_reversed} participants={}", setup.track, setup.cars));
    let mut scene = Scene::load(computer, config, setup, participants, memory);
    scene.open();
    scene.run();
    scene.close();
    let Progress { total, best_lap, was_lapped, .. } = memory.progress;
    RaceResult { total, best_lap, was_lapped }
}
