//! The track of a race: its pictures, what the ground is like and what the zones mean for the cars.

use super::car::{CARS, Car, DIRECTIONS};
use super::pedestrians::{self, PEDESTRIANS, Pedestrian};
use super::power_ups::{POWER_UPS, PowerUp};
use super::start::PALETTE_SIZE;
use crate::files::{Files, numbers, table};

pub const ZONES: usize = 256;

/// What the ground of a point is made of, in the lower four bits of the map.
pub const WALL_TYPES: i32 = 4; // the numbers below are walls
pub const TURBO: i32 = 11;
pub const PLAIN: i32 = 15; // the road, and all that is not on the map

/// Marks that the wheels leave.
#[derive(Clone, Copy)]
pub enum Mark {
    Skid,
    Blood,
}

pub struct Track {
    pub width: i32,
    pub height: i32,
    pub is_reversed: bool, // the race goes the other way round
    pub picture: Vec<u8>,  // skid marks and blood are painted on it
    pub ground: Vec<u8>,   // the kind of ground of each point
    pub zone_map: Vec<u8>, // the zone of each place, with a quarter of the width and height
    pub zone_map_width: i32,
    pub line_map: Vec<i8>, // the distance to the ideal line, with 16 on it; as large as the zone map
    pub zones: i32,
    pub zone_steering: [f32; ZONES],   // how well the cars turn
    pub zone_speed: [f32; ZONES],      // of the computer drivers, as a part of the top speed
    pub overtaking_line: [i32; ZONES], // how far from the ideal line they overtake
    pub skid_table: [u8; 256],         // what each colour turns into
    pub blood_table: [u8; 256],
    pub light_table: [u8; 256],
}

impl Track {
    pub fn offset(&self, x: i32, y: i32) -> i32 {
        x.wrapping_add(self.width.wrapping_mul(y))
    }

    /// What is at a place of the map, or `None` outside of it. Like in the original, a place beside
    /// the right edge is at the left one, a line lower.
    pub fn ground_at(&self, offset: i32) -> Option<i32> {
        let ground = self.ground.get(usize::try_from(offset).ok()?)?;
        Some((ground & 0xF) as i32)
    }

    fn small_offset(&self, x: i32, y: i32) -> usize {
        (self.zone_map_width * (y >> 2) + (x >> 2)) as usize
    }

    pub fn zone(&self, x: i32, y: i32) -> usize {
        self.zone_map[self.small_offset(x, y)] as usize
    }

    pub fn distance_to_line(&self, x: i32, y: i32) -> i32 {
        let place = self.small_offset(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1));
        (16 - self.line_map[place] as i32).abs()
    }

    /// Changes the picture of the track itself, so it stays there. Colour 0 is transparent.
    pub fn draw(&mut self, picture: &[u8], size: i32, left: i32, top: i32) {
        for (line, y) in picture.chunks(size as usize).zip(top..top + size) {
            for (colour, x) in line.iter().zip(left..) {
                if *colour != 0 && (0..self.width).contains(&x) && (0..self.height).contains(&y) {
                    let offset = self.offset(x, y);
                    self.picture[offset as usize] = *colour;
                }
            }
        }
    }

    /// Darkens 2x2 points, but only on plain road.
    pub fn mark(&mut self, mark: Mark, x: i32, y: i32) {
        if x < 0 || y < 0 || x + 1 >= self.width || y + 1 >= self.height {
            return;
        }
        let base = self.offset(x, y);
        if self.ground_at(base) != Some(PLAIN) {
            return;
        }
        let table = match mark {
            Mark::Skid => &self.skid_table,
            Mark::Blood => &self.blood_table,
        };
        for offset in [base, base + 1, base + self.width, base + self.width + 1] {
            let point = &mut self.picture[offset as usize];
            *point = table[*point as usize];
        }
    }
}

//--- Loading ----------------------------------------------------------------

/// A file of the track, for example SHA.BPK of TR1-SHA.BPK in TR1.BPA.
pub fn track_file(files: &mut dyn Files, track_name: &str, file: &str) -> Vec<u8> {
    files.read(&format!("{track_name}.BPA"), &format!("{track_name}-{file}"))
}

/// The sizes, and where the cars, power-ups and people are.
pub struct TrackInfo {
    width: i32,
    height: i32,
    zones: i32,
    cars: [[i32; 3]; CARS], // with the direction
    power_ups: [[i32; 2]; POWER_UPS],
    people: [[i32; 4]; PEDESTRIANS], // with who it is, and the picture
}

fn split<const SIZE: usize, const N: usize>(values: &mut &[i32]) -> [[i32; SIZE]; N] {
    std::array::from_fn(|_| {
        let (first, rest) = values.split_first_chunk().expect("the file of the track is too short");
        *values = rest;
        *first
    })
}

impl TrackInfo {
    pub fn load(files: &mut dyn Files, track_name: &str) -> TrackInfo {
        let values = numbers(&track_file(files, track_name, "INF.BIN"));
        let mut values = values.as_slice();
        let [[width, height, zones]] = split(&mut values);
        TrackInfo { width, height, zones, cars: split(&mut values), power_ups: split(&mut values), people: split(&mut values) }
    }

    /// Nothing stays of the race before.
    pub fn place(&self, cars: &mut [Car; CARS], power_ups: &mut [PowerUp; POWER_UPS], people: &mut [Pedestrian; PEDESTRIANS]) {
        for (car, [x, y, direction]) in cars.iter_mut().zip(self.cars) {
            *car = Car { x: x as f32, y: y as f32, direction, ..Car::default() };
        }
        for (power_up, [x, y]) in power_ups.iter_mut().zip(self.power_ups) {
            (power_up.x, power_up.y) = (x, y);
        }
        for (person, [x, y, who, picture]) in people.iter_mut().zip(self.people) {
            *person = Pedestrian { x, y, who, picture, ..Pedestrian::default() };
        }
    }
}

impl Track {
    /// Returns its palette too.
    pub fn load(files: &mut dyn Files, track_name: &str, info: &TrackInfo, is_reversed: bool) -> (Track, [u8; PALETTE_SIZE]) {
        const PICTURE_HEADER: usize = 10; // the palette and the points come after it
        let (width, height) = (info.width, info.height);
        let points = (width * height) as usize;
        let small_points = (width / 4 * (height / 4)) as usize;
        let image = track_file(files, track_name, "IMA.BPK");
        let mut map = |packed: &[u8], size| files.unpacked(packed, PICTURE_HEADER + PALETTE_SIZE, size);
        let picture = map(&image, points);
        // For the other way round there is one where the light still comes from the same side.
        let palette = if is_reversed {
            track_file(files, track_name, "FLIP.PAL")
        } else {
            files.unpacked(&image, PICTURE_HEADER, PALETTE_SIZE)
        };
        let mut map = |file, size| {
            let packed = track_file(files, track_name, file);
            files.unpacked(&packed, PICTURE_HEADER + PALETTE_SIZE, size)
        };
        let ground = map("MAS.BPK", points);
        let zone_map = map("VAI.BPK", small_points);
        let line_map = map("LR1.BPK", small_points).into_iter().map(|distance| distance as i8).collect();
        let mut read = |file| track_file(files, track_name, file);
        let driving: Vec<_> = numbers(&read("DRV.DAT")).into_iter().map(|bits| f32::from_bits(bits as u32)).collect();
        let track = Track {
            width,
            height,
            is_reversed,
            picture,
            ground,
            zone_map,
            zone_map_width: width / 4,
            line_map,
            zones: info.zones,
            zone_speed: table(&driving),
            zone_steering: table(driving.get(ZONES..).unwrap_or_default()),
            overtaking_line: table(&numbers(&read("OHI.DAT"))),
            skid_table: table(&read("SKI.TAB")),
            blood_table: table(&read("BLO.TAB")),
            light_table: table(&read("LIT.TAB")),
        };
        (track, table(&palette))
    }

    /// Places that the track does not have are 0 and stay so.
    fn reverse_place(&self, x: &mut i32, y: &mut i32, size: i32) {
        if *x > 0 {
            *x = self.width - *x - size;
        }
        if *y > 0 {
            *y = self.height - *y - size;
        }
    }

    /// Everything is turned by 180 degrees.
    pub fn reverse(
        &mut self,
        cars: &mut [Car; CARS],
        power_ups: &mut [PowerUp; POWER_UPS],
        people: &mut [Pedestrian; PEDESTRIANS],
    ) {
        self.picture.reverse();
        self.ground.reverse();
        self.zone_map.reverse();
        self.line_map.reverse();
        for car in cars {
            car.x = (self.width as f64 - car.x as f64 - 1.0) as f32;
            car.y = (self.height as f64 - car.y as f64 - 1.0) as f32;
            car.direction -= DIRECTIONS / 2;
            if car.direction < 0 {
                car.direction += DIRECTIONS - 1; // like the original, not quite the opposite direction
            }
        }
        for power_up in power_ups {
            self.reverse_place(&mut power_up.x, &mut power_up.y, 1);
        }
        for person in people {
            self.reverse_place(&mut person.x, &mut person.y, pedestrians::SIZE + 1);
        }
    }
}
