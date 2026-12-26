//! What the cars of a race start with, and what is kept of them afterwards.

use super::Race;
use super::car::*;
use crate::diagnostics::finite_or;
use crate::numbers::to_int;

pub const PALETTE_SIZE: usize = 768;

const PERCENT: i32 = 1024;
const MOST_ARMOUR: i32 = 900;
const EXTRA_ARMOUR_OF_PLAYER: i32 = 100;
/// Every car has its own colours in the palette.
pub const FIRST_CAR_COLOUR: usize = 15;
pub const COLOURS_OF_CAR: usize = 2 * SHADES;
const SHADES: usize = 5;
const BRIGHTEST: i32 = 63;

//--- Tables -----------------------------------------------------------------
// All of them were compared with the original game. The opponents depend on the difficulty of the
// game. The player always has the fourth line.

const DIFFICULTIES: usize = 4;
const NORMAL_CARS: usize = 6;
type Upgrades = [[f64; 5]; NORMAL_CARS];

const ARMOUR_OF_UPGRADE: [[i32; 5]; DIFFICULTIES] =
    [[360, 370, 430, 460, 510], [440, 450, 460, 470, 520], [510, 520, 530, 580, 600], [240, 280, 330, 380, 440]];
const ARMOUR_OF_CAR: [[i32; NORMAL_CARS]; DIFFICULTIES] = [
    [120, 130, 140, 230, 300, 350],
    [130, 135, 140, 230, 300, 350],
    [150, 155, 160, 230, 300, 350],
    [150, 190, 240, 290, 360, 400],
];
const CAR_SIZES: [f32; NORMAL_CARS] = [8.3, 9.7, 9.0, 10.5, 8.5, 9.2];

/// The smaller the number, the better it turns.
const STEERING_OF_CAR: [[f64; NORMAL_CARS]; DIFFICULTIES] = [
    [1.8, 1.7, 1.6, 1.55, 1.45, 1.4],
    [1.8, 1.7, 1.6, 1.55, 1.45, 1.4],
    [1.6, 1.5, 1.4, 1.3, 1.25, 1.2],
    [1.75, 1.65, 1.55, 1.5, 1.4, 1.35],
];

/// The top speed. 1 stands for upgrades that a car does not have.
#[rustfmt::skip]
const ENGINES: [Upgrades; DIFFICULTIES] = [
    [[2.55, 2.6, 1.0, 1.0, 1.0], [2.7, 2.75, 2.8, 1.0, 1.0], [2.9, 3.0, 3.1, 1.0, 1.0],
     [3.25, 3.4, 3.55, 3.7, 1.0], [3.7, 3.8, 3.9, 4.0, 1.0], [4.05, 4.1, 4.2, 4.25, 4.3]],
    [[2.65, 2.7, 1.0, 1.0, 1.0], [2.75, 2.8, 2.85, 1.0, 1.0], [2.95, 3.05, 3.15, 1.0, 1.0],
     [3.4, 3.5, 3.6, 3.7, 1.0], [3.7, 3.8, 3.9, 4.0, 1.0], [4.1, 4.2, 4.3, 4.35, 4.4]],
    [[2.8, 2.85, 1.0, 1.0, 1.0], [2.95, 3.0, 3.05, 1.0, 1.0], [3.15, 3.25, 3.35, 1.0, 1.0],
     [3.55, 3.65, 3.75, 3.8, 1.0], [3.8, 3.9, 4.0, 4.1, 1.0], [4.2, 4.3, 4.4, 4.5, 4.6]],
    [[2.5, 2.55, 1.0, 1.0, 1.0], [2.65, 2.7, 2.75, 1.0, 1.0], [2.8, 2.85, 2.9, 1.0, 1.0],
     [3.1, 3.2, 3.3, 3.4, 1.0], [3.5, 3.55, 3.6, 3.7, 1.0], [3.8, 3.9, 4.0, 4.1, 4.2]],
];

/// How much a car slides.
const TIRES_OF_OPPONENTS: Upgrades = [
    [0.5, 0.3, 0.1, 1.0, 1.0],
    [0.5, 0.3, 0.1, 1.0, 1.0],
    [0.8, 0.6, 0.4, 0.2, 1.0],
    [0.8, 0.6, 0.4, 0.2, 1.0],
    [0.8, 0.6, 0.4, 0.2, 0.0],
    [0.8, 0.6, 0.4, 0.2, 0.0],
];
const TIRES_OF_PLAYER: Upgrades = [
    [0.5, 0.3, 0.1, 1.0, 1.0],
    [0.55, 0.3, 0.1, 1.0, 1.0],
    [0.6, 0.5, 0.35, 0.2, 1.0],
    [0.65, 0.55, 0.4, 0.2, 1.0],
    [0.75, 0.6, 0.4, 0.2, 0.0],
    [0.75, 0.6, 0.4, 0.2, 0.0],
];
const TIRES: [Upgrades; DIFFICULTIES] = [TIRES_OF_OPPONENTS, TIRES_OF_OPPONENTS, TIRES_OF_OPPONENTS, TIRES_OF_PLAYER];

/// Where the guns are: the angle from the front of the car and the distance from its middle. By car
/// type, the last one is that of the adversary.
const GUNS: [&[(i32, i32)]; NORMAL_CARS + 1] = [
    &[(22, 8)],
    &[(-18, 17)],
    &[(-40, 7)],
    &[(16, 20), (-17, 20)],
    &[(16, 19), (-17, 19)],
    &[(16, 20), (-17, 20)],
    &[(30, 19), (-30, 19)],
];
const GUN_FLAMES: [i32; NORMAL_CARS + 1] = [0, 1, 2, 3, 4, 5, 4];

//--- Before the race --------------------------------------------------------

fn steering_capacity(steering: f64, engine: i32) -> f32 {
    finite_or(3.75 / (steering - engine as f64 * 0.05), 3.75, "steeringCapacity") as f32
}

impl Equipment {
    fn set_normal_car(&mut self, driver: &Participant, is_player: bool) {
        let (difficulty, car) = (driver.difficulty as usize, driver.car_type as usize);
        self.engine = ENGINES[difficulty][car][driver.engine as usize] as f32;
        self.tire = TIRES[difficulty][car][driver.tire as usize] as f32;
        self.steering_capacity = steering_capacity(STEERING_OF_CAR[difficulty][car], driver.engine);
        self.car_size = CAR_SIZES[car];
        self.armour = ARMOUR_OF_CAR[difficulty][car] + ARMOUR_OF_UPGRADE[difficulty][driver.armour as usize];
        if is_player {
            self.armour += EXTRA_ARMOUR_OF_PLAYER;
        }
        if driver.is_duke() {
            self.armour = to_int(self.armour as f64 * 2.2);
        }
    }

    /// The car of the adversary, the last opponent. It depends on the player, who is the second driver.
    fn set_duke_car(&mut self, driver: &Participant, player: &Participant) {
        const TOP_SPEEDS: [[f32; 3]; 2] = [[4.3, 4.4, 4.5], [4.5, 4.6, 4.7]]; // without and with weapons
        let difficulty = player.difficulty as usize;
        self.engine = TOP_SPEEDS[(player.use_weapons != 0) as usize][driver.difficulty as usize];
        self.tire = 0.0;
        self.steering_capacity = steering_capacity(STEERING_OF_CAR[difficulty][1], player.engine);
        self.car_size = 10.5;
        self.armour = ARMOUR_OF_CAR[difficulty][5] + ARMOUR_OF_UPGRADE[difficulty][4];
    }

    fn mount_guns(&mut self) {
        let car = self.car_type as usize;
        self.weapons_number = GUNS[car].len() as i32;
        for (i, (angle, distance)) in GUNS[car].iter().enumerate() {
            self.weapon_angle[i] = *angle;
            self.weapon_distance[i] = *distance;
            self.weapon_flame_type[i] = GUN_FLAMES[car];
        }
    }
}

/// From what the drivers own. With `most_life` of the opponents, in percent, for tests.
pub fn equip_cars(
    equipment: &mut [Equipment; CARS],
    participants: &[Participant; CARS],
    count: usize,
    player: usize,
    most_life: Option<i32>,
) {
    for (car, driver) in equipment.iter_mut().zip(participants) {
        car.colour = driver.colour;
        // What is behind the end of the name stays, like with strcpy.
        let length = driver.name.iter().position(|letter| *letter == 0).map_or(driver.name.len(), |end| end + 1);
        car.name[..length].copy_from_slice(&driver.name[..length]);
    }
    for (i, (car, driver)) in equipment.iter_mut().zip(participants).take(count).enumerate() {
        let is_player = i == player;
        car.car_type = driver.car_type;
        if driver.car_type == DUKE_CAR {
            car.set_duke_car(driver, &participants[1]);
        } else {
            car.set_normal_car(driver, is_player);
        }
        car.engine_backup = car.engine;
        car.armour = car.armour.min(MOST_ARMOUR);
        car.damage_bar = (100 - driver.damage) * PERCENT;
        if let (Some(life), false) = (most_life, is_player) {
            car.damage_bar = car.damage_bar.min(life * PERCENT);
        }
        car.rocket = driver.rocket;
        car.spikes = driver.spikes;
        car.mines = driver.mines;
        car.use_weapons = driver.use_weapons;
        car.weapons_bar = FULL_BAR;
        car.turbo_bar = FULL_BAR;
        car.money_picked = 0;
        car.using_rocket = 0;
        car.active_weapon = 0;
        car.mount_guns();
    }
}

/// Only the first half of them, like the original.
pub fn reset_mines(mines: &mut [Mine; MINES]) {
    for mine in &mut mines[..MINES / 2] {
        mine.explosion_frame = -1;
        mine.explosion_tick = 0;
    }
}

/// In the palette of the track. The shades go from a tenth of the colour up to it, and from there to
/// almost white.
pub fn set_car_colours(palette: &mut [u8; PALETTE_SIZE], equipment: &[Equipment; CARS]) {
    for (i, car) in equipment.iter().enumerate() {
        if i == 0 && car.car_type == DUKE_CAR {
            continue; // his car has its own colours
        }
        let first = 3 * (FIRST_CAR_COLOUR + COLOURS_OF_CAR * i);
        for shade in 0..SHADES {
            for (part, colour) in car.colour.iter().enumerate() {
                let full = *colour as f64;
                let darkest = full * 0.1;
                let dark = shade as f64 * ((full - darkest) * 0.2) + darkest;
                let light = shade as f64 * ((BRIGHTEST - colour) as f64 * 0.2) + full;
                palette[first + 3 * shade + part] = to_int(dark) as u8;
                palette[first + 3 * (SHADES + shade) + part] = to_int(light) as u8;
            }
        }
    }
}

/// On the starting grid, where the track has put them.
pub fn place_cars(cars: &mut [Car; CARS], equipment: &[Equipment; CARS], participants: &[Participant; CARS]) {
    for (i, car) in cars.iter_mut().enumerate() {
        car.angle = (car.direction as f64 * 3.75) as f32;
        car.previous_angle = car.angle;
        car.picture_offset = SIZE * SIZE * (car.direction + DIRECTIONS * i as i32);
        car.previous_x = car.x;
        car.previous_y = car.y;
        car.current_lap = 1;
        car.race_position = (i + 1) as _;
        car.engine_pitch_range = 5000 * (participants[i].engine + 3);
        car.steering_angle = equipment[i].steering_capacity;
    }
}

//--- After the race ---------------------------------------------------------

impl Race<'_> {
    pub fn keep_results(&mut self) {
        for (car, equipment) in self.cars.iter().zip(self.equipment.iter_mut()) {
            equipment.race_position = car.race_position as _;
        }
        for (driver, car) in self.participants.iter_mut().zip(self.equipment.iter()) {
            driver.damage = 100 - to_int((car.damage_bar as f64 / PERCENT as f64).ceil());
            driver.race_position = car.race_position;
            driver.money_picked = car.money_picked;
        }
    }
}
