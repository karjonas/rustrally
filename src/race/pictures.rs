//! The pictures of a race that are the same on every track. Colour 0 is transparent in all but those
//! of the cars.

use super::car::{CARS, DIRECTIONS, DUKE_CAR, Equipment, SIZE};
use super::pedestrians;
use super::power_ups;
use super::start::{COLOURS_OF_CAR, FIRST_CAR_COLOUR};
use crate::files::Files;

const CAR_PICTURE: usize = (SIZE * SIZE) as usize;
const PICTURES_OF_CAR: usize = DIRECTIONS as usize * CAR_PICTURE;
const PERSON: usize = (pedestrians::SIZE * pedestrians::SIZE) as usize;

#[derive(Default)]
pub struct Pictures {
    pub cars: Vec<u8>, // 96 directions of 40x40 points for each of the four
    pub mine: Vec<u8>,
    pub explosions: Vec<u8>,
    pub power_ups: Vec<u8>,
    pub gun_flames: [Vec<u8>; 6], // for each type of car
    pub rocket_flames: [Vec<u8>; 2],
    pub impacts: Vec<u8>, // where shots hit
    pub people: Vec<u8>,
    pub blood: [Vec<u8>; 2],
    pub fire: Vec<u8>, // of a wrecked car
    pub smoke: Vec<u8>,
    pub start_light: Vec<u8>,
    pub end_flag: Vec<u8>,
}

impl Pictures {
    /// `file_of_car` is how the names of the pictures of a car type start.
    pub fn load(
        files: &mut dyn Files,
        equipment: &[Equipment],
        file_of_car: &dyn Fn(i32) -> String,
        is_reversed: bool,
    ) -> Pictures {
        let mut load = |file: &str, size| files.picture("ENGINE.BPA", file, size);
        let mut cars = vec![0; CARS * PICTURES_OF_CAR];
        for (i, (pictures, car)) in cars.chunks_exact_mut(PICTURES_OF_CAR).zip(equipment).enumerate() {
            let spikes = if car.spikes == 1 && car.car_type < DUKE_CAR { "-S" } else { "" };
            pictures.copy_from_slice(&load(&format!("{}{spikes}.BPK", file_of_car(car.car_type)), PICTURES_OF_CAR));
            // Every car has its own colours in the palette.
            for point in pictures {
                if (FIRST_CAR_COLOUR..FIRST_CAR_COLOUR + COLOURS_OF_CAR).contains(&(*point as usize)) {
                    *point += (i * COLOURS_OF_CAR) as u8;
                }
            }
        }
        Pictures {
            cars,
            mine: load("MINES1A.BPK", 320),
            explosions: load("BLOWI.BPK", 6 * 16 * 16),
            power_ups: load(if is_reversed { "OBST_REV.BPK" } else { "OBSTACLE.BPK" }, 8 * power_ups::SIZE * power_ups::SIZE),
            gun_flames: std::array::from_fn(|i| load(&format!("FLAME{}.BPK", i + 1), 48 * 8 * 8)),
            rocket_flames: std::array::from_fn(|i| load(&format!("ROCKET{}.BPK", i + 1), 24 * 16 * 16)),
            impacts: load("SHOTS.BPK", 18 * 8 * 8),
            people: load("PEDESTR.BPK", 36 * PERSON),
            blood: std::array::from_fn(|i| load(&format!("SPLAT{}.BPK", i + 3), 8 * 16 * 16)),
            fire: load("BURN1A.BPK", 8 * 16 * 16),
            smoke: load("SMOKE.BPK", 3 * 8 * 8),
            start_light: load("GEN-LAM.BPK", 3 * 80 * 60),
            end_flag: load("GEN-FLA.BPK", 64 * 80 * 60),
        }
    }

    /// For a track that is driven backwards. The screen shows it upside down, so a car that points
    /// down has to look like one that pointed up, and so on: every picture is turned and changes
    /// places with the one of the opposite direction.
    pub fn reverse(&mut self) {
        for pictures in self.cars.chunks_exact_mut(PICTURES_OF_CAR) {
            pictures.reverse();
            // That also put the directions in the opposite order.
            for half in pictures.chunks_exact_mut(PICTURES_OF_CAR / 2) {
                let (first, last) = half.split_at_mut(PICTURES_OF_CAR / 4);
                for (a, b) in first.chunks_exact_mut(CAR_PICTURE).zip(last.chunks_exact_mut(CAR_PICTURE).rev()) {
                    a.swap_with_slice(b);
                }
            }
        }
        self.people.chunks_exact_mut(PERSON).for_each(|person| person.reverse());
    }
}
