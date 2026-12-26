//! The colours of the menus, and how they are shown: the brightness goes from 0 (black) to 100.

use super::pictures::{Colour, Pictures};
use std::ops::Range;

pub const COLOURS: usize = 256;
pub const FULL_BRIGHTNESS: i32 = 100;

const PULSING: usize = 16; // the first one, of 16
pub const COLOURS_OF_CAR: Range<usize> = 64..96;
pub const COLOURS_OF_LOGO: Range<usize> = 96..128; // it stays at the top of all menus
pub const PLAYER_TEXTS: Range<usize> = 176..183;
const BACKGROUND: usize = 192; // of 32

const RAMP_STEPS: i32 = 16;
const SHORT_RAMP_STEPS: i32 = 8;
const BACKGROUND_STEPS: i32 = 32;
const BACKGROUND_PALETTE: usize = 512;
const DARKEST_PULSE: i32 = 49;

pub type Change = (usize, Colour); // the number of a colour and what it is now

/// Hundredths of a part, with 16 bits of fraction. Multiplied by the brightness it is the part itself.
fn hundredth_of(part: u8) -> i32 {
    ((part as i32) << 16) / 100
}

fn shown_part(hundredth: i32, brightness: i32) -> u8 {
    ((hundredth * brightness + 0x8000) >> 16) as u8
}

/// The colour of a car goes from a tenth of itself up to itself, and then on towards white.
fn part_of_ramp(part: u8, step: i32, steps: i32) -> u8 {
    let part = part as f64;
    let darkest = 0.1 * part;
    if step < steps {
        let slope = ((part - darkest) / steps as f64) as f32;
        return (step as f64 * slope as f64 + darkest) as u8;
    }
    let slope = ((63.0 - part) / steps as f64) as f32;
    ((step - steps) as f64 * slope as f64 + part) as u8
}

fn part_of_text(part: u8, step: usize) -> u8 {
    const BRIGHTEST: i32 = 63;
    #[allow(clippy::excessive_precision)] // as in the original
    let slope = (part as f64 * 0.14285715) as f32;
    let value = slope as f64 * step as f64 + part as f64 * 0.1666666666666667;
    (value as i32).min(BRIGHTEST) as u8
}

/// What `COLOURS_OF_CAR` are.
pub fn colours_of_car(car: Colour) -> impl Iterator<Item = Change> {
    COLOURS_OF_CAR.zip(0..).map(move |(number, step)| (number, car.map(|part| part_of_ramp(part, step, RAMP_STEPS))))
}

pub struct MenuColours {
    hundredths: [[i32; 3]; COLOURS],
    filed: [[i32; 3]; COLOURS], // as they are in the file
    background: usize,
    pulse: i32,
    is_pulse_rising: bool,
    frames: u32,
}

impl Default for MenuColours {
    fn default() -> MenuColours {
        MenuColours {
            hundredths: [[0; _]; _],
            filed: [[0; _]; _],
            background: BACKGROUND_PALETTE - 1,
            pulse: FULL_BRIGHTNESS,
            is_pulse_rising: false,
            frames: 0,
        }
    }
}

impl MenuColours {
    fn set(&mut self, colour: usize, parts: Colour) {
        self.hundredths[colour] = parts.map(hundredth_of);
    }

    /// 16 colours, from dark to light.
    pub fn set_car(&mut self, first: usize, car: Colour) {
        for step in 0..2 * SHORT_RAMP_STEPS {
            self.set(first + step as usize, car.map(|part| part_of_ramp(part, step, SHORT_RAMP_STEPS)));
        }
    }

    pub fn load(&mut self, palette: &[Colour]) {
        for (number, colour) in (0..COLOURS).zip(palette) {
            self.set(number, *colour);
        }
    }

    pub fn load_menus(&mut self, pictures: &Pictures) {
        self.load(&pictures.palette);
        self.filed = self.hundredths;
    }

    fn colours_of_background(&self, pictures: &Pictures) -> impl Iterator<Item = Change> + use<> {
        let colour = pictures.background_colours[self.background];
        (0..BACKGROUND_STEPS).map(move |step| (BACKGROUND + step as usize, colour.map(|part| (part as i32 * step / 64) as u8)))
    }

    /// The palette of the menus with the colours of the player and of the background as they are now.
    pub fn rebuild(&mut self, pictures: &Pictures, colour_of_player: usize) {
        self.load_menus(pictures);
        let car = pictures.player_colours[colour_of_player];
        let texts = PLAYER_TEXTS.zip(0..).map(|(number, step)| (number, car.map(|part| part_of_text(part, step))));
        for (number, colour) in colours_of_car(car).chain(texts).chain(self.colours_of_background(pictures)) {
            self.set(number, colour);
        }
        for number in PULSING..PULSING + RAMP_STEPS as usize {
            self.hundredths[number] = self.filed[number].map(|part| hundredth_of(shown_part(part, self.pulse)));
        }
    }

    pub fn shown(&self, number: usize, brightness: i32) -> Colour {
        self.hundredths[number].map(|part| shown_part(part, brightness))
    }

    pub fn reset_pulse(&mut self) {
        self.pulse = FULL_BRIGHTNESS;
        self.is_pulse_rising = false;
    }

    /// At every frame: the colours that pulse, and sometimes those of the background.
    pub fn animate(&mut self, pictures: &Pictures) -> Vec<Change> {
        const PULSE_STEP: i32 = 3;
        const FRAMES_PER_BACKGROUND: u32 = 70;
        let pulsing = PULSING..PULSING + RAMP_STEPS as usize;
        let mut changes: Vec<_> =
            pulsing.map(|number| (number, self.filed[number].map(|part| shown_part(part, self.pulse)))).collect();
        match self.pulse {
            DARKEST_PULSE => self.is_pulse_rising = true,
            FULL_BRIGHTNESS => self.is_pulse_rising = false,
            _ => (),
        }
        self.pulse += if self.is_pulse_rising { PULSE_STEP } else { -PULSE_STEP };
        self.frames = self.frames.wrapping_add(1);
        if self.frames % FRAMES_PER_BACKGROUND == 1 {
            self.background = self.background.checked_sub(1).unwrap_or(BACKGROUND_PALETTE - 1);
            changes.extend(self.colours_of_background(pictures));
        }
        changes
    }
}
