//! Smoke, explosions, people, labels, and what a mushroom does to the picture.

use super::frame::{Frame, VIEW_HEIGHT, nth};
use super::{Drawing, View};
use crate::numbers::to_int;
use crate::race::Race;
use crate::race::car::SMOKE_PUFFS;
use crate::race::pedestrians::{PEDESTRIANS, SIZE};
use crate::race::power_ups::POWER_UPS;
use std::sync::LazyLock;

//--- Smoke and shots --------------------------------------------------------

impl Drawing {
    pub(super) fn draw_smoke(&mut self, race: &mut Race, index: usize) {
        let car = &mut race.cars[index];
        let left = (&mut car.smoke_left_age, &car.smoke_left_x, &car.smoke_left_y);
        let right = (&mut car.smoke_right_age, &car.smoke_right_x, &car.smoke_right_y);
        for (ages, xs, ys) in [left, right] {
            for i in 0..SMOKE_PUFFS - 1 {
                let age = &mut ages[i];
                if *age <= 0 {
                    continue;
                }
                if *age <= 12 {
                    self.draw_whole(nth(&race.pictures.smoke, 8 * 8, (*age - 1) / 4), 8, xs[i] - 4, ys[i] - 4);
                }
                *age += race.progress.ticks_since_last_picture;
                if *age > 12 {
                    *age = 0;
                }
            }
        }
    }

    /// Mines that explode. The frame is -1 in one that still waits.
    pub(super) fn draw_explosions(&mut self, race: &mut Race) {
        let mut i = 0;
        while i < race.progress.mine_count as usize {
            let mine = race.mines[i];
            if mine.explosion_frame == -1 {
                i += 1;
                continue;
            }
            if mine.explosion_frame < 5 {
                self.draw_whole(nth(&race.pictures.explosions, 16 * 16, mine.explosion_frame), 16, mine.x - 8, mine.y - 8);
            }
            if race.clock() >= mine.explosion_tick + 5 {
                race.mines[i].explosion_frame += 1;
                race.mines[i].explosion_tick = race.clock();
            }
            if race.mines[i].explosion_frame > 5 {
                let count = race.progress.mine_count as usize;
                race.mines.copy_within(i + 1..count, i);
                race.progress.mine_count -= 1;
            } else {
                i += 1;
            }
        }
    }

    /// An impact is seen in three pictures of the game; the next one may already start meanwhile.
    pub(super) fn draw_impacts(&mut self, race: &mut Race, index: usize) {
        let car = &mut race.cars[index];
        let mut draw = |frame: i32, x: i32, y: i32| {
            self.draw_whole(nth(&race.pictures.impacts, 8 * 8, frame - 1), 8, x, y);
        };
        if car.impact_frame_oldest > 0 {
            draw(car.impact_frame_oldest, car.impact_oldest_x, car.impact_oldest_y);
            car.impact_frame_oldest = 0;
        }
        if car.impact_frame_previous > 0 {
            (car.impact_oldest_x, car.impact_oldest_y) = (car.impact_previous_x, car.impact_previous_y);
            draw(car.impact_frame_previous, car.impact_previous_x, car.impact_previous_y);
            car.impact_frame_oldest = car.impact_frame_previous + 1;
            car.impact_frame_previous = 0;
        }
        if car.impact_frame > 0 {
            (car.impact_previous_x, car.impact_previous_y) = (car.impact_x, car.impact_y);
            draw(car.impact_frame, car.impact_x, car.impact_y);
            car.impact_frame_previous = car.impact_frame + 1;
            car.impact_frame = 0;
        }
    }
}

//--- People -----------------------------------------------------------------

const WALK_PICTURES: i32 = 3;
const SIDES: i32 = 4;

impl Race<'_> {
    fn animate_person(&mut self, number: usize) {
        const PICTURE_TICKS: i32 = 5;
        const LAST_BLOOD_PICTURE: i32 = 7;
        if self.clock() < self.pedestrians[number].picture_time + PICTURE_TICKS {
            return;
        }
        let person = &mut self.pedestrians[number];
        if person.is_dead != 0 {
            if person.picture >= LAST_BLOOD_PICTURE {
                return;
            }
            person.picture += 1;
        } else if person.picture == (if person.walks_back != 0 { 0 } else { WALK_PICTURES - 1 }) {
            person.walks_back = (person.walks_back == 0) as i32;
        } else {
            person.picture += if person.walks_back != 0 { -1 } else { 1 };
        }
        self.pedestrians[number].picture_time = self.clock();
    }

    fn look_at_player(&mut self, number: usize) {
        // The first index is 1 if the player is further right, the second if further down.
        const SIDES: [[i32; 2]; 2] = [[2, 1], [3, 0]];
        const SIDES_REVERSED: [[i32; 2]; 2] = [[0, 3], [1, 2]]; // the pictures are upside down
        let (player, person) = (&self.cars[self.player], &mut self.pedestrians[number]);
        let (x, y) = (to_int(player.x as f64), player.y as f64);
        if x != person.x && y != person.y as f64 {
            let sides = if self.track.is_reversed { SIDES_REVERSED } else { SIDES };
            person.side = sides[(x > person.x) as usize][(y > person.y as f64) as usize];
        }
    }
}

impl Drawing {
    pub(super) fn draw_people(&mut self, race: &mut Race) {
        for i in 0..PEDESTRIANS {
            race.animate_person(i);
            if race.pedestrians[i].is_dead == 0 {
                race.look_at_player(i);
            }
        }
        for person in race.pedestrians.iter().filter(|person| person.x != 0 && person.y != 0) {
            let (pictures, picture) = if person.is_dead != 0 {
                (&race.pictures.blood[(person.x % 2 != 0) as usize], person.picture)
            } else {
                (&race.pictures.people, person.picture + WALK_PICTURES * (person.side + SIDES * person.who))
            };
            let picture = nth(pictures, (SIZE * SIZE) as usize, picture);
            self.draw_on_all(|frame, view| {
                let (x, y) = (person.x - view.x, person.y - view.y);
                if x > -SIZE && x < frame.width() && y > -SIZE && y < VIEW_HEIGHT {
                    frame.draw(picture, SIZE, SIZE, view.left + x, y);
                }
            });
        }
    }

    /// What was just picked up, floating over the place for a while.
    pub(super) fn draw_labels(&mut self, race: &mut Race) {
        for i in 0..POWER_UPS {
            let power_up = &mut race.power_ups[i];
            let y = (power_up.label_time >> 3) + power_up.y - 10;
            if power_up.label_time <= 0 || race.money_of_bag <= 0 {
                continue;
            }
            power_up.label_time -= race.progress.ticks_since_last_picture;
            let text = power_up.label(race.money_of_bag);
            let letters = &self.letters;
            let write = |frame: &mut Frame, view: &View| {
                let (x, y) = view.place(power_up.x, y);
                if (-18..frame.width()).contains(&x) && (0..VIEW_HEIGHT - 6).contains(&y) {
                    frame.write(letters, text.as_bytes(), x, y);
                }
            };
            if let Some(modern) = &mut self.modern {
                write(&mut modern.frame, &modern.view);
                if let Some(under) = &mut modern.under {
                    write(under, &modern.view);
                }
            }
            write(&mut self.frame, &self.view);
        }
    }
}

//--- Mushroom ---------------------------------------------------------------

/// Angles here are in 1/1024 of a degree.
const CIRCLE: i32 = 360 * 1024;

/// From 0 to 999 degrees, times 1024.
static SINE: LazyLock<[i32; 1000]> = LazyLock::new(|| std::array::from_fn(|i| to_int(libm::sin(i as f64 * 0.0175) * 1024.0)));

/// Also for negative angles.
fn sine_around(angle: i32) -> i32 {
    SINE[((angle >> 10) + 360) as usize]
}

/// Copies the picture to the window in waves. `angle` is that of the picture before, in degrees.
pub fn draw_mushroom_wave(window: &mut [u8], frame: &Frame, view: &View, angle: &mut i32) {
    let width = frame.width();
    let sine = |angle: i32| SINE[angle as usize];
    *angle = (*angle + 3) % 360;
    let row_step = 2 * sine(2 * *angle) + 4000;
    let column_step = 2 * sine(*angle + 125) + 4000;
    let mut row_angle = *angle;
    for (lines, y) in window.chunks_exact_mut(2 * width as usize).zip((0..VIEW_HEIGHT).step_by(2)) {
        let (upper, lower) = lines.split_at_mut(width as usize);
        upper[..view.left as usize].copy_from_slice(frame.row(0, y, view.left));
        lower[..view.left as usize].copy_from_slice(frame.row(0, y + 1, view.left));
        row_angle = (row_angle + row_step) % CIRCLE;
        let mut column_angle = 256 * sine(2 * *angle + 1 + y / 2);
        for x in (view.left..width - 1).step_by(2) {
            let wave = (*angle + 76 + (x - view.left) / 2) % 360;
            let from_x = x + (sine_around(column_angle) >> 8);
            let from_y = y + (sine_around(row_angle + 256 * sine(wave)) >> 7);
            column_angle += column_step;
            if column_angle >= CIRCLE {
                column_angle -= CIRCLE;
            }
            // Blocks of 2x2 points; black where the wave comes from outside.
            let is_inside = (view.left..width - 1).contains(&from_x) && (0..VIEW_HEIGHT - 1).contains(&from_y);
            for (line, row) in [&mut *upper, &mut *lower].into_iter().zip(from_y..) {
                let points = &mut line[x as usize..][..2];
                if is_inside {
                    points.copy_from_slice(frame.row(from_x, row, 2));
                } else {
                    points.fill(0);
                }
            }
        }
    }
}
