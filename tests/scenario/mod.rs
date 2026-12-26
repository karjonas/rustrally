//! A made-up race: four cars with random keys and equipment on a small track full of walls and all
//! kinds of ground, so that they crash a lot.

#![allow(dead_code)] // every test uses a part of it

pub mod drawing;
pub mod sound;

use rustrally::race::car::*;
use rustrally::race::laps::LapTime;
use rustrally::race::pedestrians::{PEDESTRIANS, Pedestrian};
use rustrally::race::pictures::Pictures;
use rustrally::race::power_ups::{POWER_UPS, PowerUp};
use rustrally::race::sounds::Sound;
use rustrally::race::start::{self, PALETTE_SIZE};
use rustrally::race::track::{Track, ZONES};
use rustrally::race::{Host, Light, Moment, Progress, Race};

struct Listener<'a> {
    random: &'a mut Random,
    sounds: &'a mut u64, // a checksum
}

impl Host for Listener<'_> {
    fn random(&mut self) -> i32 {
        self.random.next()
    }

    fn play(&mut self, sound: Sound) {
        let values = match sound {
            Sound::Play { channel, number, volume, pitch } => [channel, number, volume, pitch],
            Sound::Change { channel, volume, pitch } => [-1, channel, volume, pitch],
            Sound::Stop { channel } => [-2, channel, 0, 0],
        };
        for value in values {
            *self.sounds = (*self.sounds ^ value as u64).wrapping_mul(0x100000001B3);
        }
    }

    fn clock(&mut self, _: Moment) -> i32 {
        0
    }
}

pub const WIDTH: i32 = 480;
pub const HEIGHT: i32 = 360;
pub const PICTURES_OF_RACE: usize = 400;

/// Like `rand()` of Windows.
pub struct Random(pub u32);

impl Random {
    pub fn next(&mut self) -> i32 {
        self.0 = self.0.wrapping_mul(214013).wrapping_add(2531011);
        (self.0 >> 16 & 0x7FFF) as i32
    }

    fn below(&mut self, end: i32) -> i32 {
        self.next() % end
    }

    fn between(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * self.next() as f64 / 32767.0
    }
}

pub struct Scenario {
    pub cars: [Car; CARS],
    pub equipment: [Equipment; CARS],
    pub pictures: Pictures,
    pub track: Track,
    pub participants: [Participant; CARS],
    pub mines: [Mine; MINES],
    pub pedestrians: [Pedestrian; PEDESTRIANS],
    pub power_ups: [PowerUp; POWER_UPS],
    pub sounds: u64, // a checksum of them
    pub progress: Progress,
    pub laps: i32,
    pub is_demo: bool, // the C game had it: the computer drives, and typing repairs the car
    is_repaired: bool,
    pub is_hard_race: bool,
    pub palette: [u8; PALETTE_SIZE],
    pressed: i32,
    typing: &'static [u8],
    pub player: usize,
    pub random: Random, // for the game
    surprises: Random,  // for what happens to the cars
}

impl Scenario {
    pub fn new(seed: u32) -> Scenario {
        let mut random = Random(seed);
        let mut more = Random(seed ^ 0xD0D0); // for the computer drivers
        // All zeros is valid for them.
        let (car, equipment, participant, power_up): (Car, Equipment, Participant, PowerUp) = unsafe { std::mem::zeroed() };
        let points = (WIDTH * HEIGHT) as usize;
        let small_pictures: Vec<_> = (0..8 * 256).map(|i| if i % 7 == 0 { 0 } else { (i % 241) as u8 }).collect();
        let mut scenario = Scenario {
            cars: [car; CARS],
            equipment: [equipment; CARS],
            pictures: Pictures {
                cars: vec![0; CARS * (DIRECTIONS * SIZE * SIZE) as usize],
                mine: small_pictures[..64].to_vec(),
                explosions: small_pictures[..6 * 256].to_vec(),
                power_ups: small_pictures,
                ..Pictures::default()
            },
            track: Track {
                width: WIDTH,
                height: HEIGHT,
                is_reversed: false,
                picture: (0..points).map(|i| (i % 251) as u8).collect(),
                ground: vec![0xFF; points],
                zone_map: (0..points / 16).map(|i| (i % ZONES) as u8).collect(),
                zone_map_width: WIDTH / 4,
                line_map: (0..points as i32 / 16).map(|i| ((i % (WIDTH / 4) + i / WIDTH) % 33) as i8).collect(),
                zones: ZONES as i32,
                zone_steering: std::array::from_fn(|_| random.between(0.5, 2.0) as f32),
                zone_speed: std::array::from_fn(|_| more.between(0.3, 1.0) as f32),
                overtaking_line: std::array::from_fn(|_| more.below(16)),
                skid_table: std::array::from_fn(|i| (i / 2) as u8),
                blood_table: std::array::from_fn(|i| (i / 3 + 100) as u8),
                light_table: [0; 256],
            },
            participants: [participant; CARS],
            mines: std::array::from_fn(|i| match i {
                0..6 => Mine { x: more.below(WIDTH), y: more.below(HEIGHT), ..Mine::default() },
                _ => Mine::default(),
            }),
            progress: Progress { mine_count: 6, ..Progress::default() },
            laps: 0,
            is_demo: false,
            is_repaired: false,
            is_hard_race: false,
            palette: [0; PALETTE_SIZE],
            pressed: 0,
            typing: &[],
            pedestrians: [Pedestrian::default(); PEDESTRIANS],
            power_ups: [power_up; POWER_UPS],
            sounds: 0,
            player: random.below(4) as usize,
            random: Random(seed ^ 0x5EED),
            surprises: Random(seed ^ 0xCAFE),
        };
        for _ in 0..60 {
            let ground = random.below(16) as u8 | 0x50;
            let (left, top) = (random.below(WIDTH), random.below(HEIGHT));
            let (width, height) = if ground & 0xF < 4 { (random.below(40), random.below(40)) } else { (60, 45) };
            for y in top..(top + height).min(HEIGHT) {
                for x in left..(left + width).min(WIDTH) {
                    scenario.track.ground[(WIDTH * y + x) as usize] = ground;
                }
            }
        }
        for (i, point) in scenario.pictures.cars.iter_mut().enumerate() {
            let place = i as i32 % (SIZE * SIZE);
            let angle = (i as i32 / (SIZE * SIZE) % DIRECTIONS) as f64 * 3.75_f64.to_radians();
            let (x, y) = ((place % SIZE - CENTRE) as f64, (place / SIZE - CENTRE) as f64 / 0.83);
            let ahead = x * angle.sin() + y * angle.cos();
            let aside = x * angle.cos() - y * angle.sin();
            if ahead.abs() < 18.0 && aside.abs() < 8.5 {
                *point = random.below(40) as u8; // also some holes
            }
        }
        for i in 0..CARS {
            scenario.equip(i);
            scenario.place(i);
        }
        scenario
    }

    fn equip(&mut self, index: usize) {
        let random = &mut self.surprises;
        let equipment = &mut self.equipment[index];
        equipment.car_type = random.below(7);
        equipment.engine = random.between(1.5, 9.0) as f32;
        equipment.tire = random.between(0.02, 0.4) as f32;
        equipment.car_size = random.between(14.0, 20.0) as f32;
        equipment.steering_capacity = random.between(1.0, 5.0) as f32;
        equipment.damage_bar = random.below(32767) * 4;
        equipment.armour = random.below(900);
        equipment.turbo_bar = random.below(32767) * 4;
        equipment.rocket = random.below(2);
        equipment.spikes = random.below(2);
        equipment.use_weapons = random.below(2);
        equipment.using_rocket = 0;
    }

    fn place(&mut self, index: usize) {
        let random = &mut self.surprises;
        let car = &mut self.cars[index];
        car.x = random.between(20.0, WIDTH as f64 - 20.0) as f32;
        car.y = random.between(20.0, HEIGHT as f64 - 20.0) as f32;
        (car.previous_x, car.previous_y) = (car.x, car.y);
        car.angle = random.between(0.0, 359.99) as f32;
        car.velocity = random.between(-4.0, 12.0);
        car.has_finished = (random.below(10) == 0) as i32;
        car.blood_on_wheels_timer = random.below(200) - 100;
    }

    /// New keys and surprises, before a step.
    pub fn prepare_step(&mut self, step: usize) {
        self.progress.tick = step % 16;
        for i in 0..CARS {
            let mut keys = self.cars[i].tick_keys[(step + 15) % 16];
            if self.surprises.below(12) == 0 {
                keys ^= 1 << self.surprises.below(7);
            }
            if self.surprises.below(20) == 0 {
                keys |= Keys::ACCELERATE;
            }
            self.cars[i].tick_keys[self.progress.tick] = keys;
            for age in &mut self.cars[i].smoke_left_age {
                *age = (*age + (*age > 0) as i32) % 20;
            }
            let car = &mut self.cars[i];
            if car.push_x.abs() > 100.0 || car.push_y.abs() > 100.0 {
                (car.push_x, car.push_y) = (0.0, 0.0); // of the surprises below
            }
            match self.surprises.below(400) {
                0 => self.place(i),
                1 => self.equip(i),
                2 => self.cars[i].velocity = f64::NAN,
                3 => (self.cars[i].push_x, self.cars[i].push_y) = (12.5, -9.25),
                4 => self.cars[i].push_x = 20000.0,
                5 => self.cars[i].push_y = -5000.0,
                6 => {
                    let other = self.cars[(i + 1) % CARS];
                    let car = &mut self.cars[i];
                    (car.x, car.y) = (other.x + 9.0, other.y - 7.0);
                    (car.previous_x, car.previous_y) = (car.x - 3.0, car.y + 4.0);
                }
                _ => (),
            }
        }
    }

    pub fn race<T>(&mut self, action: impl FnOnce(&mut Race) -> T) -> T {
        action(&mut Race {
            cars: &mut self.cars,
            equipment: &mut self.equipment,
            participants: &mut self.participants,
            mines: &mut self.mines,
            pedestrians: &mut self.pedestrians,
            power_ups: &mut self.power_ups,
            pictures: &self.pictures,
            track: &mut self.track,
            track_name: "TR1",
            player: self.player,
            laps: self.laps,
            money_of_bag: 100,
            progress: &mut self.progress,
            only_mushrooms: false,
            host: &mut Listener { random: &mut self.random, sounds: &mut self.sounds },
        })
    }

    pub fn step(&mut self) {
        self.race(|race| {
            for i in 0..CARS {
                race.move_car(i);
            }
            race.collide_cars();
            race.update_contact_timers();
            race.damage_crashed_cars();
            race.update_wheels();
        })
    }

    /// Whether to balance the engines in this step, with which difficulty and race.
    pub fn prepare_drivers(&mut self, step: usize) -> Option<(i32, bool)> {
        for (i, car) in self.cars.iter_mut().enumerate() {
            car.mushroom_time = (step as i32 * 7 + i as i32 * 200) % 900;
            car.current_lap = (step / 900) as _;
            car.current_zone = (step as i32 / 40 + i as i32 * (step as i32 / 300 % 4 - 1)).clamp(0, 255);
        }
        for equipment in &mut self.equipment {
            if equipment.engine_backup == 0.0 {
                equipment.engine_backup = equipment.engine;
            }
        }
        step.is_multiple_of(16).then_some(((step / 160 % 5) as i32 - 1, step / 800 % 2 == 1))
    }

    pub fn drive(&mut self, balance: Option<(i32, bool)>) {
        let player = self.player;
        self.race(|race| {
            if let Some((difficulty, is_hard_race)) = balance {
                race.balance_computer_engines(difficulty, is_hard_race);
            }
            for i in (0..CARS).filter(|i| *i != player) {
                race.drive_computer_car(i);
            }
        })
    }

    /// Weapons, people and power-ups, and what the C game does to them between the steps. Returns
    /// whether the power-ups are placed or updated in this step.
    pub fn prepare_world(&mut self, step: usize) -> (bool, bool) {
        self.progress.frame = step as i32 + 300;
        self.progress.ticks_since_last_picture = 1 + step as i32 % 5;
        self.progress.is_finished = step % 3000 > 2500;
        self.prepare_things();
        let is_start = step.is_multiple_of(3000);
        if is_start {
            self.prepare_power_ups();
        }
        (is_start, step.is_multiple_of(4))
    }

    fn prepare_power_ups(&mut self) {
        let random = &mut self.surprises;
        for power_up in self.power_ups.iter_mut() {
            power_up.x = if random.below(5) == 0 { 0 } else { 10 + random.below(WIDTH - 20) };
            power_up.y = 10 + random.below(HEIGHT - 20);
        }
        self.participants[0].drug_picked = random.below(2);
    }

    fn prepare_things(&mut self) {
        let random = &mut self.surprises;
        for equipment in &mut self.equipment {
            if equipment.weapon_distance == [0, 0] || random.below(300) == 0 {
                equipment.weapon_angle = [random.below(90) - 45, random.below(90) - 45];
                equipment.weapon_distance = [10 + random.below(12), 10 + random.below(12)];
                equipment.weapon_flame_type = [random.below(3), random.below(3)];
                equipment.active_weapon = random.below(2);
                equipment.weapons_bar = random.below(32767) * 4;
                equipment.mines = random.below(5);
                equipment.damage_bar = equipment.damage_bar.max(20000);
            }
        }
        for car in &mut self.cars {
            if car.velocity.abs() < 0.5 && random.below(30) == 0 {
                car.velocity = random.between(2.0, 9.0);
            }
        }
        let mut kept = 0;
        for i in 0..self.progress.mine_count as usize {
            if self.mines[i].explosion_frame != 0 {
                self.mines[kept] = self.mines[i];
                kept += 1;
            }
        }
        self.progress.mine_count = kept as i32;
        for (i, person) in self.pedestrians.iter_mut().enumerate() {
            if person.x == 0 || (person.is_dead != 0 && random.below(200) == 0) {
                *person = Pedestrian {
                    x: 1 + random.below(WIDTH),
                    y: 1 + random.below(HEIGHT),
                    who: i as i32 % 3,
                    ..Pedestrian::default()
                };
            }
        }
    }

    /// A step without laps and sounds of the cars.
    pub fn whole_step(&mut self, balance: Option<(i32, bool)>, (places, updates): (bool, bool)) {
        let player = self.player;
        self.race(|race| {
            if places {
                race.place_first_power_ups();
            }
            if let Some((difficulty, is_hard_race)) = balance {
                race.balance_computer_engines(difficulty, is_hard_race);
            }
            (0..CARS).filter(|i| *i != player).for_each(|i| race.drive_computer_car(i));
            (0..CARS).for_each(|i| race.move_car(i));
            race.collide_cars();
            (0..CARS).for_each(|i| race.update_mines(i));
            (0..CARS).for_each(|i| race.run_over_pedestrians(i));
            (0..CARS).for_each(|i| race.pick_up_power_ups(i));
            (0..CARS).for_each(|i| race.fire_gun(i));
            race.update_contact_timers();
            race.damage_crashed_cars();
            race.update_wheels();
            if updates {
                race.update_power_ups();
            }
        })
    }

    /// A track with few zones, for the laps.
    pub fn use_laps(&mut self) {
        self.track.zones = 6;
        for (i, zone) in self.track.zone_map.iter_mut().enumerate() {
            *zone = (1 + i as i32 % (WIDTH / 4) * 6 / (WIDTH / 4)) as u8;
        }
    }

    /// Other drivers, on other places. What the C game does while it loads a track.
    pub fn prepare_race(&mut self) {
        const UPGRADES: [(i32, i32); 6] = [(2, 3), (3, 3), (3, 4), (4, 4), (4, 5), (5, 5)]; // of engine and tires
        let random = &mut self.surprises;
        self.laps = 2 + random.below(4);
        self.is_demo = random.below(6) == 0;
        self.is_repaired = false;
        self.is_hard_race = random.below(2) == 0;
        let has_adversary = random.below(5) == 0;
        self.player = if has_adversary { 1 } else { random.below(4) as usize };
        for (i, driver) in self.participants.iter_mut().enumerate() {
            let car_type = random.below(6);
            let (engines, tires) = UPGRADES[car_type as usize];
            driver.car_type = if i == 0 && has_adversary { DUKE_CAR } else { car_type };
            driver.engine = random.below(engines);
            driver.tire = random.below(tires);
            driver.armour = random.below(5);
            driver.difficulty = if i == self.player { 3 } else { random.below(3) };
            driver.damage = if random.below(8) == 0 { 100 } else { random.below(100) };
            driver.colour = [random.below(64), random.below(64), random.below(64)];
            (driver.rocket, driver.spikes, driver.mines) = (random.below(2), random.below(2), random.below(9));
            driver.use_weapons = random.below(2);
            let name: &[u8] = [b"DUKE NUKEM", b"SAM SPEED\0", b"I\0\0\0\0\0\0\0\0\0"][random.below(3) as usize];
            for (letter, new) in driver.name.iter_mut().zip(name) {
                *letter = *new as _;
            }
        }
        for car in &mut self.cars {
            *car = unsafe { std::mem::zeroed() };
            car.direction = random.below(DIRECTIONS);
            car.x = random.between(40.0, WIDTH as f64 - 40.0) as f32;
            car.y = random.between(40.0, HEIGHT as f64 - 40.0) as f32;
        }
        self.progress.was_lapped = false;
        self.progress.lap = LapTime::default();
        self.progress.best_lap = LapTime::default();
        let seconds = random.below(4);
        self.progress.record = LapTime { minutes: 0, seconds, hundredths: seconds * 7 };
        self.prepare_power_ups();
    }

    pub fn start_race(&mut self) {
        start::equip_cars(&mut self.equipment, &self.participants, CARS, self.player, None);
        self.progress.reset();
        start::reset_mines(&mut self.mines);
        start::set_car_colours(&mut self.palette, &self.equipment);
        start::place_cars(&mut self.cars, &self.equipment, &self.participants);
        self.race(|race| {
            race.place_first_power_ups();
            race.start_engine_sound();
        });
        self.progress.all_computer_driven = self.is_demo;
    }

    /// The steps until the next picture, with the keys of the player in each, and what is typed.
    pub fn prepare_picture(&mut self, number: usize) -> (Vec<Keys>, u8) {
        const WORDS: [&[u8]; 6] = [
            b"\x20\x13\x16\x22",
            b"\x20\x13\x17\x31\x25",
            b"\x20\x13\x16\x30",
            b"\x20\x13\x1E\x22",
            b"\x20\x13\x12\x1E\x20",
            b"\x20\x13\x9E",
        ];
        self.prepare_step(number);
        self.prepare_things();
        self.progress.light = Light::Go;
        self.progress.count_down_last_lap();
        self.race(|race| race.count_time());
        if self.progress.frame == 0 {
            self.progress.frame = 170; // a short countdown
        }
        for power_up in &mut self.power_ups {
            power_up.label_time -= (power_up.label_time > 0) as i32;
        }
        let random = &mut self.surprises;
        for car in &mut self.cars {
            car.impact_frame = 0;
            if random.below(12) == 0 {
                car.current_zone = 6 * car.x as i32 / WIDTH; // so that they get around
            }
        }
        let steps = match random.below(60) {
            0 => 0,
            1 => 17,
            _ => 1 + random.below(5),
        };
        let steps = (0..steps).map(|_| {
            if random.below(12) == 0 {
                self.pressed ^= 1 << random.below(7);
            }
            if random.below(20) == 0 {
                self.pressed |= Keys::ACCELERATE;
            }
            let mut keys = self.pressed;
            if keys & Keys::MINE != 0 {
                keys &= !Keys::BRAKE; // both together are the horn, which has its own key
            }
            if random.below(40) == 0 { Keys(keys | Keys::HORN) } else { Keys(keys) }
        });
        let steps = steps.collect();
        if self.typing.is_empty() && random.below(80) == 0 {
            self.typing = WORDS[random.below(6) as usize];
        }
        let (key, rest) = self.typing.split_first().map_or((0, self.typing), |(key, rest)| (*key, rest));
        self.typing = rest;
        (steps, key)
    }

    /// A turn of the loop of the race.
    pub fn run_picture(&mut self, (steps, key): (Vec<Keys>, u8)) {
        for pressed in steps {
            self.progress.add_step(&mut self.cars[self.player], pressed);
        }
        let is_hard_race = self.is_hard_race;
        self.is_repaired |= self.is_demo && key != 0;
        let is_repaired = self.is_repaired;
        self.race(|race| {
            race.advance(is_hard_race);
            race.check_cheats(key);
            if is_repaired {
                race.equipment[race.player].damage_bar = FULL_BAR;
            }
            race.count_down_mushrooms();
        });
    }

    pub fn end_race(&mut self, gives_up: bool) {
        self.race(|race| {
            if gives_up {
                race.give_up_position();
            }
            race.keep_results();
        });
    }

    pub fn race_state(&self) -> String {
        let p = &self.progress;
        let clock = (p.pending_ticks, p.ticks_to_simulate, p.tick, p.race_tick, p.frame, p.all_computer_driven);
        let end = (p.is_finished, p.steps_after_end, p.was_lapped, p.engine_pitch);
        let laps = (p.lap, p.best_lap, p.record, p.lap_ticks, p.last_lap_ticks, p.last_lap_shown, p.record_delay);
        format!("{} {clock:?} {end:?} {laps:?} {:?}", self.world_state(), self.palette)
    }

    pub fn world_state(&self) -> String {
        format!(
            "{} {:?} {:?} {} {:?} {:?} {} {:x}",
            self.state(),
            self.participants,
            self.mines,
            self.progress.mine_count,
            self.pedestrians,
            self.power_ups,
            self.progress.power_up_wait,
            self.sounds
        )
    }

    /// The whole state. Two numbers only have the same text if all their bits are the same.
    pub fn state(&self) -> String {
        format!(
            "{:?} {:?} {} {} {}",
            self.cars, self.equipment, self.progress.rocket_frames, self.progress.skid_volume, self.random.0
        )
    }

    /// FNV-1a.
    pub fn checksum(&self, state: String) -> u64 {
        state
            .bytes()
            .chain(self.track.picture.iter().copied())
            .fold(0xCBF29CE484222325, |sum, byte| (sum ^ byte as u64).wrapping_mul(0x100000001B3))
    }
}
