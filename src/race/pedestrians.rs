//! The people on the track. They can be shot and run over.

use super::Race;
use super::sounds::{self, *};
use crate::numbers::to_int;

pub const PEDESTRIANS: usize = 20;
pub const SIZE: i32 = 16;

const DAMAGE: i32 = 3;
const BLOOD_TICKS: i32 = 45;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Pedestrian {
    pub x: i32, // on the track, 0 if there is none
    pub y: i32,
    pub who: i32,     // which of the people
    pub side: i32,    // the one it looks to, which is where the player is
    pub picture: i32, // of the walk, or of the blood
    pub is_dead: i32,
    pub picture_time: i32, // when the picture changed
    pub walks_back: i32,   // the pictures of the walk go back and forth
}

impl Race<'_> {
    /// Whatever the car did to it.
    pub(super) fn kill_pedestrian(&mut self, number: usize, index: usize) {
        let person = &mut self.pedestrians[number];
        person.is_dead = 1;
        person.picture = 0;
        if let Some(volume) = self.volume_from(index, FULL_VOLUME) {
            let scream = sounds::FIRST_SCREAM + self.host.random() % 3;
            self.play(CHANNEL_PEDESTRIAN, scream, volume, VOICE_PITCH);
        }
    }

    pub fn run_over_pedestrians(&mut self, index: usize) {
        for i in 0..self.pedestrians.len() {
            let (car, person) = (&self.cars[index], &self.pedestrians[i]);
            let dx = to_int(car.x as f64 - person.x as f64 - (SIZE / 2) as f64);
            let dy = to_int(car.y as f64 - person.y as f64 - (SIZE / 2) as f64);
            if person.is_dead != 0 || !car.has_bodywork_at(&self.pictures.cars, dx, dy) {
                continue;
            }
            self.damage_car(index, (DAMAGE * (1024 - self.equipment[index].armour)) as f64);
            let mut random = |end: i32| (self.host.random() % end) as f64;
            let car = &mut self.cars[index];
            car.x = (car.x as f64 + (random(7) - 3.0)) as f32;
            car.y = (car.y as f64 + (random(7) - 3.0)) as f32;
            car.spin = (random(10) - 5.0) as f32;
            car.velocity -= car.velocity * 1.1;
            car.blood_on_wheels_timer = BLOOD_TICKS;
            self.kill_pedestrian(i, index);
        }
    }
}
