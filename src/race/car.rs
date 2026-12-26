//! A car in the race. The checksums of examples/replay.rs are made of the bytes of these structures, so the
//! order and the types of their fields have to stay.
pub const CARS: usize = 4;
pub const DUKE_CAR: i32 = 6; // the car type of the adversary, always the first car

/// Pictures of cars are 40x40 points, one for each of 96 directions. Colours below `SOLID` are not
/// the car.
pub const SIZE: i32 = 40;
pub const CENTRE: i32 = SIZE / 2;
pub const DIRECTIONS: i32 = 96;
pub const SOLID: u8 = 4;

/// What a driver does, one bit each.
#[derive(Clone, Copy, Debug)]
pub struct Keys(pub i32);

impl Keys {
    pub const ACCELERATE: i32 = 0x01;
    pub const BRAKE: i32 = 0x02;
    pub const LEFT: i32 = 0x04;
    pub const RIGHT: i32 = 0x08;
    pub const TURBO: i32 = 0x10;
    pub const GUN: i32 = 0x20;
    pub const MINE: i32 = 0x40;
    pub const HORN: i32 = Keys::BRAKE | Keys::MINE;

    pub fn has(self, key: i32) -> bool {
        self.0 & key == key
    }
}

/// Points around a car where the ground is looked at.
pub const PROBE_FRONT_LEFT: usize = 0;
pub const PROBE_FRONT_RIGHT: usize = 1;
pub const PROBE_BACK_LEFT: usize = 2;
pub const PROBE_BACK_RIGHT: usize = 3;
pub const PROBE_FRONT: usize = 6;
pub const PROBES: usize = 7;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Probe {
    pub x: f32, // from the position before the step
    pub y: f32,
}

pub const WHEEL_FRONT_RIGHT: usize = 0;
pub const WHEEL_FRONT_LEFT: usize = 1;
pub const WHEEL_BACK_LEFT: usize = 2;
pub const WHEEL_BACK_RIGHT: usize = 3;
pub const WHEELS: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    pub x: i32,
    pub y: i32,
    pub last_x: f32, // in the previous step, where its track mark ended
    pub last_y: f32,
}

pub const SMOKE_PUFFS: usize = 16;

pub const MINES: usize = 32;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Mine {
    pub x: i32,
    pub y: i32,
    pub explosion_frame: i32,
    pub explosion_tick: i32,
}

/// What the menus say about a driver in the race, and what they get back.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Participant {
    pub name: [u8; 12],
    pub money_picked: i32, // bags
    pub damage: i32,       // in percent
    pub engine: i32,       // the levels of the parts
    pub tire: i32,
    pub armour: i32,
    pub rocket: i32,
    pub spikes: i32,
    pub mines: i32,
    pub use_weapons: i32,
    pub car_type: i32,
    pub colour: [i32; 3],
    pub race_position: i32,
    pub difficulty: i32,
    pub is_circuit_reversed: i32,
    pub drug_picked: i32,
}

/// Without the zeros behind it.
pub fn letters_of_name(name: &[u8]) -> Vec<u8> {
    name.iter().copied().take_while(|letter| *letter != 0).collect()
}

impl Participant {
    pub fn is_duke(&self) -> bool {
        letters_of_name(&self.name) == b"DUKE NUKEM"
    }
}

/// What a car can do, and what it has left.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Equipment {
    pub car_type: i32,
    pub engine: f32,
    pub engine_backup: f32, // without what changes it during the race
    pub tire: f32,
    pub car_size: f32,
    pub steering_capacity: f32, // the better the car, the smaller
    pub damage_bar: i32,        // 0 when the car is wrecked
    pub armour: i32,
    pub rocket: i32,
    pub spikes: i32,
    pub mines: i32,
    pub use_weapons: i32,
    pub weapons_bar: i32,
    pub turbo_bar: i32,
    pub colour: [i32; 3],
    pub name: [u8; 12],
    pub money_picked: i32,
    pub race_position: i32,
    pub using_rocket: i32,
    pub weapons_number: i32, // one or two guns
    pub active_weapon: i32,
    pub weapon_angle: [i32; 2], // where the guns are, from the middle of the car
    pub weapon_distance: [i32; 2],
    pub weapon_flame_type: [i32; 2],
}

pub const FULL_BAR: i32 = 102400; // of damage, weapons or turbo

/// Where a car is and what it does.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub current_zone: i32,
    pub screen_x: i32,
    pub screen_y: i32,
    pub direction: i32,      // the number of its picture
    pub picture_offset: i32, // in the pictures of all the cars
    pub wall_contact: i32,
    pub car_contact_x: i32,
    pub car_contact_y: i32,

    pub tick_keys: [i32; 16], // pressed in each step since the last picture, see `Keys`
    pub last_keys: [i32; 64], // a ring of the last ones
    pub last_keys_index: i32,
    pub last_keys_previous_index: i32,

    pub steering_angle: f32, // of one step
    pub angle: f32,          // in degrees
    pub velocity: f64,
    pub x: f32,
    pub y: f32,
    pub lateral_slide: f32,
    pub steering_time: f32, // how long it has been steering, from -36 (right) to 36 (left)
    pub probes: [Probe; PROBES],
    pub push_x: f32, // from the ground and the other cars
    pub push_y: f32,
    pub spin: f32,

    pub current_lap: i8,
    pub race_position: i8,
    pub has_finished: i32,
    pub wheels: [Wheel; WHEELS],
    pub previous_x: f32,
    pub previous_y: f32,
    pub previous_angle: f32,
    pub advance_x: f32,
    pub advance_y: f32,

    // Getting out of a wall or another car
    pub escape_x: i32,
    pub escape_y: i32,
    pub escape_radius: i32,
    pub escape_attempts: i32,
    pub collision_x: i32,
    pub collision_y: i32,

    pub computer_brake_timer: i32,
    pub computer_turbo_timer: i32,
    pub wall_type: i32,
    pub wall_contact_timer: i32,
    pub car_contact_timer: i32,
    pub engine_pitch_range: i32,
    pub computer_mine_timer: i32, // until the computer drops the next mine
    pub mine_wait_ticks: i32,

    // The last three places where a shot hit, and the flames of the guns
    pub impact_frame: i32,
    pub impact_frame_previous: i32,
    pub impact_frame_oldest: i32,
    pub draw_flames: i32,
    pub impact_x: i32,
    pub impact_y: i32,
    pub impact_previous_x: i32,
    pub impact_previous_y: i32,
    pub impact_oldest_x: i32,
    pub impact_oldest_y: i32,
    pub gun_flame_x: i32,
    pub gun_flame_y: i32,
    pub sprite_burn_offset: i32,
    pub flame_frame_time: i32,

    pub smoke_left_age: [i32; SMOKE_PUFFS], // of the wheels at the back; 0 without smoke
    pub smoke_right_age: [i32; SMOKE_PUFFS],
    pub smoke_left_x: [i32; SMOKE_PUFFS],
    pub smoke_right_x: [i32; SMOKE_PUFFS],
    pub smoke_left_y: [i32; SMOKE_PUFFS],
    pub smoke_right_y: [i32; SMOKE_PUFFS],
    pub smoke_step: i32,

    pub mushroom_time: i32, // how long the driver still sees colours
    pub blood_on_wheels_timer: i32,
    pub horn_sound_playing: i32,
    pub computer_honks: i32,
}

impl Default for Car {
    fn default() -> Car {
        // SAFETY: there are only numbers in it, and they are 0.
        unsafe { std::mem::zeroed() }
    }
}

impl Car {
    /// Its picture, in the pictures of all the cars. A very hard hit can turn a car by more than one
    /// round in a step. The original looks beside its pictures then, here it starts again.
    pub fn picture<'a>(&self, pictures: &'a [u8]) -> &'a [u8] {
        let start = self.picture_offset.rem_euclid(pictures.len() as i32) as usize;
        &pictures[start..start + (SIZE * SIZE) as usize]
    }

    /// Whether a point is on the bodywork. It is given from the middle of the car.
    pub fn has_bodywork_at(&self, pictures: &[u8], dx: i32, dy: i32) -> bool {
        dx.abs() < CENTRE && dy.abs() < CENTRE && self.picture(pictures)[(SIZE * (dy + CENTRE) + dx + CENTRE) as usize] >= SOLID
    }
}
