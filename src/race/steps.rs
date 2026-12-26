//! One step of a race: 70 of them are a second.

use super::car::*;
use super::sounds::{self, *};
use super::track::WALL_TYPES;
use super::{Light, Progress, Race};
use crate::numbers::to_int;

const COUNTDOWN_STEPS: i32 = 190;
const KEY_HISTORY: usize = 16;
const MOST_PENDING_STEPS: i32 = 15;

//--- Keys -------------------------------------------------------------------

impl Car {
    /// Those that the player presses in a step, until the race goes on.
    fn remember_keys(&mut self, pressed: i32) {
        self.last_keys[self.last_keys_index as usize] = pressed;
        self.last_keys_index = (self.last_keys_index + 1) % KEY_HISTORY as i32;
    }
}

impl Progress {
    /// 70 times a second, also while a picture is drawn: adds a step to the race.
    pub fn add_step(&mut self, player: &mut Car, pressed: Keys) {
        let turbo = if pressed.has(Keys::TURBO) { Keys::ACCELERATE } else { 0 };
        player.remember_keys(pressed.0 | turbo);
        self.pending_ticks += 1;
        if self.pending_ticks >= MOST_PENDING_STEPS {
            self.pending_ticks = 0;
        }
        self.race_tick += 1;
    }

    /// At the green light: what was counted and pressed before does not matter.
    pub fn restart_clock(&mut self, player: &mut Car) {
        self.race_tick = 0;
        self.previous_race_tick = 0;
        self.ticks_to_simulate = 0;
        self.pending_ticks = 0;
        player.last_keys_index = 0;
        player.last_keys_previous_index = 0;
    }
}

impl Race<'_> {
    /// Takes the steps that passed since the last picture and the keys that were pressed in each.
    fn take_steps(&mut self) {
        let car = &mut self.cars[self.player];
        self.progress.ticks_to_simulate = std::mem::take(&mut self.progress.pending_ticks);
        self.progress.tick = 0;
        car.last_keys_previous_index = car.last_keys_index;
        for step in (0..self.progress.ticks_to_simulate as usize).rev() {
            car.last_keys_previous_index = (car.last_keys_previous_index + KEY_HISTORY as i32 - 1) % KEY_HISTORY as i32;
            car.tick_keys[step] = car.last_keys[car.last_keys_previous_index as usize];
        }
    }
}

//--- Steps ------------------------------------------------------------------

impl Race<'_> {
    /// All that is due since the last picture.
    pub fn advance(&mut self, is_hard_race: bool) {
        self.announce_lap_record();
        self.take_steps();
        self.update_horns();
        self.update_power_ups();
        self.run_steps();
        if self.equipment[0].car_type != DUKE_CAR {
            let opponent = if self.player != 0 { 0 } else { 1 };
            self.balance_computer_engines(self.participants[opponent].difficulty, is_hard_race);
        }
    }

    fn run_steps(&mut self) {
        while self.progress.ticks_to_simulate > 0 {
            self.run_step();
            self.progress.ticks_to_simulate -= 1;
            self.progress.tick += 1;
        }
    }

    fn run_step(&mut self) {
        self.progress.frame += 1;
        if self.progress.frame > COUNTDOWN_STEPS {
            self.move_cars();
        }
        self.update_contact_timers();
        self.damage_crashed_cars();
        self.play_hit_sounds();
        self.update_skid_sound();
        self.update_engine_sound();
        self.update_wheels();
        self.update_laps();
        self.sink_wrecked_cars();
        self.count_steps_after_end();
    }

    fn move_cars(&mut self) {
        let cars = 0..self.cars.len();
        for i in cars.clone() {
            if self.progress.all_computer_driven || i != self.player {
                self.drive_computer_car(i);
            }
        }
        cars.clone().for_each(|i| self.move_car(i));
        self.collide_cars();
        cars.clone().for_each(|i| self.update_mines(i));
        cars.clone().for_each(|i| self.run_over_pedestrians(i));
        cars.clone().for_each(|i| self.pick_up_power_ups(i));
        cars.clone().for_each(|i| self.fire_gun(i));
    }

    fn is_out(&self, index: usize) -> bool {
        self.cars[index].has_finished != 0 || self.equipment[index].damage_bar <= 0
    }

    /// The race closes a while after the player is out; twice as fast once all others but one have
    /// stopped.
    fn count_steps_after_end(&mut self) {
        let stopped = (0..self.cars.len()).filter(|i| self.cars[*i].velocity <= 0.5 && self.is_out(*i)).count();
        self.progress.steps_after_end += self.is_out(self.player) as i32;
        self.progress.steps_after_end += (stopped + 1 >= self.cars.len()) as i32;
    }

    /// Once per picture.
    pub fn count_down_mushrooms(&mut self) {
        for car in self.cars.iter_mut() {
            car.mushroom_time = (car.mushroom_time - self.progress.ticks_since_last_picture).max(0);
        }
    }
}

//--- Sounds -----------------------------------------------------------------

impl Race<'_> {
    pub fn start_engine_sound(&mut self) {
        let engine = sounds::FIRST_ENGINE + self.equipment[self.player].car_type;
        self.play(CHANNEL_ENGINE, engine, FULL_VOLUME, NORMAL_PITCH);
    }

    fn play_hit_sounds(&mut self) {
        // Of three in turn; the walls by their type.
        const CAR: [i32; 3] = [sounds::HIT_02, sounds::METAL, sounds::HIT_31];
        const HARD_WALL: [i32; 3] = [sounds::HIT_21, sounds::GLASS, sounds::HIT_31];
        const OTHER_WALLS: [i32; WALL_TYPES as usize] = [0, sounds::HIT_02, sounds::GLASS, sounds::HIT_31];
        let car = self.cars[self.player];
        let hits_car = car.car_contact_x != 0 || car.car_contact_y != 0;
        let variant = self.progress.race_tick as usize % 3;
        if car.wall_contact == 0 && !hits_car {
            return;
        }
        let (x, y) = (car.push_x as f64, car.push_y as f64);
        let volume = to_int((x * x + y * y).sqrt() * 25000.0).min(FULL_VOLUME);
        if hits_car {
            self.play(CHANNEL_HIT, CAR[variant], volume, if variant != 0 { 0x23000 } else { 0x21000 });
        }
        let pitch = 0x22000 + self.host.random() % 0x6000;
        match car.wall_type {
            0 => self.play(CHANNEL_HIT, HARD_WALL[variant], volume, pitch),
            1..WALL_TYPES => self.play(CHANNEL_HIT, OTHER_WALLS[car.wall_type as usize], volume, pitch),
            _ => (),
        }
    }

    fn update_skid_sound(&mut self) {
        let volume = std::mem::take(&mut self.progress.skid_volume);
        if volume > 0 && !self.progress.skid_sound_plays && !self.is_out(self.player) && self.progress.light == Light::Go {
            self.play(CHANNEL_SKID, sounds::BRAKES, volume, NORMAL_PITCH);
            self.progress.skid_sound_plays = true;
        }
        if volume == 0 && self.progress.skid_sound_plays {
            self.stop(CHANNEL_SKID);
            self.progress.skid_sound_plays = false;
        }
    }

    fn update_engine_sound(&mut self) {
        if self.is_out(self.player) {
            self.stop(CHANNEL_ENGINE);
            self.stop(CHANNEL_SKID);
        }
        let car = &self.cars[self.player];
        let top_speed = self.equipment[self.player].engine as f64;
        self.progress.engine_pitch = if top_speed != 0.0 {
            to_int((5 * car.engine_pitch_range) as f64 * (car.velocity / top_speed).abs() + NORMAL_PITCH as f64)
        } else {
            0 // the engine burned out
        };
        self.host.play(Sound::Change { channel: CHANNEL_ENGINE, volume: FULL_VOLUME, pitch: self.progress.engine_pitch });
    }

    /// Once per picture. The horn travels in the keys of each step as brake and mine pressed
    /// together.
    fn update_horns(&mut self) {
        if self.progress.frame <= COUNTDOWN_STEPS {
            return;
        }
        for i in 0..self.cars.len() {
            let blows = self.take_horn_keys(i) && self.cars[i].has_finished == 0;
            let channel = CHANNEL_HORN + i as i32;
            let is_playing = self.cars[i].horn_sound_playing != 0;
            if !blows && is_playing {
                self.stop(channel);
            }
            let volume = self.horn_volume(i);
            if blows && !is_playing && volume > 0 {
                let horn = if self.equipment[i].car_type > 1 { sounds::HORN_2 } else { sounds::HORN };
                self.play(channel, horn, volume, (i as i32 + 33) << 12);
            }
            self.cars[i].horn_sound_playing = blows as i32;
        }
    }

    /// Takes both keys away, so that the car neither brakes nor drops a mine.
    fn take_horn_keys(&mut self, index: usize) -> bool {
        let mut pressed = false;
        for keys in &mut self.cars[index].tick_keys[..self.progress.ticks_to_simulate as usize] {
            if Keys(*keys).has(Keys::HORN) {
                *keys &= !Keys::HORN;
                pressed = true;
            }
        }
        pressed
    }

    fn horn_volume(&self, index: usize) -> i32 {
        if index == self.player {
            return FULL_VOLUME;
        }
        let (car, player) = (&self.cars[index], &self.cars[self.player]);
        let (dx, dy) = ((car.x - player.x) as f64, (car.y - player.y) as f64);
        38144 - 88 * to_int((dx * dx + dy * dy).sqrt())
    }
}
