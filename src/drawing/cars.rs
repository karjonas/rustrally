//! The camera and the cars.

use super::frame::{Frame, nth};
use super::triangles::{Corner, Paint};
use super::{Drawing, View};
use crate::numbers::{cos_degrees, round_positive, sin_degrees, to_int};
use crate::race::Race;
use crate::race::car::{CARS, CENTRE, Car, SIZE};

/// It looks ahead, further the faster the car of the player is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Camera {
    target_x: i32, // how far ahead it should look
    target_y: i32,
    x: i32, // and how far it looks now
    y: i32,
    steps: i32, // until it gets there
}

impl Camera {
    fn follow(&mut self, car: &Car) {
        let front = car.angle as f64 + 180.0;
        let target_x = to_int(sin_degrees(front) * car.velocity * 16.0);
        let target_y = to_int(cos_degrees(front) * car.velocity * 10.66666666666667);
        if target_x != self.target_x || target_y != self.target_y {
            self.steps = 5;
        }
        (self.target_x, self.target_y) = (target_x, target_y);
        if self.steps > 0 {
            self.x += (target_x - self.x) / self.steps;
            self.y += (target_y - self.y) / self.steps;
            self.steps -= 1;
        }
    }
}

/// The car of the player stays in the middle until the camera reaches the border of the track.
fn player_in_view(position: f32, camera: i32, view_size: i32, track_size: i32) -> i32 {
    let half = view_size / 2;
    let (position, seen) = (position as f64, camera as f64 + position as f64);
    if seen > (track_size - half) as f64 {
        to_int(position - (track_size - view_size) as f64)
    } else if seen < half as f64 {
        to_int(position)
    } else {
        half - camera
    }
}

/// The player is below the others.
fn order_of_cars(race: &Race) -> impl Iterator<Item = usize> + use<> {
    let player = race.player;
    std::iter::once(player).chain((0..race.cars.len()).filter(move |i| *i != player))
}

impl Frame {
    fn draw_cars(&mut self, race: &Race, view: &View, places: &[(i32, i32); CARS]) {
        let is_seen = |i: usize, border: i32| i == race.player || view.shows_car(places[i], border);
        for i in order_of_cars(race).filter(|i| race.has_lights(*i) && is_seen(*i, 40)) {
            self.draw_headlights(race, view, i, places[i]);
        }
        for i in order_of_cars(race) {
            let (car, (x, y)) = (&race.cars[i], places[i]);
            if is_seen(i, 20) {
                self.draw(car.picture(&race.pictures.cars), SIZE, SIZE, x - CENTRE, y - CENTRE);
            }
            if is_seen(i, 8) && race.equipment[i].damage_bar <= 0 {
                self.draw(nth(&race.pictures.fire, 16 * 16, car.sprite_burn_offset), 16, 16, x - 8, y - 8);
            }
        }
    }

    /// Three triangles side by side that make the track lighter.
    fn draw_headlights(&mut self, race: &Race, view: &View, index: usize, (x, y): (i32, i32)) {
        const ENDS: [(f64, f64, f64); 4] = // angle, length and height
            [(198.0, 36.0, 29.999988), (190.0, 40.0, 33.33332), (170.0, 40.0, 33.33332), (162.0, 36.0, 29.999988)];
        const TRIANGLES: [(usize, usize); 3] = [(1, 2), (0, 1), (2, 3)];
        let angle_of_car = race.cars[index].angle as f64;
        let light = Corner { x: x - view.left, y };
        let ends = ENDS.map(|(angle, length, height)| Corner {
            x: light.x + to_int(sin_degrees(angle_of_car + angle) * length),
            y: light.y + to_int(cos_degrees(angle_of_car + angle) * height),
        });
        for (a, b) in TRIANGLES {
            self.paint_triangle(view.left, &[light, ends[a], ends[b]], &Paint::Table(&race.track.light_table));
        }
    }
}

impl Race<'_> {
    fn has_lights(&self, index: usize) -> bool {
        self.equipment[index].damage_bar > 0 && self.cars[index].has_finished == 0
    }

    /// Of a wrecked car.
    fn animate_fire(&mut self, index: usize) {
        if self.clock() >= self.cars[index].flame_frame_time + 3 {
            let car = &mut self.cars[index];
            car.sprite_burn_offset = (car.sprite_burn_offset + 1) % 8;
            self.cars[index].flame_frame_time = self.clock();
        }
    }
}

impl View {
    /// Where the middle of each car is on the screen.
    pub(super) fn places_of_cars(&self, race: &Race, camera: &Camera) -> [(i32, i32); CARS] {
        std::array::from_fn(|i| match race.cars.get(i) {
            Some(car) if i == race.player => (
                self.left + player_in_view(car.x, camera.x, self.width, race.track.width),
                player_in_view(car.y, camera.y, self.height, race.track.height),
            ),
            Some(car) => (to_int(car.x as f64 - self.x as f64 + self.left as f64), to_int(car.y as f64 - self.y as f64)),
            None => (0, 0),
        })
    }

    fn shows_car(&self, (x, y): (i32, i32), border: i32) -> bool {
        x > self.left - border && x < self.left + self.width + border && y > -border && y < self.height + border
    }
}

impl Drawing {
    /// Moves the view after the car of the player.
    pub fn update_camera(&mut self, race: &Race) {
        let car = &race.cars[race.player];
        self.camera.follow(car);
        let camera = self.camera;
        self.draw_on_all(|_, view| {
            let corner = |camera: i32, position: f32, half: i32, track_size: i32, view_size: i32| {
                let corner = camera.wrapping_add(to_int(position as f64)).wrapping_sub(half);
                corner.min(track_size - view_size).max(0)
            };
            view.x = corner(camera.x, car.x, view.half_width, race.track.width, view.width);
            view.y = corner(camera.y, car.y, view.half_height, race.track.height, view.height);
        });
    }

    /// Also finds where they are on the screen.
    pub(super) fn draw_cars(&mut self, race: &mut Race) {
        let camera = self.camera;
        let places = self.view.places_of_cars(race, &camera);
        for (car, place) in race.cars.iter_mut().zip(places) {
            (car.screen_x, car.screen_y) = place;
        }
        self.draw_on_all(|frame, view| frame.draw_cars(race, view, &view.places_of_cars(race, &camera)));
        for i in order_of_cars(race) {
            let is_seen = i == race.player || self.view.shows_car(places[i], 8);
            if is_seen && race.equipment[i].damage_bar <= 0 {
                race.animate_fire(i);
            }
        }
    }

    /// The guns of a car fire in turns.
    pub(super) fn draw_gun_flame(&mut self, race: &mut Race, index: usize) {
        let (car, equipment) = (&mut race.cars[index], &mut race.equipment[index]);
        if car.draw_flames != 0 {
            let pictures = &race.pictures.gun_flames[equipment.weapon_flame_type[equipment.active_weapon as usize] as usize];
            self.draw_whole(nth(pictures, 8 * 8, car.direction / 2), 8, car.gun_flame_x, car.gun_flame_y);
            car.draw_flames = 0;
        }
        equipment.active_weapon += 1;
        if equipment.active_weapon >= equipment.weapons_number {
            equipment.active_weapon = 0;
        }
    }

    pub(super) fn draw_rocket_flame(&mut self, race: &mut Race, index: usize) {
        const VERTICAL_SCALE: f64 = 0.833333; // the track is seen from slightly above
        let (car, equipment) = (&race.cars[index], &race.equipment[index]);
        if equipment.using_rocket == 1 && equipment.turbo_bar > 0 && equipment.rocket != 0 {
            let distance = equipment.car_size as f64 * -2.3;
            let front = car.angle as f64 + 180.0;
            let x = round_positive(sin_degrees(front) * distance) - 8;
            let y = round_positive(cos_degrees(front) * distance * VERTICAL_SCALE) - 8;
            let pictures = &race.pictures.rocket_flames[race.progress.rocket_flame];
            let picture = nth(pictures, 16 * 16, car.direction / 4);
            let camera = self.camera;
            let mut is_seen = false;
            self.draw_on_all(|frame, view| {
                let place = view.places_of_cars(race, &camera)[index];
                is_seen = frame.draw_whole(picture, 16, place.0 + x, place.1 + y); // in the original, which is the last one
            });
            if is_seen && race.clock() >= race.cars[index].flame_frame_time + 4 {
                race.progress.rocket_flame ^= 1;
                race.cars[index].flame_frame_time = race.clock();
            }
        }
        race.equipment[index].using_rocket = 0;
    }
}
