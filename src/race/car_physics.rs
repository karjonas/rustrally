//! How the cars move: engine, steering, drift, the ground under them, walls and other cars.
//!
//! The track is seen from slightly above, so everything vertical is multiplied by 0.83. The sums
//! follow dr.exe 1.0 step by step, also where a value is stored as `f32` halfway.

use super::Race;
use super::car::*;
use super::track::{self, Mark, Track};
use crate::diagnostics::finite_or;
use crate::numbers::{cos_degrees, sin_degrees, to_int};

const STEP: f64 = 0.03333333333333333; // engines give their speed over 30 steps
const RANDOM_FRACTION: f64 = 0.0000152587890625; // of a random number, to 0..0.5
const MAP_MARGIN: f64 = 20.0;
const MAX_CRASH_DAMAGE: i32 = 10000;
const FULL_VOLUME: i32 = 0x10000;

/// The ground at the probes of a car.
type Ground = [i32; PROBES];

/// The cars of a race move. The functions are called in this order in every step.
impl Race<'_> {
    pub fn move_car(&mut self, index: usize) {
        let car = &mut self.cars[index];
        let equipment = &mut self.equipment[index];
        let keys = car.keys(self.progress.tick);
        let mut steering_shift = 0.0;

        car.slow_down(0.02);
        if equipment.damage_bar > 0 {
            if car.has_finished == 0 {
                car.use_pedals(equipment, keys);
                if index == self.player {
                    match equipment.using_rocket {
                        0 => self.progress.rocket_frames = 0,
                        1 => self.progress.rocket_frames += 1,
                        _ => (),
                    }
                }
                update_bars(equipment, keys);
            }
            car.update_slide(equipment);
            steering_shift = car.steer(equipment, self.track, keys);
        }
        car.update_advance(steering_shift);
        let ground = car.probe_ground(self.track);
        car.direction = to_int(car.angle as f64 * 0.2666666666666667);
        car.picture_offset = SIZE * SIZE * (car.direction + DIRECTIONS * index as i32);
        car.hit_walls(self.track, &self.pictures.cars, &ground, &mut || self.host.random());
        car.apply_ground(&ground, &mut || self.host.random());
        car.x = (car.advance_x as f64 + car.x as f64) as f32;
        car.y = (car.advance_y as f64 + car.y as f64) as f32;
        car.keep_inside_map(self.track);
    }

    pub fn collide_cars(&mut self) {
        for car in self.cars.iter_mut() {
            car.push_x = (car.push_x as f64 * 0.8695652173913044) as f32;
            car.push_y = (car.push_y as f64 * 0.8695652173913044) as f32;
            car.spin = (car.spin as f64 * 0.8333333333333334) as f32;
            car.car_contact_x = 0;
            car.car_contact_y = 0;
        }
        for a in 0..self.cars.len() {
            for b in a + 1..self.cars.len() {
                self.collide(a, b);
            }
        }
    }

    fn collide(&mut self, index_a: usize, index_b: usize) {
        let (first, second) = self.cars.split_at_mut(index_b);
        let (a, b) = (&mut first[index_a], &mut second[0]);
        let dx = to_int(b.x as f64 - a.x as f64);
        let dy = to_int(b.y as f64 - a.y as f64);
        if dx.abs() >= SIZE - 1 || dy.abs() >= SIZE - 1 {
            return;
        }
        let Some((contact_a, contact_b)) =
            find_car_collision(a.picture(&self.pictures.cars), b.picture(&self.pictures.cars), dx, dy)
        else {
            return;
        };

        let moved = |car: &Car| (car.x as f64 - car.previous_x as f64, car.y as f64 - car.previous_y as f64);
        let (moved_a, moved_b) = (moved(a), moved(b));
        let torque = |contact: (i32, i32), moved: (f64, f64)| to_int(contact.1 as f64 * moved.0 - contact.0 as f64 * moved.1);
        let torque_a = torque(contact_a, moved_b);
        let torque_b = torque(contact_b, moved_a);

        a.push((moved_b.0 - moved_a.0, moved_b.1 - moved_a.1), contact_a);
        b.push((moved_a.0 - moved_b.0, moved_a.1 - moved_b.1), contact_b);

        // Both drive into each other.
        if (a.car_contact_x == 1 && b.car_contact_x == 1) || (a.car_contact_y == 1 && b.car_contact_y == 1) {
            let turned = a.angle as f64 - b.angle as f64;
            let spin = if turned <= 0.0 || turned >= 100.0 { 2.0 } else { -2.0 };
            a.spin = (a.spin as f64 + spin) as f32;
            b.spin = (b.spin as f64 - spin) as f32;
            push_apart(&mut a.x, &mut b.x);
            push_apart(&mut a.y, &mut b.y);
        }

        // Hit from the side.
        let angle = (a.angle as f64 - b.angle as f64).abs();
        if (angle > 45.0 && angle < 135.0) || (angle > 225.0 && angle < 315.0) {
            a.spin = (limit_spin(torque_a) + a.spin as f64) as f32;
            b.spin = (limit_spin(torque_b) + b.spin as f64) as f32;
        }

        if self.equipment[index_a].spikes != 0
            && a.has_finished == 0
            && (a.spikes_reach(b, PROBE_FRONT_RIGHT, &self.pictures.cars)
                || a.spikes_reach(b, PROBE_FRONT_LEFT, &self.pictures.cars))
        {
            let victim = &mut self.equipment[index_b];
            let vulnerability = 3 * (1024 - victim.armour);
            victim.take_damage(b, vulnerability);
        }
    }

    /// The timers tell the first touch from a car that stays against something. A car that drove
    /// into another one goes back to where it was.
    pub fn update_contact_timers(&mut self) {
        for car in self.cars.iter_mut() {
            if car.wall_contact_timer > 0 {
                car.wall_contact_timer -= 1;
            }
            if car.car_contact_timer > 0 {
                car.car_contact_timer -= 1;
            }
            if car.wall_contact == 1 {
                car.wall_contact_timer += 2;
            }
            if car.car_contact_x == 1 {
                car.x = car.previous_x;
                car.car_contact_timer += 2;
            }
            if car.car_contact_y == 1 {
                car.y = car.previous_y;
                car.car_contact_timer += 2;
            }
            car.previous_x = car.x;
            car.previous_y = car.y;
            car.previous_angle = car.angle;
        }
    }

    pub fn damage_crashed_cars(&mut self) {
        for (car, equipment) in self.cars.iter().zip(self.equipment.iter_mut()) {
            if (car.wall_contact_timer == 2 || car.car_contact_timer == 2) && car.has_finished == 0 {
                equipment.take_damage(car, 1024 - equipment.armour);
            }
        }
    }

    pub fn update_wheels(&mut self) {
        const ANGLES: [f64; WHEELS] = [158.0, 202.0, -22.0, 22.0];
        let player_uses_weapons = self.equipment[self.player].use_weapons != 0;
        for (index, (car, equipment)) in self.cars.iter_mut().zip(self.equipment.iter()).enumerate() {
            let keys = car.keys(self.progress.tick);
            for (wheel, angle) in car.wheels.iter_mut().zip(ANGLES) {
                wheel.x = to_int(sin_degrees(car.angle as f64 + angle) * 12.0 + car.x as f64);
                wheel.y = to_int(cos_degrees(car.angle as f64 + angle) * 9.999_996 + car.y as f64);
            }
            if equipment.damage_bar > 0 && car.wheels_spin(equipment, keys, 0.55) {
                let spin = self.host.random() as f64 * RANDOM_FRACTION + car.spin as f64;
                car.spin = (spin - self.host.random() as f64 * RANDOM_FRACTION) as f32;
            }
            if car.blood_on_wheels_timer > 0 && player_uses_weapons {
                car.blood_on_wheels_timer -= 1;
                car.leave_marks(self.track, Mark::Blood, 0);
            } else if car.skids(equipment, keys) {
                if index == self.player {
                    car.update_skid_volume(equipment, keys, &mut self.progress.skid_volume);
                }
                car.make_smoke();
                // Only the back wheels spin when the engine pulls too hard.
                let only_back_wheels =
                    car.velocity >= 0.0 && equipment.engine as f64 * 0.85 >= car.velocity && keys.has(Keys::ACCELERATE);
                car.leave_marks(self.track, Mark::Skid, if only_back_wheels { WHEEL_BACK_LEFT } else { 0 });
            }
            for wheel in &mut car.wheels {
                wheel.last_x = wheel.x as f32;
                wheel.last_y = wheel.y as f32;
            }
        }
    }
}

//--- Driving ----------------------------------------------------------------

/// Turbo and what is left of the car.
fn update_bars(equipment: &mut Equipment, keys: Keys) {
    if equipment.damage_bar <= 0 {
        equipment.engine = 0.0;
        return;
    }
    if !keys.has(Keys::TURBO) {
        equipment.turbo_bar = (equipment.turbo_bar + 20).min(FULL_BAR);
    } else if equipment.turbo_bar > 0 {
        equipment.turbo_bar = (equipment.turbo_bar - 400).max(0);
    } else {
        equipment.turbo_bar = 0;
    }
}

impl Car {
    pub(super) fn keys(&self, tick: usize) -> Keys {
        Keys(self.tick_keys[tick])
    }

    fn turn(&mut self, degrees: f64) {
        self.angle = (self.angle as f64 + degrees) as f32;
    }

    fn keep_angle_in_circle(&mut self) {
        if self.angle < 0.0 {
            self.turn(360.0);
        }
        if self.angle >= 360.0 {
            self.turn(-360.0);
        }
    }

    fn slow_down(&mut self, fraction: f64) {
        self.velocity -= self.velocity * fraction;
    }

    fn keep_inside_map(&mut self, track: &Track) {
        let keep = |value: &mut f32, size: i32| {
            let end = size as f64 - MAP_MARGIN;
            if *value as f64 > end {
                *value = end as f32;
            }
            if (*value as f64) < MAP_MARGIN {
                *value = MAP_MARGIN as f32;
            }
        };
        keep(&mut self.x, track.width);
        keep(&mut self.y, track.height);
    }

    fn use_pedals(&mut self, equipment: &mut Equipment, keys: Keys) {
        if keys.has(Keys::ACCELERATE) {
            self.accelerate(equipment, keys);
        }
        // Both together are the horn.
        if keys.has(Keys::BRAKE) && !keys.has(Keys::MINE) {
            let speed = self.velocity - equipment.engine as f64 * 0.33333334 * STEP;
            self.velocity = 0.02 * (speed - 0.033333335 * speed) + speed - 0.033333335 * speed;
        }
    }

    fn accelerate(&mut self, equipment: &mut Equipment, keys: Keys) {
        let engine = equipment.engine as f64;
        let mut power = 0.8;
        if keys.has(Keys::TURBO) && equipment.turbo_bar > 0 {
            power = 1.3;
            if equipment.rocket != 0 {
                power = 1.5;
                equipment.using_rocket = 1;
                equipment.damage_bar = (equipment.damage_bar - 22).max(0); // rocket fuel wears the car out
            }
        }
        self.velocity += engine * power * STEP;
        let speed = self.velocity - self.velocity * 0.033333335;
        self.velocity = 0.02 * speed + speed;
    }

    /// How far the car slides sideways: more with a long turn, speed and worse tyres.
    fn update_slide(&mut self, equipment: &Equipment) {
        if self.has_finished != 0 || equipment.engine <= 0.0 {
            self.lateral_slide = (self.lateral_slide as f64 - 0.1 * self.lateral_slide as f64) as f32;
            return;
        }
        let grip = equipment.tire as f64 / equipment.engine as f64;
        self.lateral_slide = finite_or(self.steering_time as f64 * self.velocity * grip, 0.0, "lateralSlide") as f32;
        if (self.lateral_slide as f64).abs() > 20.0 {
            self.slow_down(0.02);
        }
    }

    /// The sideways step that turning around the rear axle gives, before the slide is added.
    fn start_turn(&mut self, equipment: &Equipment, track: &Track) -> f64 {
        let zone = track.zone(to_int(self.x as f64), to_int(self.y as f64));
        self.steering_angle = (track.zone_steering[zone] as f64 * equipment.steering_capacity as f64) as f32;
        finite_or(equipment.car_size as f64 / (90.0 / self.steering_angle as f64), 0.0, "steering")
    }

    /// Turns the car and returns its sideways step.
    fn steer(&mut self, equipment: &Equipment, track: &Track, keys: Keys) -> f32 {
        let mut shift = 0.0f32;
        let touches_car = self.car_contact_x != 0 || self.car_contact_y != 0;
        if keys.has(Keys::RIGHT) && !touches_car {
            let step = -self.start_turn(equipment, track);
            let slide = self.lateral_slide as f64 * 0.027777778 * step;
            shift = (step - (slide + slide)) as f32;
            self.turn(-(self.steering_angle as f64));
            if self.steering_time > -36.0 {
                self.steering_time -= 2.0;
            }
        }
        if self.angle < 0.0 {
            self.turn(360.0);
        }
        if keys.has(Keys::LEFT) && !touches_car {
            let slide = self.lateral_slide as f64 * 0.027777778;
            shift = ((self.start_turn(equipment, track) + shift as f64) * (slide + slide + 1.0)) as f32;
            self.turn(self.steering_angle as f64);
            if self.steering_time < 36.0 {
                self.steering_time += 2.0;
            }
        }
        if self.angle >= 360.0 {
            self.turn(-360.0);
        }

        if self.steering_time > 0.0 {
            self.steering_time -= 1.0;
        }
        if self.steering_time < 0.0 {
            self.steering_time += 1.0;
        }
        if equipment.damage_bar > 0 {
            self.turn(self.spin as f64);
        }
        self.keep_angle_in_circle();
        shift
    }

    /// Adds up speed, slide, the step of the steering and the push of crashes into the movement of
    /// this step.
    fn update_advance(&mut self, steering_shift: f32) {
        let angle = self.angle as f64;
        let (shift, slide) = (steering_shift as f64, self.lateral_slide as f64);
        let left = angle + 270.0;
        let ahead = angle + 180.0;
        let aside = angle - 90.0 + 180.0;
        let steering_x = (sin_degrees(left) * shift) as f32;
        let steering_y = cos_degrees(left) * shift * 0.833333;
        let speed_x = (sin_degrees(ahead) * self.velocity) as f32;
        let speed_y = cos_degrees(ahead) * self.velocity * 0.833333;
        let slide_x = (sin_degrees(aside) * slide * 0.09090909090909091) as f32;
        let slide_y = cos_degrees(aside) * slide * 0.07575754545454545;

        // Sliding changes the direction but not the distance.
        let x = slide_x as f64 + speed_x as f64;
        let y = slide_y + speed_y;
        let length_squared = x * x + y * y;
        let scale = if length_squared != 0.0 {
            finite_or(self.velocity.abs() / length_squared.sqrt(), 1.0, "advance length")
        } else {
            1.0
        };
        self.advance_x = (x * scale) as f32;
        self.advance_y = (y * scale) as f32;
        self.advance_x = (steering_x as f64 + self.advance_x as f64) as f32;
        self.advance_y = (steering_y + self.advance_y as f64) as f32;
        self.advance_x = (self.push_x as f64 + self.advance_x as f64) as f32;
        self.advance_y = (self.push_y as f64 + self.advance_y as f64) as f32;

        self.advance_x = finite_or(self.advance_x as f64, 0.0, "advanceX") as f32;
        self.advance_y = finite_or(self.advance_y as f64, 0.0, "advanceY") as f32;
        self.velocity = finite_or(self.velocity, 0.0, "carVelocity");
        self.angle = finite_or(self.angle as f64, 0.0, "carAngle") as f32;
    }
}

//--- The ground -------------------------------------------------------------

/// Any point but the one in front.
fn touches(ground: &Ground, terrain: i32) -> bool {
    ground[..PROBE_FRONT].contains(&terrain)
}

impl Car {
    /// What the ground is made of where the car will be, at seven points around it.
    fn probe_ground(&mut self, track: &Track) -> Ground {
        const POINTS: [(f64, f64, f64); PROBES] = [
            (206.0, 18.0, 14.999994), // angle and distances
            (154.0, 18.0, 14.999994),
            (334.0, 18.0, 14.999994),
            (26.0, 18.0, 14.999994),
            (270.0, 8.0, 6.666664),
            (90.0, 8.0, 6.666664),
            (180.0, 22.0, 18.333326),
        ];
        let mut ground = [0; PROBES];
        for (i, (angle, distance_x, distance_y)) in POINTS.into_iter().enumerate() {
            let direction_x = sin_degrees(self.angle as f64 + angle) as f32;
            let direction_y = cos_degrees(self.angle as f64 + angle) as f32;
            let probe = &mut self.probes[i];
            probe.x = (direction_x as f64 * distance_x + self.advance_x as f64) as f32;
            probe.y = (direction_y as f64 * distance_y + self.advance_y as f64) as f32;
            let offset = track.offset(to_int(self.x as f64 + probe.x as f64), to_int(self.y as f64 + probe.y as f64));
            ground[i] = track.ground_at(offset).unwrap_or(track::PLAIN);
        }
        ground
    }

    fn apply_ground(&mut self, ground: &Ground, random: &mut dyn FnMut() -> i32) {
        let front_left = ground[PROBE_FRONT_LEFT];
        let front_right = ground[PROBE_FRONT_RIGHT];
        let back_left = ground[PROBE_BACK_LEFT];
        let back_right = ground[PROBE_BACK_RIGHT];
        let spin = |car: &mut Car, degrees: f64| car.spin = (car.spin as f64 + degrees) as f32;

        if touches(ground, 4) {
            self.slow_down(0.028571429);
        }
        if front_right == 5 || back_left == 5 {
            spin(self, 0.2);
            self.slow_down(0.033333335);
        }
        if front_left == 5 || back_right == 5 {
            spin(self, -0.2);
            self.slow_down(0.033333335);
        }
        if touches(ground, 6) {
            self.slow_down(0.11111111);
        }
        if touches(ground, 7) {
            self.slow_down(0.050000001);
        }
        if front_left == 10 || back_left == 10 {
            spin(self, -0.15);
        }
        if front_right == 10 || back_right == 10 {
            spin(self, 0.15);
        }
        if touches(ground, track::TURBO) {
            self.velocity = self.velocity * 0.013333334 + self.velocity;
        }
        if front_left == 12 || back_left == 12 {
            spin(self, -0.05);
        }
        if front_right == 12 || back_right == 12 {
            spin(self, 0.05);
        }
        // Shakes the car, more the faster it goes.
        if touches(ground, 13) {
            let angle = random() as f64 * (self.velocity * 7.0) * RANDOM_FRACTION + self.angle as f64;
            self.angle = (angle - random() as f64 * (self.velocity * 7.0) * RANDOM_FRACTION) as f32;
            self.keep_angle_in_circle();
            self.slow_down(0.033333335);
        }
        if touches(ground, 14) {
            self.slow_down(0.025);
        }
    }
}

//--- Walls ------------------------------------------------------------------

/// Lays the picture of a car on the track, with its upper left corner at `offset`. Returns the type
/// of the first wall under the car and the point of the picture that touches it.
fn find_wall_collision(track: &Track, picture: &[u8], offset: i32) -> Option<(i32, i32, i32)> {
    for y in 0..SIZE {
        for x in 0..SIZE {
            if picture[(SIZE * y + x) as usize] < SOLID {
                continue;
            }
            match track.ground_at(offset.wrapping_add(track.offset(x, y))) {
                Some(terrain) if terrain < track::WALL_TYPES => return Some((terrain, x, y)),
                _ => (),
            }
        }
    }
    None
}

impl Car {
    /// A step this long is an error in the sums. It is cancelled and treated as a wall.
    fn cancel_impossible_advance(&mut self) -> bool {
        let advance = [&mut self.advance_x, &mut self.advance_y].into_iter().find(|step| **step < -1000.0 || **step > 10000.0);
        match advance {
            Some(step) => {
                *step = 0.0;
                true
            }
            None => false,
        }
    }

    /// The first touch turns the car along the wall, the next ones push it back, and if that does
    /// not help it is moved away.
    fn hit_walls(&mut self, track: &Track, pictures: &[u8], ground: &Ground, random: &mut dyn FnMut() -> i32) {
        let y = to_int(self.y as f64 - 20.0 + self.advance_y as f64);
        let x = to_int(self.x as f64).wrapping_add(to_int(self.advance_x as f64)).wrapping_sub(CENTRE);
        let hit = if self.cancel_impossible_advance() {
            Some((0, CENTRE, CENTRE))
        } else {
            find_wall_collision(track, self.picture(pictures), track.offset(x, y))
        };
        self.wall_contact = 0;
        let Some((wall, hit_x, hit_y)) = hit else { return };

        self.wall_type = wall;
        self.collision_x = hit_x - CENTRE;
        self.collision_y = hit_y - CENTRE;
        if self.wall_contact_timer > 3 {
            self.escape_from_wall(track, pictures, random);
        } else if self.wall_contact_timer != 0 {
            self.push_x = -self.advance_x;
            self.push_y = -self.advance_y;
            self.velocity = 0.0;
            self.wall_contact = 1;
        } else {
            let is_wall = |probe: usize| ground[probe] < track::WALL_TYPES;
            if !is_wall(PROBE_FRONT) && (is_wall(PROBE_FRONT_RIGHT) || is_wall(PROBE_BACK_LEFT)) {
                self.turn(20.0);
            }
            if !is_wall(PROBE_FRONT) && (is_wall(PROBE_FRONT_LEFT) || is_wall(PROBE_BACK_RIGHT)) {
                self.turn(-20.0);
            }
            self.keep_angle_in_circle();
            self.slow_down(0.125);
            self.wall_contact = 1;
        }
    }

    /// For a car that is stuck in a wall: tries random places, further and further away, up to 100
    /// times.
    fn escape_from_wall(&mut self, track: &Track, pictures: &[u8], random: &mut dyn FnMut() -> i32) {
        self.velocity = 0.0;
        self.escape_radius = 1;
        self.escape_attempts = 0;
        let mut is_stuck = true;
        while is_stuck && self.escape_attempts < 100 {
            self.escape_x = random() % (2 * self.escape_radius + 1) - self.escape_radius;
            self.escape_y = random() % (2 * self.escape_radius + 1) - self.escape_radius;
            self.escape_attempts += 1;
            if self.escape_attempts % 5 == 0 && self.escape_radius < 30 {
                self.escape_radius += 1;
            }
            self.x = (self.x as f64 + self.escape_x as f64) as f32;
            self.y = (self.y as f64 + self.escape_y as f64) as f32;
            self.keep_inside_map(track);

            let y = to_int((self.y as f64 - 20.0 + self.advance_y as f64).floor());
            let x = to_int((self.x as f64).floor()).wrapping_add(to_int((self.advance_x as f64).floor())).wrapping_sub(CENTRE);
            is_stuck = self.cancel_impossible_advance()
                || find_wall_collision(track, self.picture(pictures), track.offset(x, y)).is_some();
            if is_stuck {
                self.x = (self.x as f64 - self.escape_x as f64) as f32;
                self.y = (self.y as f64 - self.escape_y as f64) as f32;
            }
        }
    }
}

//--- Other cars -------------------------------------------------------------

/// Whether two cars overlap, b at dx, dy from a: the last point that touches, seen from the middle
/// of each car.
fn find_car_collision(picture_a: &[u8], picture_b: &[u8], dx: i32, dy: i32) -> Option<((i32, i32), (i32, i32))> {
    for y in (dy.max(0)..SIZE.min(SIZE + dy)).rev() {
        for x in (dx.max(0)..SIZE.min(SIZE + dx)).rev() {
            if picture_a[(SIZE * y + x) as usize] >= SOLID && picture_b[(SIZE * (y - dy) + x - dx) as usize] >= SOLID {
                return Some(((x - CENTRE, y - CENTRE), (x - dx - CENTRE, y - dy - CENTRE)));
            }
        }
    }
    None
}

fn push_apart(a: &mut f32, b: &mut f32) {
    let away = if *a < *b { 0.6 } else { -0.6 };
    *a = (*a as f64 - away) as f32;
    *b = (*b as f64 + away) as f32;
}

fn limit_spin(torque: i32) -> f64 {
    (torque / 4).min(3) as f64
}

impl Equipment {
    fn take_damage(&mut self, car: &Car, vulnerability: i32) {
        let (x, y) = (car.push_x as f64, car.push_y as f64);
        let damage = (x * x + y * y) * vulnerability as f64;
        let damage = if damage > MAX_CRASH_DAMAGE as f64 { MAX_CRASH_DAMAGE } else { to_int(damage) };
        self.damage_bar = (self.damage_bar - damage).max(0);
    }
}

impl Car {
    fn push(&mut self, moved: (f64, f64), contact: (i32, i32)) {
        // 1 if the car moves towards the point of contact, so it has to go back; 2 if it was hit.
        let side = |contact: i32, advance: f32| {
            if (contact > 0 && advance > 0.0) || (contact < 0 && advance < 0.0) { 1 } else { 2 }
        };
        (self.collision_x, self.collision_y) = contact;
        self.push_x = (moved.0 * 0.7 + self.push_x as f64) as f32;
        self.push_y = (moved.1 * 0.7 + self.push_y as f64) as f32;
        self.car_contact_x = side(contact.0, self.advance_x);
        self.car_contact_y = side(contact.1, self.advance_y);
    }

    /// Whether one of the front corners, where the spikes are, is inside the other car.
    fn spikes_reach(&self, other: &Car, corner: usize, pictures: &[u8]) -> bool {
        let probe = &self.probes[corner];
        let x = to_int(other.x as f64) - to_int(probe.x as f64 + self.x as f64);
        let y = to_int(other.y as f64) - to_int(probe.y as f64 + self.y as f64);
        self.has_bodywork_at(pictures, x, y)
    }
}

//--- Wheels -----------------------------------------------------------------

impl Car {
    /// Draws the marks of the wheels from where they were to where they are now.
    fn leave_marks(&mut self, track: &mut Track, mark: Mark, first_wheel: usize) {
        let steps = to_int(self.velocity);
        if steps <= 0 {
            return;
        }
        let step = self.wheels.map(|wheel| {
            let step = |to: i32, from: f32| ((to as f64 - from as f64) / steps as f64) as f32;
            (step(wheel.x, wheel.last_x), step(wheel.y, wheel.last_y))
        });
        let place = |value: f32| if value != 0.0 { to_int(value as f64) } else { 1 };
        for _ in 0..steps {
            for wheel in &self.wheels[first_wheel..] {
                track.mark(mark, place(wheel.last_x), place(wheel.last_y));
            }
            for (wheel, step) in self.wheels.iter_mut().zip(step) {
                wheel.last_x = (step.0 as f64 + wheel.last_x as f64) as f32;
                wheel.last_y = (step.1 as f64 + wheel.last_y as f64) as f32;
            }
        }
    }

    /// One puff of smoke behind each back wheel every six steps.
    fn make_smoke(&mut self) {
        self.smoke_step += 1;
        if self.smoke_step != 6 {
            return;
        }
        self.smoke_step = 0;
        let (left, right) = (self.wheels[WHEEL_BACK_LEFT], self.wheels[WHEEL_BACK_RIGHT]);
        // The original does not use the last place.
        for slot in 0..SMOKE_PUFFS - 1 {
            let left_is_free = self.smoke_left_age[slot] == 0;
            let right_is_free = self.smoke_right_age[slot] == 0;
            if left_is_free {
                self.smoke_left_age[slot] = 1;
                self.smoke_left_x[slot] = left.x;
                self.smoke_left_y[slot] = left.y;
            }
            if right_is_free {
                self.smoke_right_age[slot] = 1;
                self.smoke_right_x[slot] = right.x;
                self.smoke_right_y[slot] = right.y;
            }
            if left_is_free || right_is_free {
                break;
            }
        }
    }

    /// Accelerating from below this part of the top speed makes the wheels spin.
    fn wheels_spin(&self, equipment: &Equipment, keys: Keys, part_of_top_speed: f64) -> bool {
        self.velocity > 0.0 && equipment.engine as f64 * part_of_top_speed > self.velocity && keys.has(Keys::ACCELERATE)
    }

    fn brakes(&self, keys: Keys) -> bool {
        self.velocity > 0.0 && keys.has(Keys::BRAKE)
    }

    fn slides(&self, equipment: &Equipment) -> bool {
        (self.lateral_slide as f64).abs() > (equipment.car_type + 13) as f64
    }

    fn skids(&self, equipment: &Equipment, keys: Keys) -> bool {
        (self.slides(equipment) || self.brakes(keys) || self.wheels_spin(equipment, keys, 0.55)) && !keys.has(Keys::HORN)
    }

    fn update_skid_volume(&self, equipment: &Equipment, keys: Keys, volume: &mut i32) {
        if self.slides(equipment) {
            *volume = to_int((self.lateral_slide as f64).abs() * 2048.0);
        }
        if *volume > FULL_VOLUME || self.brakes(keys) || self.wheels_spin(equipment, keys, 0.85) {
            *volume = FULL_VOLUME;
        }
    }
}
