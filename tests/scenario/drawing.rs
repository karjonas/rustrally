//! Made-up pictures of a race: everything that can be drawn appears at random, on a track whose
//! files are made up too.

use super::Random;
use rustrally::drawing::effects::draw_mushroom_wave;
use rustrally::drawing::fades::{self, Palette, TiltedTrack};
use rustrally::drawing::frame::WINDOW_SIZE;
use rustrally::drawing::message::{Lines, Message, POPUP_SIZE};
use rustrally::drawing::scenery::Scenery;
use rustrally::drawing::shadows::Shadows;
use rustrally::drawing::status_bar::StatusBar;
use rustrally::drawing::{Drawing, Options, load_letters};
use rustrally::files::Files;
use rustrally::race::car::*;
use rustrally::race::pedestrians::{PEDESTRIANS, Pedestrian};
use rustrally::race::pictures::Pictures;
use rustrally::race::power_ups::{POWER_UPS, PowerUp};
use rustrally::race::sounds::Sound;
use rustrally::race::start;
use rustrally::race::track::{Track, TrackInfo};
use rustrally::race::{Host, Moment, Progress, Race};

/// The time goes on while something is drawn.
struct Watch<'a> {
    now: &'a mut i32,
    steps: &'a mut Random,
    sounds: &'a mut u64,
}

impl Host for Watch<'_> {
    fn random(&mut self) -> i32 {
        0
    }

    fn play(&mut self, sound: Sound) {
        if let Sound::Play { channel, number, volume, pitch } = sound {
            for value in [channel, number, volume, pitch] {
                *self.sounds = (*self.sounds ^ value as u64).wrapping_mul(0x100000001B3);
            }
        }
    }

    fn clock(&mut self, _: Moment) -> i32 {
        if self.steps.below(40) == 0 {
            *self.now += self.steps.below(4);
        }
        *self.now
    }
}

//--- Files ------------------------------------------------------------------

const WIDTH: i32 = 640;
const HEIGHT: i32 = 400;

/// They are not packed.
pub struct MadeUpFiles;

impl Files for MadeUpFiles {
    fn read(&mut self, _archive: &str, file: &str) -> Vec<u8> {
        let random = &mut Random(file.bytes().fold(7, |seed, letter| seed * 31 % 65521 + letter as u32));
        match file.split_once('-').map_or("", |(_, file)| file) {
            "INF.BIN" => bytes_of(&track_info(random)),
            "SHA.BPK" => bytes_of(&shadows(random)),
            "SCE.BPK" => scenery(random),
            _ => noise(random, 400_000),
        }
    }

    fn unpacked(&mut self, packed: &[u8], start: usize, size: usize) -> Vec<u8> {
        let mut bytes: Vec<_> = packed.iter().skip(start).take(size).copied().collect();
        bytes.resize(size, 0);
        bytes
    }
}

fn bytes_of(numbers: &[i32]) -> Vec<u8> {
    numbers.iter().flat_map(|number| number.to_le_bytes()).collect()
}

/// In rows of one colour, and a part of them transparent.
fn noise(random: &mut Random, size: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size {
        let colour = if random.below(3) == 0 { 0 } else { random.below(256) as u8 };
        bytes.extend(std::iter::repeat_n(colour, 1 + random.below(6) as usize));
    }
    bytes.truncate(size);
    bytes
}

fn track_info(random: &mut Random) -> Vec<i32> {
    let mut numbers = vec![WIDTH, HEIGHT, 40];
    for _ in 0..CARS {
        numbers.extend([40 + random.below(WIDTH - 80), 40 + random.below(HEIGHT - 80), random.below(DIRECTIONS)]);
    }
    for _ in 0..POWER_UPS {
        numbers.extend([random.below(WIDTH), random.below(HEIGHT)]);
    }
    for i in 0..PEDESTRIANS as i32 {
        numbers.extend([random.below(WIDTH), random.below(HEIGHT), i % 3, random.below(3)]);
    }
    numbers
}

fn shadows(random: &mut Random) -> Vec<i32> {
    const TRIANGLES: i32 = 40;
    let mut numbers = vec![3 * TRIANGLES, TRIANGLES];
    for size in [WIDTH, HEIGHT] {
        for _ in 0..TRIANGLES {
            let middle = random.below(size);
            numbers.extend((0..3).map(|_| middle + random.below(60) - 30));
        }
    }
    numbers.extend([0; 3 * TRIANGLES as usize]); // the height
    for corner in 0..3 {
        numbers.extend((0..TRIANGLES).map(|i| 3 * i + corner));
    }
    numbers
}

/// Pyramids with a picture on some sides.
fn scenery(random: &mut Random) -> Vec<u8> {
    const OBJECTS: i32 = 25;
    const VERTICES: usize = 75;
    const TRIANGLES: usize = 100;
    const UNIT: i32 = 256;
    let mut bytes = vec![OBJECTS as u8];
    for _ in 0..OBJECTS {
        let size = UNIT * (5 + random.below(40));
        let (mut x, mut y, mut depth) = ([0; VERTICES], [0; VERTICES], [0; VERTICES]);
        x[..5].copy_from_slice(&[-size, size, size, -size, random.below(size)]);
        y[..5].copy_from_slice(&[-size, -size, size, size, random.below(size)]);
        depth[..5].copy_from_slice(&[UNIT, UNIT, UNIT, UNIT, 130 + random.below(120)]);
        let (mut corners, mut colours) = ([[0; TRIANGLES]; 3], [0; TRIANGLES]);
        for i in 0..4 {
            (corners[0][i], corners[1][i], corners[2][i]) = (i as i32, (i as i32 + 1) % 4, 4);
            colours[i] = [0x80, 0x8A, random.below(256)][random.below(3) as usize];
        }
        let mut numbers = vec![5, 4];
        numbers.extend(x.into_iter().chain(y).chain(depth).chain([-2 * size, 2 * size, -2 * size, 2 * size]));
        numbers.extend(corners.into_iter().flatten().chain(colours));
        numbers.extend([random.below(WIDTH), random.below(HEIGHT)]);
        numbers.resize(numbers.len() + 2 + 2 * VERTICES + 1 + 2, 0);
        bytes.extend(bytes_of(&numbers));
    }
    let pictures = 20;
    bytes.push(pictures);
    for i in 0..pictures as i32 {
        let (width, height) = (8 + random.below(30), 8 + random.below(30));
        let (x, y, depth) = (UNIT * random.below(WIDTH), UNIT * random.below(HEIGHT), 200 + random.below(56));
        bytes.extend(bytes_of(&[width, height, 1500 * i, x, y, depth, 0, 0, 0, random.below(OBJECTS), random.below(4)]));
    }
    bytes.extend(noise(random, 390_000));
    bytes
}

//--- A race -----------------------------------------------------------------

pub struct Scene {
    pub cars: [Car; CARS],
    pub equipment: [Equipment; CARS],
    pub participants: [Participant; CARS],
    pub mines: [Mine; MINES],
    pub pedestrians: [Pedestrian; PEDESTRIANS],
    pub power_ups: [PowerUp; POWER_UPS],
    pub track: Track,
    pub track_name: &'static str,
    pub palette: Palette,
    pub pictures: Pictures,
    pub drawing: Drawing,
    pub progress: Progress,
    pub options: Options,
    pub has_status_bar: bool,
    pub number_of_cars: usize,
    pub player: usize,
    pub empty_message: Vec<u8>,
    pub window: Vec<u8>,
    pub sounds: u64, // a checksum of them
    pub now: i32,    // the clock
    pub clock: Random,
    random: Random,
}

impl Scene {
    pub fn new(seed: u32, files: &mut dyn Files, track_name: &'static str, is_reversed: bool) -> Scene {
        const NAMES: [&[u8]; 4] = [b"DUKE NUKEM", b"SAM SPEED", b"I", b"MIC SINISTE"];
        let mut random = Random(seed);
        let number_of_cars = 1 + random.below(5).min(3) as usize;
        let player = random.below(number_of_cars as i32) as usize;
        let mut participants = [Participant::default(); CARS];
        let mut equipment = [Equipment::default(); CARS];
        for (i, car) in equipment.iter_mut().enumerate() {
            for (letter, new) in car.name.iter_mut().zip(NAMES[random.below(4) as usize]) {
                *letter = *new as _;
            }
            participants[i].name = car.name;
            car.car_type = random.below(if i == player { 6 } else { 7 });
            (car.spikes, car.use_weapons, car.rocket) = (random.below(2), random.below(2), 1);
            car.engine = random.between(1.5, 9.0) as f32;
            car.car_size = random.between(14.0, 20.0) as f32;
            car.colour = std::array::from_fn(|_| random.below(64));
            car.weapons_number = 1 + random.below(2);
            car.weapon_flame_type = [random.below(6), random.below(6)];
        }

        let info = TrackInfo::load(files, track_name);
        let mut cars = [Car::default(); CARS];
        let mut power_ups: [PowerUp; POWER_UPS] = unsafe { std::mem::zeroed() }; // only numbers
        let mut pedestrians = [Pedestrian::default(); PEDESTRIANS];
        info.place(&mut cars, &mut power_ups, &mut pedestrians);
        let (mut track, mut palette) = Track::load(files, track_name, &info, is_reversed);
        let file_of_car =
            |car_type: i32| ["KUPLA", "PICKUP", "SEDAN", "CAMARO", "PORCHE", "LOTUS", "SPECIAL"][car_type as usize].to_string();
        let mut pictures = Pictures::load(files, &equipment[..number_of_cars], &file_of_car, is_reversed);
        let mut shadows = Shadows::load(files, track_name);
        let mut scenery = Scenery::load(files, track_name);
        start::set_car_colours(&mut palette, &equipment);
        scenery.prepare();
        if is_reversed {
            track.reverse(&mut cars, &mut power_ups, &mut pedestrians);
            pictures.reverse();
            shadows.reverse(&track);
            scenery.reverse(&track);
        }
        for (car, place) in cars.iter_mut().zip(1..) {
            car.race_position = place;
        }
        let mut status_bar = StatusBar::load(files, player, &equipment[player]);
        status_bar.reset(&cars[..number_of_cars], player);
        Scene {
            cars,
            equipment,
            participants,
            mines: [Mine::default(); MINES],
            pedestrians,
            power_ups,
            track,
            track_name,
            palette,
            pictures,
            drawing: Drawing { letters: load_letters(files), shadows, scenery, status_bar, ..Drawing::default() },
            progress: Progress { frame: 200 * random.below(2), ..Progress::default() },
            options: Options { shadows: true, pictures: true, cutout: true },
            has_status_bar: true,
            number_of_cars,
            player,
            empty_message: files.picture("ENGINE.BPA", "GEN-MES.BPK", POPUP_SIZE),
            window: vec![0; WINDOW_SIZE],
            sounds: 0,
            now: 0,
            clock: Random(seed ^ 0xC10C),
            random,
        }
    }

    /// What happens until the next picture.
    pub fn prepare(&mut self, number: usize) {
        for i in 0..self.number_of_cars {
            self.move_car(i);
            self.change_car(i, number);
        }
        self.place_things();
        let random = &mut self.random;
        let cars = self.number_of_cars as i32;
        if random.below(40) == 0 {
            let (a, b) = (random.below(cars) as usize, random.below(cars) as usize);
            (self.cars[a].race_position, self.cars[b].race_position) = (self.cars[b].race_position, self.cars[a].race_position);
        }
        self.has_status_bar ^= random.below(70) == 0;
        self.options.shadows ^= random.below(50) == 0;
        self.options.pictures ^= random.below(50) == 0;
        let progress = &mut self.progress;
        progress.race_tick += if random.below(30) == 0 { random.below(40) } else { random.below(5) };
        progress.frame += random.below(5);
        progress.is_finished ^= random.below(60) == 0;
        if random.below(60) == 0 {
            (progress.last_lap_ticks, progress.last_lap_shown) = (random.below(32767), random.below(200));
        }
        if random.below(100) == 0 {
            progress.lap_ticks = 3 * random.below(32767);
        }
    }

    fn move_car(&mut self, index: usize) {
        let random = &mut self.random;
        let (width, height) = (self.track.width as f64, self.track.height as f64);
        let player = self.cars[self.player];
        let car = &mut self.cars[index];
        let (mut x, mut y) = (car.x as f64, car.y as f64);
        if random.below(25) == 0 {
            if index == self.player || random.below(3) == 0 {
                (x, y) = (random.between(21.0, width - 21.0), random.between(21.0, height - 21.0));
            } else {
                (x, y) = (player.x as f64 + random.between(-200.0, 200.0), player.y as f64 + random.between(-130.0, 130.0));
            }
        }
        car.velocity = match random.below(200) {
            0 => random.between(-5.0, 40.0),
            _ => (car.velocity + random.between(-1.0, 1.2)).clamp(-4.0, 14.0),
        };
        car.angle = (car.angle as f64 + random.between(-9.0, 9.0)).rem_euclid(359.99) as f32;
        let front = (car.angle as f64 + 180.0) * 0.0175;
        car.x = (x + libm::sin(front) * car.velocity).clamp(1.0, width - 1.0) as f32;
        car.y = (y + libm::cos(front) * car.velocity).clamp(1.0, height - 1.0) as f32;
        car.direction = (car.angle as f64 / 3.75) as i32 % DIRECTIONS;
        car.picture_offset = SIZE * SIZE * (DIRECTIONS * index as i32 + car.direction);
    }

    fn change_car(&mut self, index: usize, number: usize) {
        let random = &mut self.random;
        let car = &mut self.cars[index];
        let (x, y) = (car.x as i32, car.y as i32);
        car.has_finished ^= (random.below(60) == 0) as i32;
        if random.below(50) == 0 {
            car.current_lap = random.below(10) as _;
        }
        car.mushroom_time = if number / 60 % 4 == 3 { 100 } else { 0 };
        let mut near = |x: i32| x + random.below(30) - 15;
        (car.gun_flame_x, car.gun_flame_y) = (near(x), near(y));
        for i in 0..SMOKE_PUFFS {
            if (number + i).is_multiple_of(12) {
                (car.smoke_left_age[i], car.smoke_left_x[i], car.smoke_left_y[i]) = (1, near(x), near(y));
                (car.smoke_right_age[i], car.smoke_right_x[i], car.smoke_right_y[i]) = (2, near(x), near(y));
            }
        }
        if random.below(8) == 0 {
            car.impact_frame = 1 + 3 * random.below(6);
            (car.impact_x, car.impact_y) = (x + random.below(60) - 30, y + random.below(60) - 30);
        }
        car.draw_flames = random.below(2);
        let equipment = &mut self.equipment[index];
        equipment.using_rocket = random.below(2);
        equipment.mines = random.below(9);
        for bar in [&mut equipment.turbo_bar, &mut equipment.weapons_bar] {
            *bar = match random.below(80) {
                0 => 100 * random.below(1025),
                _ => (*bar + random.below(4000) - 2000).clamp(0, 102400),
            };
        }
        match random.below(120) {
            0 => equipment.damage_bar = 0,
            1 | 2 => equipment.damage_bar = 100 * random.below(1025),
            _ => (),
        }
    }

    /// Mines, people and labels, most of them near the player.
    fn place_things(&mut self) {
        let random = &mut self.random;
        let player = self.cars[self.player];
        let near = |random: &mut Random| (player.x as i32 + random.below(240) - 120, player.y as i32 + random.below(180) - 90);
        let mines = &mut self.progress.mine_count;
        if random.below(6) == 0 && *mines < 30 {
            let (x, y) = near(random);
            let explosion_frame = if random.below(4) == 0 { -1 } else { 0 };
            self.mines[*mines as usize] = Mine { x, y, explosion_frame, explosion_tick: self.now };
            *mines += 1;
        }
        for mine in &mut self.mines[..*mines as usize] {
            if mine.explosion_frame == -1 && random.below(30) == 0 {
                mine.explosion_frame = 0;
            }
        }
        for power_up in &mut self.power_ups {
            if random.below(30) == 0 {
                (power_up.x, power_up.y) = near(random);
                power_up.label_time = 1 + random.below(140);
                power_up.label_kind = random.below(9);
                power_up.repair_percentage = random.below(100);
            }
        }
        for (person, who) in self.pedestrians.iter_mut().zip((0..3).cycle()) {
            if random.below(40) == 0 {
                let (x, y) = near(random);
                let is_dead = (random.below(3) == 0) as i32;
                *person = Pedestrian { x: x.max(0), y: y.max(0), who, is_dead, picture_time: self.now, ..Pedestrian::default() };
            }
        }
    }

    pub fn draw(&mut self) {
        let mut race = Race {
            cars: &mut self.cars[..self.number_of_cars],
            equipment: &mut self.equipment,
            participants: &mut self.participants,
            mines: &mut self.mines,
            pedestrians: &mut self.pedestrians,
            power_ups: &mut self.power_ups,
            pictures: &self.pictures,
            track: &mut self.track,
            track_name: self.track_name,
            player: self.player,
            laps: 4,
            money_of_bag: 75,
            only_mushrooms: false,
            progress: &mut self.progress,
            host: &mut Watch { now: &mut self.now, steps: &mut self.clock, sounds: &mut self.sounds },
        };
        self.drawing.update_camera(&race);
        self.drawing.draw_scene(&mut race, self.options);
        self.drawing.draw_signs(&mut race);
    }

    pub fn show(&mut self) {
        let Drawing { frame, view, .. } = &self.drawing;
        if self.cars[self.player].mushroom_time > 0 {
            draw_mushroom_wave(&mut self.window, frame, view, &mut self.progress.mushroom_angle);
        } else {
            frame.copy_to(&mut self.window);
        }
    }

    pub fn slide_status_bar(&mut self) {
        self.drawing.slide_status_bar(self.has_status_bar, self.progress.ticks_since_last_picture);
    }

    /// Of all that this picture can become when the race starts or ends or with a message.
    pub fn checksum_of_transitions(&mut self, number: usize) -> u64 {
        const LINES: Lines = ["", "SOME TEXT", "", "IN A MESSAGE: 0123456789 $%", "", "", "", "", "THE LAST LINE"];
        let mut sum = Checksum::new();
        let angle = 1.0 + (number * 7 % 90) as f32;
        let picture = self.window.clone();
        for is_upside_down in [false, true] {
            TiltedTrack::new(&self.drawing.frame, is_upside_down).draw(&mut self.window, angle);
            sum.add(&self.window);
        }
        fades::draw_turned_picture(&mut self.window, &picture, 5.0 + number as f64 / 1000.0);
        sum.add(&self.window);

        let greys = fades::greys(&self.palette);
        let mut shown = fades::grey_track(&self.palette, &greys, self.player, angle);
        sum.add(&shown);
        fades::flash_car(&mut shown, &self.palette, self.player, 150);
        fades::mix_colours(&mut shown, &self.palette, &greys, self.player, 200);
        sum.add(&shown);
        sum.add(&fades::darkened(&self.palette, angle as f64 / 90.0));
        sum.add(&fades::dimmed(&self.palette, 41));

        let (random, left) = (&mut || self.random.next(), self.drawing.view.left);
        let mut message = Message::new(&self.empty_message, &self.drawing.letters, &LINES, &self.drawing.frame, left, random);
        while !message.fly_in(3) {
            message.show(&mut self.window);
            sum.add(&self.window);
        }
        message.break_apart(random);
        while message.fall(2) {
            message.show(&mut self.window);
            sum.add(&self.window);
        }
        sum.0
    }

    pub fn checksum(&self) -> u64 {
        let mut sum = Checksum::new();
        for y in 0..rustrally::drawing::frame::VIEW_HEIGHT {
            sum.add(self.drawing.frame.row(0, y, rustrally::drawing::frame::VIEW_WIDTH));
        }
        sum.add(&self.window);
        sum.add(&self.sounds.to_le_bytes());
        sum.0
    }
}

/// FNV-1a.
pub struct Checksum(pub u64);

impl Checksum {
    fn new() -> Checksum {
        Checksum(0xCBF29CE484222325)
    }

    fn add(&mut self, bytes: &[u8]) {
        self.0 = bytes.iter().fold(self.0, |sum, byte| (sum ^ *byte as u64).wrapping_mul(0x100000001B3));
    }
}
