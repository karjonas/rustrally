//! A race: the cars, the track and what happens between them.

pub mod car;
pub mod car_physics;
pub mod cheats;
pub mod computer_driver;
pub mod laps;
pub mod pedestrians;
pub mod pictures;
pub mod power_ups;
pub mod sounds;
pub mod start;
pub mod steps;
pub mod track;
pub mod weapons;

use car::{CARS, Car, Equipment, MINES, Mine, Participant};
use cheats::Cheats;
use laps::{LapTime, Wrecks};
use pedestrians::{PEDESTRIANS, Pedestrian};
use pictures::Pictures;
use power_ups::{POWER_UPS, PowerUp};
use sounds::Sound;
use track::Track;

/// What a race needs from the computer.
pub trait Host {
    fn random(&mut self) -> i32; // from 0 to 32767
    fn play(&mut self, sound: Sound);
    /// Counts up 70 times a second. It also adds the steps of the race that are due.
    fn clock(&mut self, race: Moment) -> i32;
}

/// The race while somebody looks at the clock.
pub struct Moment<'a> {
    pub player: usize,
    pub cars: &'a mut [Car],
    pub equipment: &'a mut [Equipment; CARS],
    pub mines: &'a [Mine; MINES],
    pub pedestrians: &'a [Pedestrian; PEDESTRIANS],
    pub power_ups: &'a [PowerUp; POWER_UPS],
    pub progress: &'a mut Progress,
}

/// What the parts of a race share.
pub struct Race<'a> {
    pub cars: &'a mut [Car], // only those that take part
    pub equipment: &'a mut [Equipment; CARS],
    pub participants: &'a mut [Participant; CARS],
    pub mines: &'a mut [Mine; MINES],
    pub pedestrians: &'a mut [Pedestrian; PEDESTRIANS],
    pub power_ups: &'a mut [PowerUp; POWER_UPS],
    pub pictures: &'a Pictures,
    pub track: &'a mut Track,
    pub track_name: &'a str, // TR0 is the arena
    pub player: usize,
    pub laps: i32,
    pub money_of_bag: i32,    // a small one
    pub only_mushrooms: bool, // for tests
    pub progress: &'a mut Progress,
    pub host: &'a mut dyn Host,
}

/// The start light.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Light {
    #[default]
    Off,
    Ready,
    Go,
}

/// The numbers that change while a race goes on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Progress {
    // The race goes on in steps, and a picture is drawn after all that were due.
    pub pending_ticks: i32,
    pub ticks_to_simulate: i32,
    pub tick: usize, // which of them it is now
    pub race_tick: i32,
    pub previous_race_tick: i32, // of the last picture
    pub ticks_since_last_picture: i32,
    pub frame: i32, // steps since the start, with those of the countdown
    pub all_computer_driven: bool,

    pub is_finished: bool,    // the first car has
    pub steps_after_end: i32, // since the player is out

    pub light: Light,

    // The laps of the player
    pub total: LapTime, // of the race
    pub total_ticks: i32,
    pub lap: LapTime,
    pub best_lap: LapTime,
    pub record: LapTime, // of the track
    pub lap_ticks: i32,
    pub last_lap_ticks: i32,
    pub last_lap_shown: i32, // for how long
    pub record_delay: i32,   // until the record is announced
    pub was_lapped: bool,
    pub wrecks: Wrecks,

    pub mine_count: i32,
    pub power_up_wait: i32, // ticks until small ones can appear again
    pub rocket_frames: i32, // how long the player has been using it
    pub cheats: Cheats,

    pub skid_volume: i32,
    pub skid_sound_plays: bool,
    pub engine_pitch: i32,

    // They go on from race to race.
    pub rocket_flame: usize, // which of the two pictures
    pub mushroom_angle: i32, // of the waves
}

impl Progress {
    /// Before a race. The lap times and the clock are not touched.
    pub fn reset(&mut self) {
        self.ticks_to_simulate = 0;
        self.frame = 0;
        self.all_computer_driven = false;
        self.is_finished = false;
        self.light = Light::Off;
        self.total_ticks = 0;
        self.steps_after_end = 0;
        self.lap_ticks = 0;
        self.last_lap_ticks = 0;
        self.last_lap_shown = 0;
        self.record_delay = 0;
        self.wrecks = Wrecks::default();
        self.mine_count = 0;
        self.rocket_frames = 0;
        self.cheats.reset();
        self.engine_pitch = sounds::NORMAL_PITCH;
    }
}

impl Race<'_> {
    pub fn clock(&mut self) -> i32 {
        self.host.clock(Moment {
            player: self.player,
            cars: self.cars,
            equipment: self.equipment,
            mines: self.mines,
            pedestrians: self.pedestrians,
            power_ups: self.power_ups,
            progress: self.progress,
        })
    }

    pub fn is_arena(&self) -> bool {
        self.track_name == "TR0"
    }
}
