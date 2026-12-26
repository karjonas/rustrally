//! How the computer drivers drive: they press the same keys as a player.

use super::Race;
use super::car::*;
use super::track::Track;
use crate::numbers::{cos_degrees, sin_degrees, to_int};

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Race<'_> {
    /// Decides which keys a computer driver presses in this step.
    pub fn drive_computer_car(&mut self, index: usize) {
        self.look_for_obstacles(index);
        let equipment = &self.equipment[index];
        let car = &self.cars[index];
        let zone = self.track.zone(to_int(car.x as f64), to_int(car.y as f64));
        let is_racing = car.has_finished == 0 && equipment.damage_bar > 0;
        let mut keys = 0;

        if is_racing {
            keys |= sway_from_mushroom(car.mushroom_time);
        }
        if equipment.engine > 0.0 || car.velocity > 0.5 {
            keys |= car.steer_along_line(self.track, zone);
        }
        if self.host.random() % 2 == 0 && car.car_contact_timer > 3 && is_racing {
            keys |= Keys::RIGHT;
        }
        if self.track.zone_speed[zone] as f64 * equipment.engine as f64 > car.velocity && car.computer_brake_timer == 0 {
            keys |= Keys::ACCELERATE;
        }
        if car.computer_turbo_timer > 0 {
            keys |= Keys::TURBO;
        }
        let car = &mut self.cars[index];
        count_down(&mut car.computer_brake_timer);
        count_down(&mut car.computer_turbo_timer);
        keys |= self.fire_weapons(index);
        keys |= self.use_horn(index);
        self.cars[index].tick_keys[self.progress.tick] = keys;
    }

    /// With something in the way the car leaves its line for a while and uses the turbo; stuck at a
    /// wall it lets go of the throttle.
    fn look_for_obstacles(&mut self, index: usize) {
        let car = self.cars[index];
        let mut turbo_timer = car.computer_turbo_timer;
        if turbo_timer == 0 && car.has_finished == 0 {
            if self.is_bodywork_of_other(index, car.point_ahead(0.0, 35.0)) {
                turbo_timer = 100;
            } else if self.is_mine_near(car.point_ahead(0.0, 25.0)) {
                turbo_timer = 60;
            }
        }
        if car.car_contact_timer > 3 && turbo_timer == 0 {
            turbo_timer = 100;
        }
        let car = &mut self.cars[index];
        car.computer_turbo_timer = turbo_timer;
        if car.wall_contact_timer > 5 && car.computer_brake_timer == 0 {
            car.computer_brake_timer = 100;
        }
    }

    fn fire_weapons(&mut self, index: usize) -> i32 {
        let car = self.cars[index];
        let mut keys = 0;
        if car.computer_mine_timer == 0 && self.is_other_near(index, car.point_ahead(-180.0, 55.0)) {
            keys |= Keys::MINE;
            self.cars[index].computer_mine_timer = 350;
        }
        count_down(&mut self.cars[index].computer_mine_timer);
        if [20.0, 50.0, 80.0].into_iter().any(|distance| self.is_other_near(index, car.point_ahead(0.0, distance))) {
            keys |= Keys::GUN;
        }
        keys
    }

    /// One of five drivers honks while overtaking.
    fn use_horn(&mut self, index: usize) -> i32 {
        let car = &mut self.cars[index];
        if car.computer_turbo_timer == 70 && self.host.random() % 5 == 0 {
            car.computer_honks = 1;
        }
        if car.computer_turbo_timer == 0 {
            car.computer_honks = 0;
        }
        if car.computer_honks == 1 { Keys::HORN } else { 0 }
    }

    /// Where a point is from the middle of each of the other cars.
    fn others_seen_from(&self, index: usize, point: Point) -> impl Iterator<Item = (&Car, i32, i32)> {
        let others = self.cars.iter().enumerate().filter(move |(i, _)| *i != index);
        others.map(move |(_, car)| (car, to_int(point.x as f64 - car.x as f64), to_int(point.y as f64 - car.y as f64)))
    }

    fn is_other_near(&self, index: usize, point: Point) -> bool {
        self.others_seen_from(index, point).any(|(_, dx, dy)| is_close(dx, dy))
    }

    fn is_bodywork_of_other(&self, index: usize, point: Point) -> bool {
        self.others_seen_from(index, point).any(|(car, dx, dy)| car.has_bodywork_at(&self.pictures.cars, dx, dy))
    }

    fn is_mine_near(&self, point: Point) -> bool {
        self.deployed_mines().iter().any(|mine| is_close(point.x - mine.x, point.y - mine.y))
    }

    /// Once per picture: computer drivers get a faster engine behind the player and a slower one
    /// ahead. In a hard race those ahead keep their speed.
    pub fn balance_computer_engines(&mut self, difficulty: i32, is_hard_race: bool) {
        // For one zone and for more, by difficulty.
        const BEHIND: [[f32; 3]; 2] = [[0.07, 0.11, 0.18], [0.12, 0.20, 0.32]];
        const AHEAD: [[f32; 3]; 2] = [[0.12, 0.06, 0.03], [0.19, 0.12, 0.06]];
        let difficulty = difficulty.clamp(0, 2) as usize;
        let zones = self.track.zones;
        let place = |car: &Car| zones * car.current_lap as i32 + car.current_zone;
        let player_place = place(&self.cars[self.player]);

        for (index, (car, equipment)) in self.cars.iter().zip(self.equipment.iter_mut()).enumerate() {
            let is_computer = index != self.player || self.progress.all_computer_driven;
            let mut factor = 1.0;
            if is_computer && equipment.engine_backup > 0.0 {
                let ahead = place(car) - player_place;
                let is_far = (ahead.abs() > 1) as usize;
                if ahead < 0 {
                    factor = BEHIND[is_far][difficulty] as f64 + 1.0;
                } else if ahead > 0 && !is_hard_race {
                    factor = 1.0 - AHEAD[is_far][difficulty] as f64;
                }
            }
            equipment.engine = (factor * equipment.engine_backup as f64) as f32;
        }
    }
}

fn is_close(dx: i32, dy: i32) -> bool {
    dx.abs() < CENTRE && dy.abs() < CENTRE
}

fn count_down(timer: &mut i32) {
    if *timer > 0 {
        *timer -= 1;
    }
}

/// After a mushroom the car sways: 30 steps to one side, 30 to the other.
fn sway_from_mushroom(time_left: i32) -> i32 {
    let time = time_left - 20;
    if time <= 0 || time >= 540 || time % 30 == 0 {
        0
    } else if time / 30 % 2 != 0 {
        Keys::LEFT
    } else {
        Keys::RIGHT
    }
}

impl Car {
    fn point_ahead(&self, degrees_left: f64, distance: f64) -> Point {
        let angle = self.angle as f64 + 180.0 + degrees_left;
        Point {
            x: to_int(sin_degrees(angle) * distance + self.x as f64),
            y: to_int(cos_degrees(angle) * distance + self.y as f64),
        }
    }

    /// Keeps both front corners at their distance to the ideal line; to overtake, at the distance
    /// that the track has for this zone.
    fn steer_along_line(&self, track: &Track, zone: usize) -> i32 {
        let distance = |degrees_left| {
            let point = self.point_ahead(degrees_left, 40.0);
            track.distance_to_line(point.x, point.y)
        };
        let (farthest, nearest) = if self.computer_turbo_timer != 0 {
            (track.overtaking_line[zone] + 1, track.overtaking_line[zone] - 1)
        } else {
            (9, 7)
        };
        let mut keys = 0;
        if distance(26.0) > farthest {
            keys |= Keys::RIGHT;
        }
        if distance(-26.0) < nearest {
            keys |= Keys::LEFT;
        }
        keys
    }
}
