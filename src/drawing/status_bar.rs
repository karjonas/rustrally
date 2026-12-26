//! The bar at the left of a race: the panel of the player and a box for each other car. A small panel
//! over the track replaces it when it is hidden.

use super::View;
use super::frame::{Frame, Letters, VIEW_WIDTH, nth};
use crate::files::Files;
use crate::numbers::{round_positive, to_int};
use crate::race::Race;
use crate::race::car::{CARS, Car, Equipment, letters_of_name};
use crate::race::sounds;

pub const BAR_WIDTH: i32 = 64;
const BOX_HEIGHT: i32 = 32;
const PANEL_HEIGHT: i32 = 104;
const PLAYER_BOX_Y: i32 = PANEL_HEIGHT - BOX_HEIGHT;
pub const SMALL_PANEL_HEIGHT: i32 = 32;

const PANEL_SIZE: usize = (BAR_WIDTH * PANEL_HEIGHT) as usize;
const BOX_SIZE: usize = (BAR_WIDTH * BOX_HEIGHT) as usize;
const SMALL_PANEL_SIZE: usize = (BAR_WIDTH * SMALL_PANEL_HEIGHT) as usize;

const DIGIT_WIDTH: i32 = 8;
const DIGIT_HEIGHT: i32 = 10;
const DIGIT_SIZE: usize = (DIGIT_WIDTH * DIGIT_HEIGHT) as usize;
const PERCENT_SIGN: i32 = 10;
const SMALL_DIGIT: (i32, i32) = (super::frame::LETTER, super::frame::LETTER);

/// The number of a place turns in 7 pictures to the next.
const PLACE_PICTURES: i32 = 7;
const PLAYER_PLACE: i32 = 32;
const PLACE: i32 = 24;

const DAMAGE_HEIGHT: i32 = 21;
const DAMAGE_SIZE: usize = (BAR_WIDTH * DAMAGE_HEIGHT) as usize;
const SLIDER_HEIGHT: i32 = 9;
const MINE: (i32, i32) = (8, 6);
const FINISHED: (i32, i32) = (22, 28);
const NEEDLE_POSITIONS: usize = 162;

const FIRST_SOLID: u8 = 64; // the colours of the bars and the dial; those below are the frame around them

#[derive(Default)]
pub struct Pictures {
    pub panel: Vec<u8>, // there is one without weapons
    pub boxes: [Vec<u8>; CARS - 1],
    pub small_panel: Vec<u8>,
    pub digits: Vec<u8>,
    pub damage: Vec<u8>,
    pub player_places: Vec<u8>,
    pub places: Vec<u8>,
    pub finished: Vec<u8>,
    pub wrecked: Vec<u8>,
    pub mine: Vec<u8>,
    pub damage_slider: Vec<u8>,
}

/// The number of a place. The pictures have 16 bits of fraction.
#[derive(Clone, Copy, Default)]
struct TurningPlace {
    place: i32,
    picture: i32,
    target: i32,
    distance: i32,
}

pub struct StatusBar {
    pub pictures: Pictures,
    boxes: [usize; CARS], // which car is in each, the player first
    places: [TurningPlace; CARS],
    needle: [(i32, i32); NEEDLE_POSITIONS],
    x: i32, // at the left border, or further left while it slides away
    warned: bool,
    warned_again: bool,
    duke_has_spoken: bool,
}

impl Default for StatusBar {
    fn default() -> StatusBar {
        StatusBar {
            pictures: Pictures::default(),
            boxes: [0; CARS],
            places: Default::default(),
            needle: std::array::from_fn(|i| {
                let angle = (i + 11) as f64 * 0.01745329251994444;
                let x = 30 + round_positive(libm::cos(angle) * -26.0 - libm::sin(angle));
                (x, 27 + round_positive(libm::sin(angle) * -25.0))
            }),
            x: 0,
            warned: false,
            warned_again: false,
            duke_has_spoken: false,
        }
    }
}

/// The player first.
fn order_of_boxes(player: usize) -> [usize; CARS] {
    let mut others = (0..CARS).filter(|car| *car != player);
    std::array::from_fn(|i| if i == 0 { player } else { others.next().unwrap_or(0) })
}

//--- Loading ----------------------------------------------------------------

impl StatusBar {
    pub fn load(files: &mut dyn Files, player: usize, equipment: &Equipment) -> StatusBar {
        const DAMAGE_FILES: [&str; 6] =
            ["DAM-KUP.BPK", "DAM-PIC.BPK", "DAM-SED.BPK", "DAM-CAM.BPK", "DAM-POR.BPK", "DAM-LOT.BPK"];
        const CAR_PANELS: usize = PANEL_SIZE + BOX_SIZE; // a panel and a box for each car
        const ARCHIVE: &str = "IBFILES.BPA";
        let has_weapons = equipment.use_weapons != 0;
        let boxes = order_of_boxes(player);
        let packed = files.read(ARCHIVE, "BOARDS.BPK");
        let panel = if has_weapons { CAR_PANELS * player } else { CAR_PANELS * CARS + PANEL_SIZE * player };
        let panel = files.unpacked(&packed, panel, PANEL_SIZE);
        let box_pictures = std::array::from_fn(|i| files.unpacked(&packed, CAR_PANELS * boxes[i + 1] + PANEL_SIZE, BOX_SIZE));
        let packed = files.read(ARCHIVE, DAMAGE_FILES[(equipment.car_type as usize).min(5)]);
        let damage = files.unpacked(&packed, 6 * DAMAGE_SIZE * player, 6 * DAMAGE_SIZE);
        let packed = files.read(ARCHIVE, "SMALLBAR.BPK");
        let small_panel = if has_weapons { player } else { player + CARS };
        let small_panel = files.unpacked(&packed, SMALL_PANEL_SIZE * small_panel, SMALL_PANEL_SIZE);
        let mut picture = |file, size| files.picture(ARCHIVE, file, size);
        let pictures = Pictures {
            panel,
            boxes: box_pictures,
            small_panel,
            damage,
            wrecked: picture("RASTI1.BPK", BOX_SIZE),
            finished: picture("GOALNUM2.BPK", (FINISHED.0 * FINISHED.1) as usize),
            mine: picture("SIDEBOM1.BPK", (MINE.0 * MINE.1) as usize),
            damage_slider: picture("DAMSLID.BPK", (BAR_WIDTH * SLIDER_HEIGHT) as usize),
            digits: picture("BIGNUM6.BPK", 11 * DIGIT_SIZE),
            player_places: picture("OWN-NUM1.BPK", 22 * (PLAYER_PLACE * PLAYER_PLACE) as usize),
            places: picture("OTH-NUM1.BPK", 22 * (PLACE * PLACE) as usize),
        };
        StatusBar { pictures, ..StatusBar::default() }
    }

    /// Before a race.
    pub fn forget_comments(&mut self) {
        self.warned = false;
        self.warned_again = false;
        self.duke_has_spoken = false;
    }

    pub fn reset(&mut self, cars: &[Car], player: usize) {
        self.boxes = order_of_boxes(player);
        for (place, car) in self.places.iter_mut().zip(self.boxes) {
            let number = cars.get(car).map_or(1, |car| car.race_position as i32);
            let target = PLACE_PICTURES * (number - 1);
            *place = TurningPlace { place: number, picture: target << 16, target, distance: 0 };
        }
    }
}

//--- What both panels show --------------------------------------------------

fn box_y(number: usize) -> i32 {
    PLAYER_BOX_Y + BOX_HEIGHT * number as i32
}

/// Of a bar of the equipment.
fn rounded_up(bar: i32, scale: f64) -> i32 {
    to_int((bar as f64 * scale).ceil())
}

fn percentage(bar: i32) -> i32 {
    rounded_up(bar, 0.0009765625)
}

impl Frame {
    /// The last digit is at `x`.
    fn draw_number(&mut self, digits: &[u8], (width, height): (i32, i32), number: i32, least_digits: i32, x: i32, y: i32) {
        let (mut rest, mut x, mut drawn) = (number.max(0), x, 0);
        while drawn < least_digits || rest > 0 {
            self.draw(nth(digits, (width * height) as usize, rest % 10), width, height, x, y);
            rest /= 10;
            x -= width;
            drawn += 1;
        }
    }

    fn draw_time(&mut self, letters: &Letters, ticks: i32, x: i32, y: i32) {
        const TICKS_PER_SECOND: i32 = 70;
        let (seconds, rest) = (ticks / TICKS_PER_SECOND, ticks % TICKS_PER_SECOND);
        self.draw_number(letters.digits(), SMALL_DIGIT, seconds / 60, 1, x + 27, y);
        self.draw_number(letters.digits(), SMALL_DIGIT, seconds % 60, 2, x + 41, y);
        self.draw_number(letters.digits(), SMALL_DIGIT, to_int(rest as f64 * 1.42), 2, x + 55, y);
    }

    fn blacken(&mut self, x: i32, y: i32, width: i32) {
        for point in self.row_mut(x, y, width) {
            if *point >= FIRST_SOLID {
                *point = 0;
            }
        }
    }

    // The panels show full bars; what is missing is painted black.

    fn empty_turbo_bar(&mut self, bar: i32, x: i32, y: i32) {
        let filled = to_int(bar as f64 * 0.000556640625).clamp(0, 58);
        for row in 0..7 {
            self.blacken(x + 4 + filled, y + row, 58 - filled);
        }
    }

    fn empty_weapons_bar(&mut self, bar: i32, x: i32, y: i32) {
        let filled = to_int(bar as f64 * 0.000537109375).clamp(0, 55);
        for row in 0..3 {
            self.row_mut(x + 4 + filled, y + row, 55 - filled).fill(0);
        }
    }
}

impl StatusBar {
    /// Where the two panels have the same things.
    fn draw_weapons_or_time(&self, frame: &mut Frame, race: &mut Race, letters: &Letters, x: i32, y: i32) {
        let equipment = &race.equipment[race.player];
        if equipment.use_weapons != 0 {
            frame.empty_weapons_bar(equipment.weapons_bar, x, y + 3);
            for i in 0..equipment.mines {
                frame.draw(&self.pictures.mine, MINE.0, MINE.1, x + MINE.0 * i, y - 3);
            }
            return;
        }
        // For a while after each lap, its time instead of that of the new one.
        let progress = &mut race.progress;
        let shows_last_lap = progress.last_lap_shown > 0;
        frame.draw_time(letters, if shows_last_lap { progress.last_lap_ticks } else { progress.lap_ticks }, x, y);
        if shows_last_lap {
            progress.count_down_last_lap();
        }
    }

    fn draw_damage_percentage(&self, frame: &mut Frame, race: &Race, x: i32, y: i32) {
        let digits = &self.pictures.digits;
        let damage = 100 - percentage(race.equipment[race.player].damage_bar);
        frame.draw_number(digits, (DIGIT_WIDTH, DIGIT_HEIGHT), damage, 1, x, y);
        frame.draw(nth(digits, DIGIT_SIZE, PERCENT_SIGN), DIGIT_WIDTH, DIGIT_HEIGHT, x + DIGIT_WIDTH, y);
    }

    fn comment_damage(&mut self, race: &mut Race, last_words_of_duke: i32) {
        let damage_bar = race.equipment[race.player].damage_bar;
        let is_duke = race.participants[race.player].is_duke();
        let mut play_once = |was_played: &mut bool, voice: i32| {
            if !std::mem::replace(was_played, true) {
                race.play_voice(voice);
            }
        };
        if damage_bar < 20480 {
            play_once(&mut self.warned, sounds::CRITICAL_DAMAGE);
        }
        if damage_bar < 10240 {
            play_once(&mut self.warned_again, sounds::CRITICAL_DAMAGE);
        }
        if damage_bar == 0 && is_duke {
            play_once(&mut self.duke_has_spoken, last_words_of_duke);
        }
    }

    fn draw_small_panel(&mut self, frame: &mut Frame, race: &mut Race, letters: &Letters) {
        frame.draw(&self.pictures.small_panel, BAR_WIDTH, SMALL_PANEL_HEIGHT, 0, 0);
        frame.empty_turbo_bar(race.equipment[race.player].turbo_bar, 0, 7);
        self.draw_weapons_or_time(frame, race, letters, 0, 16);
        self.draw_damage_percentage(frame, race, 48, 22);
        self.comment_damage(race, sounds::THIS_SUCKS);
    }
}

//--- The full bar -----------------------------------------------------------

impl TurningPlace {
    fn turn(&mut self, place: i32, ticks: i32) {
        if place != self.place {
            self.picture = (PLACE_PICTURES * (self.place - 1)) << 16;
            self.target = PLACE_PICTURES * (place - 1);
            self.distance = (place - self.place) << 16;
            self.place = place;
        }
        self.picture += ((self.distance as i64 * (ticks * 0x8000) as i64) >> 16) as i32;
        let picture = self.shown_picture();
        if if self.distance > 0 { picture > self.target } else { picture < self.target } {
            self.picture = self.target << 16;
        }
    }

    fn shown_picture(&self) -> i32 {
        (self.picture + 0x8000) >> 16
    }
}

impl StatusBar {
    fn draw_boxes(&self, frame: &mut Frame, race: &Race) {
        frame.copy(&self.pictures.panel, BAR_WIDTH, PANEL_HEIGHT, self.x, 0);
        for (i, picture) in self.pictures.boxes.iter().enumerate() {
            frame.copy(picture, BAR_WIDTH, BOX_HEIGHT, self.x, box_y(i + 1));
        }
        for i in 0..race.cars.len() {
            if race.cars[self.boxes[i]].has_finished != 0 {
                frame.draw(&self.pictures.finished, FINISHED.0, FINISHED.1, self.x + 4, box_y(i) + 6);
            }
        }
        // Every other point of an empty box is black.
        for i in race.cars.len()..CARS {
            for y in 0..BOX_HEIGHT {
                let row = frame.row_mut(self.x, box_y(i) + y, BAR_WIDTH);
                row.iter_mut().skip(y as usize % 2).step_by(2).for_each(|point| *point = 0);
            }
        }
    }

    fn draw_laps(&self, frame: &mut Frame, race: &Race) {
        let mut draw = |number: i32, x: i32, i: usize| {
            let digit = nth(&self.pictures.digits, DIGIT_SIZE, number);
            frame.draw(digit, DIGIT_WIDTH, DIGIT_HEIGHT, self.x + x, box_y(i) + 18);
        };
        for i in 0..race.cars.len() {
            draw(race.laps, if i > 0 { 26 } else { 21 }, i);
        }
        for i in 0..race.cars.len() {
            draw(race.cars[self.boxes[i]].current_lap as i32, if i > 0 { 4 } else { 2 }, i);
        }
    }

    /// It comes in from the right the more damage a car has.
    fn draw_damage_sliders(&self, frame: &mut Frame, race: &Race) {
        for i in 1..race.cars.len() {
            let life = percentage(race.equipment[self.boxes[i]].damage_bar);
            let width = to_int(64.0 - life as f64 * 0.6369426751592356).clamp(0, BAR_WIDTH);
            for (line, y) in self.pictures.damage_slider.chunks_exact(BAR_WIDTH as usize).zip(0..SLIDER_HEIGHT) {
                let row = frame.row_mut(self.x + BAR_WIDTH - width, box_y(i) + y, width);
                row.copy_from_slice(&line[(BAR_WIDTH - width) as usize..]);
            }
        }
    }

    fn draw_places(&mut self, frame: &mut Frame, race: &Race) {
        for i in 0..race.cars.len() {
            let place = &mut self.places[i];
            place.turn(race.cars[self.boxes[i]].race_position as i32, race.progress.ticks_since_last_picture);
            let picture = place.shown_picture();
            if i == 0 {
                let picture = nth(&self.pictures.player_places, (PLAYER_PLACE * PLAYER_PLACE) as usize, picture);
                frame.copy(picture, PLAYER_PLACE, PLAYER_PLACE, self.x + 32, box_y(0));
            } else {
                let picture = nth(&self.pictures.places, (PLACE * PLACE) as usize, picture);
                frame.copy(picture, PLACE, PLACE, self.x + 40, box_y(i) + 8);
            }
        }
    }

    /// Paints the dial black from the speed of the car on, with lines to the centre.
    fn draw_speed(&self, frame: &mut Frame, race: &Race) {
        const CENTRE: (i32, i32) = (32, 33);
        let part = race.cars[race.player].velocity / race.equipment[race.player].engine as f64;
        let position = to_int(part * 162.0).saturating_add(1).max(1) as usize;
        for (x, y) in self.needle.iter().skip(position) {
            let rows = CENTRE.1 - y;
            let step = (CENTRE.0 - x) * 256 / rows;
            for row in 0..rows {
                frame.blacken(self.x + x + ((step * (row + 1)) >> 8), y + row, 2);
            }
        }
    }

    fn draw_full_bar(&mut self, frame: &mut Frame, race: &mut Race, letters: &Letters) {
        let cars = race.cars.len();
        self.draw_boxes(frame, race);
        self.draw_laps(frame, race);
        self.draw_damage_sliders(frame, race);
        for i in 0..cars {
            let y = if i > 0 { box_y(i) + 2 } else { 2 };
            frame.write(letters, &letters_of_name(&race.equipment[self.boxes[i]].name), self.x + 3, y);
        }
        self.draw_places(frame, race);
        self.draw_speed(frame, race);
        self.draw_weapons_or_time(frame, race, letters, self.x, 44);
        frame.empty_turbo_bar(race.equipment[race.player].turbo_bar, self.x, 34);
        self.draw_damage_percentage(frame, race, self.x + 14, 71);
        self.comment_damage(race, sounds::HAIL_TO_THE_KING);
        let damage = 5 - rounded_up(race.equipment[race.player].damage_bar, 0.000048828125);
        frame.copy(nth(&self.pictures.damage, DAMAGE_SIZE, damage), BAR_WIDTH, DAMAGE_HEIGHT, self.x, 50);
        for i in 0..cars {
            if race.equipment[self.boxes[i]].damage_bar <= 0 {
                frame.draw(&self.pictures.wrecked, BAR_WIDTH, BOX_HEIGHT, self.x, box_y(i));
            }
        }
    }

    pub fn draw(&mut self, frame: &mut Frame, view: &View, race: &mut Race, letters: &Letters) {
        self.x = view.left - BAR_WIDTH;
        if view.width == VIEW_WIDTH {
            race.progress.count_down_last_lap(); // and once more with the time, like the original
        }
        if self.x < 0 {
            self.draw_small_panel(frame, race, letters);
        }
        if view.width < VIEW_WIDTH {
            self.draw_full_bar(frame, race, letters);
        }
    }
}
