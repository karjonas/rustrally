//! The machine guns and the mines.

use super::Race;
use super::car::*;
use super::pedestrians;
use super::sounds::{self, *};
use super::track::{Track, WALL_TYPES};
use crate::numbers::{cos_degrees, round_positive, sin_degrees, to_int};

const PEACEFUL_STEPS: i32 = 430; // nobody can shoot or drop mines until a while after the start
const VERTICAL_SCALE: f64 = 0.833333; // the track is seen from slightly above

const SHOT_REACH: i32 = 130;
const SHOT_STEP: usize = 5;
const SHOT_COST: i32 = 260;
const SHOT_PICTURES: i32 = 3;

const MINE_SIZE: i32 = 8;
const MINE_WAIT: i32 = 50;
const MINE_DAMAGE: i32 = 20;
const NOT_EXPLODED: i32 = -1;
const EXPLOSION_SIZE: i32 = 16;
const HOLE_PICTURE: usize = 5;

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

//--- Guns -------------------------------------------------------------------

impl Race<'_> {
    /// Takes damage off a car, unless it has finished the race.
    pub(super) fn damage_car(&mut self, index: usize, damage: f64) {
        let bar = &mut self.equipment[index].damage_bar;
        if self.cars[index].has_finished == 0 {
            *bar = to_int(*bar as f64 - damage);
        }
        *bar = (*bar).max(0);
    }

    fn can_use_weapons(&self, index: usize) -> bool {
        self.equipment[index].damage_bar > 0 && self.cars[index].has_finished == 0 && self.progress.frame > PEACEFUL_STEPS
    }

    fn is_firing(&self, index: usize) -> bool {
        let equipment = &self.equipment[index];
        self.can_use_weapons(index)
            && self.cars[index].keys(self.progress.tick).has(Keys::GUN)
            && equipment.use_weapons != 0
            && equipment.weapons_bar > 0
    }

    /// One step of the guns of a car.
    pub fn fire_gun(&mut self, index: usize) {
        if !self.is_firing(index) {
            return;
        }
        let equipment = self.equipment[index];
        let weapon = equipment.active_weapon as usize;
        let car = &mut self.cars[index];
        let gun_angle = equipment.weapon_angle[weapon] as f64 + car.angle as f64 + 180.0;
        let distance = equipment.weapon_distance[weapon] as f64;
        let gun = Point {
            x: round_positive(sin_degrees(gun_angle) * distance),
            y: round_positive(cos_degrees(gun_angle) * distance * VERTICAL_SCALE),
        };
        car.gun_flame_x = to_int(car.x as f64 - 4.0 + gun.x as f64);
        car.gun_flame_y = to_int(car.y as f64 - 4.0 + gun.y as f64);
        car.draw_flames = 1;
        let angle = car.angle as f64 + 180.0;
        if let Some(volume) = self.volume_from(index, EVENT_VOLUME) {
            let channel = if index == self.player { CHANNEL_GUN } else { CHANNEL_OTHER_CARS };
            let shot = sounds::FIRST_SHOT + self.host.random() % 2;
            self.play(channel, shot, volume, LOW_PITCH);
        }

        // The way of the shot in 256ths of a point. It always misses the aim by a little.
        let way_x = round_positive(sin_degrees(angle) * 256.0) + self.host.random() % 6 - 3;
        let way_y = round_positive(cos_degrees(angle) * 256.0 * VERTICAL_SCALE) + self.host.random() % 6 - 3;
        for distance in (0..SHOT_REACH).step_by(SHOT_STEP) {
            let x = (way_x * distance + 128) >> 8;
            let y = (way_y * distance + 128) >> 8;
            let ahead = Point { x: gun.x + x, y: gun.y + y };
            let hits_car = self.shot_hits_cars(index, ahead);
            let hits = hits_car || self.cars[index].shot_hits_wall(self.track, ahead);
            if hits {
                let car = &mut self.cars[index];
                car.impact_x = car.gun_flame_x + x;
                car.impact_y = car.gun_flame_y + y;
                car.impact_frame = SHOT_PICTURES * equipment.weapon_flame_type[weapon] + 1;
            }
            self.shoot_pedestrians(index, ahead);
            if hits {
                break;
            }
        }
        let bar = &mut self.equipment[index].weapons_bar;
        *bar = (*bar - SHOT_COST).max(0);
    }

    /// `ahead` is how far the shot has come from the middle of the car.
    fn shot_hits_cars(&mut self, shooter: usize, ahead: Point) -> bool {
        const GUN_DAMAGE: [f32; 7] = [0.2, 0.35, 0.5, 0.65, 0.8, 0.95, 0.95]; // of each kind of car
        let from = self.cars[shooter];
        let gun_damage = GUN_DAMAGE[self.equipment[shooter].car_type as usize] as f64;
        let mut hits = false;
        for i in (0..self.cars.len()).filter(|i| *i != shooter) {
            let other = &self.cars[i];
            let dx = to_int(to_int(other.x as f64) as f64 - from.x as f64 - ahead.x as f64);
            let dy = to_int(to_int(other.y as f64) as f64 - from.y as f64 - ahead.y as f64);
            if other.has_bodywork_at(&self.pictures.cars, dx, dy) {
                self.damage_car(i, (1024 - self.equipment[i].armour) as f64 * gun_damage);
                hits = true;
            }
        }
        hits
    }

    /// People do not stop the shot. Each step looks at one of every five, so some are lucky.
    fn shoot_pedestrians(&mut self, shooter: usize, ahead: Point) {
        let first = self.host.random() as usize % 5;
        for i in (first..self.pedestrians.len()).step_by(5) {
            let (car, person) = (&self.cars[shooter], &self.pedestrians[i]);
            let dx = to_int(ahead.x as f64 + car.x as f64 - person.x as f64 - (pedestrians::SIZE / 2) as f64);
            let dy = to_int(ahead.y as f64 + car.y as f64 - person.y as f64 - (pedestrians::SIZE / 2) as f64);
            if person.is_dead == 0 && dx.abs() < 3 && dy.abs() < 3 {
                self.kill_pedestrian(i, shooter);
            }
        }
    }
}

impl Car {
    fn shot_hits_wall(&self, track: &Track, ahead: Point) -> bool {
        let x = to_int(ahead.x as f64 + self.x as f64);
        let y = to_int(ahead.y as f64 + self.y as f64);
        (0..track.width).contains(&x)
            && (0..track.height).contains(&y)
            && track.ground_at(track.offset(x, y)).is_some_and(|ground| ground < WALL_TYPES)
    }
}

//--- Mines ------------------------------------------------------------------

impl Race<'_> {
    pub(super) fn deployed_mines(&self) -> &[Mine] {
        &self.mines[..self.progress.mine_count as usize]
    }

    /// One step of the mines: a car drops one, and those it is on explode.
    pub fn update_mines(&mut self, index: usize) {
        self.drop_mine(index);
        for i in 0..self.progress.mine_count as usize {
            let (car, mine) = (&self.cars[index], &self.mines[i]);
            let dx = to_int(car.x as f64 - mine.x as f64);
            let dy = to_int(car.y as f64 - mine.y as f64);
            if mine.explosion_frame == NOT_EXPLODED && car.has_bodywork_at(&self.pictures.cars, dx, dy) {
                self.explode_mine(i, index);
            }
        }
    }

    fn drop_mine(&mut self, index: usize) {
        let car = &mut self.cars[index];
        let keys = car.keys(self.progress.tick);
        if car.mine_wait_ticks > 0 {
            car.mine_wait_ticks -= 1;
        }
        let is_waiting = car.mine_wait_ticks != 0;
        if !keys.has(Keys::MINE)
            || keys.has(Keys::BRAKE)
            || is_waiting
            || self.equipment[index].mines <= 0
            || self.progress.mine_count as usize >= MINES
            || !self.can_use_weapons(index)
        {
            return;
        }
        let car = &mut self.cars[index];
        car.mine_wait_ticks = MINE_WAIT;

        let angle = car.angle as f64;
        let car_size = self.equipment[index].car_size as f64;
        let corner = Point {
            x: to_int(car.x as f64 - 4.0 + round_positive(sin_degrees(angle) * car_size * 2.3) as f64),
            y: to_int(car.y as f64 - 4.0 + round_positive(cos_degrees(angle) * car_size * 1.9166659) as f64),
        };
        let mine =
            Mine { x: corner.x + MINE_SIZE / 2, y: corner.y + MINE_SIZE / 2, explosion_frame: NOT_EXPLODED, explosion_tick: 0 };
        let is_near = |other: &Mine| (other.x - mine.x).abs() < MINE_SIZE && (other.y - mine.y).abs() < MINE_SIZE;
        if self.deployed_mines().iter().any(is_near) {
            return;
        }
        if let Some(volume) = self.volume_from(index, FULL_VOLUME) {
            self.play(CHANNEL_MINE, sounds::MINE, volume, LOW_PITCH);
        }
        self.mines[self.progress.mine_count as usize] = mine;
        self.progress.mine_count += 1;
        self.track.draw(&self.pictures.mine, MINE_SIZE, corner.x, corner.y);
        self.equipment[index].mines -= 1;
    }

    fn explode_mine(&mut self, number: usize, index: usize) {
        let mine = &mut self.mines[number];
        mine.explosion_frame = 0;
        let hole = &self.pictures.explosions[(EXPLOSION_SIZE * EXPLOSION_SIZE) as usize * HOLE_PICTURE..];
        self.track.draw(hole, EXPLOSION_SIZE, mine.x - EXPLOSION_SIZE / 2, mine.y - EXPLOSION_SIZE / 2);
        self.damage_car(index, (MINE_DAMAGE * (1024 - self.equipment[index].armour)) as f64);

        let mut random = |end: i32| (self.host.random() % end) as f64;
        let car = &mut self.cars[index];
        car.push_x = (car.push_x as f64 + (random(3) - 1.0) * 0.5) as f32;
        car.push_y = (car.push_y as f64 + (random(3) - 1.0) * 0.5) as f32;
        car.x = (car.x as f64 + (random(11) - 5.0)) as f32;
        car.y = (car.y as f64 + (random(11) - 5.0)) as f32;
        car.spin = (random(22) - 10.0) as f32;
        car.velocity -= 1.7 * car.velocity;
        if let Some(volume) = self.volume_from(index, FULL_VOLUME) {
            self.play(CHANNEL_MINE, sounds::MINE_EXPLOSION, volume, LOW_PITCH);
        }
    }
}
