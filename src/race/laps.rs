//! Laps and positions. The track is divided into numbered zones; a car has to go through all of them
//! in order to complete a lap.

use super::car::*;
use super::sounds;
use super::track::Track;
use super::{Light, Progress, Race};
use crate::diagnostics::log;
use crate::numbers::to_int;

const TICKS_PER_SECOND: i32 = 70;
const VOICE_TICKS: i32 = 210;
const FOREVER: i32 = 9999;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LapTime {
    pub minutes: i32,
    pub seconds: i32,
    pub hundredths: i32,
}

impl LapTime {
    fn of(ticks: i32) -> LapTime {
        let (seconds, rest) = (ticks / TICKS_PER_SECOND, ticks % TICKS_PER_SECOND);
        LapTime { minutes: seconds / 60, seconds: seconds % 60, hundredths: to_int(rest as f64 * 1.42) }
    }

    pub fn in_hundredths(self) -> i32 {
        self.hundredths + 100 * (self.seconds + 60 * self.minutes)
    }
}

/// The cars, in the order they were wrecked.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wrecks {
    cars: [usize; CARS],
    count: usize,
}

impl Wrecks {
    fn remember(&mut self, car: usize) {
        if !self.cars[..self.count].contains(&car) {
            self.cars[self.count] = car;
            self.count += 1;
        }
    }

    /// A wreck can be pushed over a repair kit.
    fn forget(&mut self, car: usize) {
        let before = *self;
        self.count = 0;
        for other in before.cars[..before.count].iter().filter(|other| **other != car) {
            self.cars[self.count] = *other;
            self.count += 1;
        }
    }
}

impl Car {
    fn update_zone(&mut self, track: &Track) {
        let next = self.current_zone + 1;
        let fronts = [WHEEL_FRONT_RIGHT, WHEEL_FRONT_LEFT].map(|wheel| self.wheels[wheel]);
        if fronts.iter().any(|wheel| track.zone(wheel.x, wheel.y) as i32 == next) {
            self.current_zone = next;
        }
        // Back over the finishing line.
        let zone = track.zone(to_int(self.x as f64), to_int(self.y as f64)) as i32;
        if zone == track.zones && self.current_zone < track.zones {
            self.current_zone = 0;
        }
    }

    fn distance(&self, track: &Track) -> i32 {
        self.current_zone + track.zones * self.current_lap as i32
    }
}

impl Progress {
    pub fn count_down_last_lap(&mut self) {
        self.last_lap_shown = (self.last_lap_shown - self.ticks_since_last_picture).max(0);
    }
}

impl Race<'_> {
    /// Once per picture.
    pub fn count_time(&mut self) {
        let progress = &mut self.progress;
        progress.ticks_since_last_picture = progress.race_tick - progress.previous_race_tick;
        progress.previous_race_tick = progress.race_tick;
        if progress.light == Light::Go && self.cars[self.player].has_finished == 0 {
            progress.total_ticks += progress.ticks_since_last_picture;
            progress.lap_ticks += progress.ticks_since_last_picture;
            progress.total = LapTime::of(progress.total_ticks);
            progress.lap = LapTime::of(progress.lap_ticks);
        }
    }

    /// Who is where, whose lap or race ends, and the times of the player.
    pub(super) fn update_laps(&mut self) {
        for car in self.cars.iter_mut() {
            car.update_zone(self.track);
        }
        self.overtake();
        for i in 0..self.cars.len() {
            if self.cars[i].current_zone == self.track.zones {
                self.complete_lap(i);
            }
        }
        self.check_whether_lapped();
    }

    fn swap_positions(&mut self, a: usize, b: usize) {
        let position = self.cars[a].race_position;
        self.cars[a].race_position = self.cars[b].race_position;
        self.cars[b].race_position = position;
    }

    fn overtake(&mut self) {
        for i in 0..self.cars.len() {
            for j in 0..self.cars.len() {
                let (car, other) = (&self.cars[i], &self.cars[j]);
                if other.has_finished == 0
                    && car.current_zone > other.current_zone
                    && car.current_lap >= other.current_lap
                    && car.race_position > other.race_position
                {
                    self.swap_positions(i, j);
                }
            }
        }
    }

    fn complete_lap(&mut self, index: usize) {
        self.cars[index].current_zone = 0;
        if !self.progress.is_finished {
            self.cars[index].current_lap += 1;
            if index == self.player {
                self.complete_lap_of_player();
            }
        }
        if self.progress.is_finished || self.cars[index].current_lap as i32 > self.laps {
            self.finish_race(index);
        }
    }

    fn complete_lap_of_player(&mut self) {
        if self.cars[self.player].current_lap as i32 == self.laps {
            self.play_voice(sounds::FINAL_LAP);
            self.progress.record_delay = VOICE_TICKS;
        }
        self.update_best_times();
        let progress = &mut self.progress;
        progress.last_lap_ticks = progress.lap_ticks;
        progress.last_lap_shown = VOICE_TICKS;
        progress.lap = LapTime::default();
        progress.lap_ticks = 0;
    }

    fn update_best_times(&mut self) {
        let lap = self.progress.lap;
        let time = lap.in_hundredths();
        let best = self.progress.best_lap.in_hundredths();
        let record = self.progress.record.in_hundredths();
        log(&format!("lap: n={} time={time} record={record} track={}", self.cars[self.player].current_lap, self.track_name));
        if time < best || best == 0 {
            self.progress.best_lap = lap;
        }
        if time >= record && record != 0 {
            self.progress.record_delay = 0;
            return;
        }
        // With "final lap" in the air the record is announced later.
        if !self.is_arena() && self.progress.record_delay == 0 {
            self.play_voice(sounds::LAP_RECORD);
        }
        self.progress.record = lap;
    }

    /// Once per picture.
    pub(super) fn announce_lap_record(&mut self) {
        if self.progress.record_delay <= 0 {
            return;
        }
        self.progress.record_delay -= self.progress.ticks_since_last_picture;
        if self.progress.record_delay <= 0 {
            self.play_voice(sounds::LAP_RECORD);
            self.progress.record_delay = 0;
        }
    }

    fn finish_race(&mut self, index: usize) {
        let car = &mut self.cars[index];
        car.has_finished = 1;
        self.equipment[index].engine = 0.0;
        if car.current_lap as i32 <= self.laps {
            return; // it only had to complete its lap after the first one finished
        }
        car.current_lap = self.laps as _;
        self.progress.is_finished = true;
        if index == self.player {
            self.progress.last_lap_shown = FOREVER;
            car.mushroom_time = 0;
        }
        if self.participants[index].is_duke() && car.race_position == 1 {
            self.play_voice(sounds::HAIL_TO_THE_KING);
        }
    }

    fn check_whether_lapped(&mut self) {
        let one_lap_more = self.cars[self.player].distance(self.track) + self.track.zones;
        let others = self.cars.iter().enumerate().filter(|(i, _)| *i != self.player);
        let furthest = others.map(|(_, car)| car.distance(self.track)).max().unwrap_or(0).max(0);
        if self.equipment[0].car_type == DUKE_CAR {
            return;
        }
        if furthest > one_lap_more && !self.progress.was_lapped {
            self.progress.was_lapped = true;
            self.play_voice(sounds::LAPPED);
        } else if furthest < one_lap_more {
            self.progress.was_lapped = false;
        }
    }

    /// The player leaves the race: goes behind those that still drive.
    pub fn give_up_position(&mut self) {
        for i in 0..self.cars.len() {
            let (player, car) = (&self.cars[self.player], &self.cars[i]);
            if player.has_finished == 0 && car.has_finished == 0 && player.race_position < car.race_position {
                self.swap_positions(i, self.player);
            }
        }
    }

    /// Wrecked cars go behind those that still drive; the first wreck is the last.
    pub(super) fn sink_wrecked_cars(&mut self) {
        let count = self.cars.len();
        for i in 0..count {
            for j in 0..count {
                if self.cars[i].race_position > self.cars[j].race_position
                    && self.equipment[i].damage_bar > 0
                    && self.equipment[j].damage_bar <= 0
                {
                    self.swap_positions(i, j);
                }
            }
        }
        for i in 0..count {
            if self.equipment[i].damage_bar > 0 {
                self.progress.wrecks.forget(i);
            } else {
                self.progress.wrecks.remember(i);
            }
        }
        let wrecks = self.progress.wrecks;
        for (i, car) in wrecks.cars[..wrecks.count].iter().enumerate() {
            self.cars[*car].race_position = (count - i) as _;
        }
    }
}
