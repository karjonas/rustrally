//! How a race comes and goes: palettes and the track that tilts or swings. The steps are in
//! race_fades.rs.

use super::frame::{Frame, VIEW_HEIGHT};
use super::status_bar::BAR_WIDTH;
use crate::numbers::{cos_degrees, sin_degrees, to_int};
use crate::race::start::{COLOURS_OF_CAR, FIRST_CAR_COLOUR, PALETTE_SIZE};

pub type Palette = [u8; PALETTE_SIZE]; // red, green and blue from 0 to 63 for each colour
pub const COLOURS: usize = 256;
pub const FADE_STEPS: i32 = 63;

const BRIGHTEST: i32 = 63;

//--- Palettes ---------------------------------------------------------------

pub fn darkened(palette: &Palette, brightness: f64) -> Palette {
    palette.map(|part| to_int(part as f64 * brightness) as u8)
}

/// 0 is black and `FADE_STEPS` is how it is.
pub fn dimmed(palette: &Palette, brightness: i32) -> Palette {
    palette.map(|part| ((2 * part as i32 * brightness + FADE_STEPS) / (2 * FADE_STEPS)) as u8)
}

fn is_colour_of(player: usize, colour: usize) -> bool {
    let first = FIRST_CAR_COLOUR + COLOURS_OF_CAR * player;
    (first..first + COLOURS_OF_CAR).contains(&colour)
}

/// How bright each colour is.
pub fn greys(palette: &Palette) -> [u8; COLOURS] {
    let parts = |colour: usize| std::array::from_fn(|part| palette[3 * colour + part] as f64);
    std::array::from_fn(|colour| {
        let [red, green, blue]: [f64; 3] = parts(colour);
        to_int((red * 29.9 + green * 58.8 + blue * 11.3) * 0.01) as u8
    })
}

/// The track in grey and the car of the player in its colour. The angle of the track makes it lighter.
pub fn grey_track(palette: &Palette, greys: &[u8; COLOURS], player: usize, angle: f32) -> Palette {
    std::array::from_fn(|i| {
        let part = if is_colour_of(player, i / 3) { palette[i] } else { greys[i / 3] };
        to_int((part as f64 * angle as f64 / 90.0) as f32 as f64) as u8
    })
}

fn mixed(a: i32, weight_a: i32, b: i32, weight_b: i32) -> u8 {
    ((a * weight_a + b * weight_b + 128) >> 8).min(BRIGHTEST) as u8
}

/// Changes only the car of the player. From 0, the colours of the track, to 256, 1.7 times as bright.
pub fn flash_car(shown: &mut Palette, palette: &Palette, player: usize, brightness: i32) {
    for (i, (shown, part)) in shown.iter_mut().zip(palette).enumerate() {
        if is_colour_of(player, i / 3) {
            let value = *part as i32;
            *shown = mixed(value, 256, to_int((value * brightness) as f64 * 0.7), 1);
        }
    }
}

/// Changes all but the car of the player: from 0, in grey, to 256, the colours of the track.
pub fn mix_colours(shown: &mut Palette, palette: &Palette, greys: &[u8; COLOURS], player: usize, weight: i32) {
    for (i, (shown, part)) in shown.iter_mut().zip(palette).enumerate() {
        if !is_colour_of(player, i / 3) {
            *shown = mixed(*part as i32, weight, greys[i / 3] as i32, 256 - weight);
        }
    }
}

//--- The tilted track -------------------------------------------------------

/// With the status bar, the track is tilted around a horizontal line while the bar slides.
pub struct TiltedTrack {
    track: Vec<u8>, // a point before the first line, a black line at the end
    panel: Vec<u8>,
    width: i32, // of the track
    is_upside_down: bool,
}

impl TiltedTrack {
    pub fn new(frame: &Frame, is_upside_down: bool) -> TiltedTrack {
        let width = frame.width() - BAR_WIDTH;
        let mut track = vec![0; (1 + VIEW_HEIGHT * width + width) as usize];
        let mut panel = Vec::new();
        for y in 0..VIEW_HEIGHT {
            let row = if is_upside_down { VIEW_HEIGHT - 1 - y } else { y };
            let start = (1 + width * row) as usize;
            track[start..start + width as usize].copy_from_slice(frame.row(BAR_WIDTH, y, width));
            panel.extend_from_slice(frame.row(0, y, BAR_WIDTH));
        }
        TiltedTrack { track, panel, width, is_upside_down }
    }

    /// The angle goes from 1 (lying flat, not visible) to 90 (facing the player).
    pub fn draw(&self, window: &mut [u8], angle: f32) {
        let angle = angle as f64;
        let size = VIEW_HEIGHT * self.width;
        // In the copy, for each line of the screen.
        let step = to_int(size as f64 / (sin_degrees(angle) * VIEW_HEIGHT as f64));
        let narrowing = to_int(cos_degrees(angle) * 170.0);
        let panel_width = to_int(angle * 0.7142857142857143) as usize;
        let mut position = if self.is_upside_down { VIEW_HEIGHT * step } else { 0 };
        let panels = self.panel.chunks_exact(BAR_WIDTH as usize);
        for (line, panel) in window.chunks_exact_mut((BAR_WIDTH + self.width) as usize).zip(panels) {
            let offset = (position / self.width * self.width).min(size);
            let (bar, track) = line.split_at_mut(BAR_WIDTH as usize);
            bar[..panel_width].copy_from_slice(&panel[panel.len() - panel_width..]);
            bar[panel_width..].fill(0);
            draw_narrow_line(track, &self.track[offset as usize..], (narrowing * offset) >> 16);
            position += if self.is_upside_down { -step } else { step };
        }
    }
}

/// Draws a line of the track with less width, in the middle and with black at both sides.
fn draw_narrow_line(line: &mut [u8], from: &[u8], narrower: i32) {
    let all = line.len();
    let edge = all.div_ceil(26); // what is cleared; the track does not move further in one step
    let width = all - 1 - narrower as usize;
    let left = narrower as usize / 2;
    let right = left + width;
    line[left - left.min(edge)..left].fill(0);
    let (mut to, mut fraction) = (left, 0);
    for point in &from[..all] {
        line[to] = *point;
        fraction += width;
        if fraction >= all {
            fraction -= all;
            to += 1;
        }
    }
    line[right..all.min(right + edge)].fill(0);
}

//--- The picture that swings away -------------------------------------------

/// Turned around the top left corner of the screen, in blocks of 2x2 points.
pub fn draw_turned_picture(window: &mut [u8], picture: &[u8], angle: f64) {
    assert!(window.len() == picture.len());
    let width = window.len() as i32 / VIEW_HEIGHT;
    let sine = to_int(libm::sin(angle) * 1024.0);
    let cosine = to_int(libm::cos(angle) * 1024.0);
    for y in (1..VIEW_HEIGHT).step_by(2) {
        for x in (1..width).step_by(2) {
            let from_x = ((cosine * x) >> 10) - ((sine * y) >> 10);
            let from_y = ((cosine * y) >> 10) + ((sine * x) >> 10);
            let is_inside = from_x > 0 && from_x < width - 1 && from_y > 0 && from_y < VIEW_HEIGHT - 1;
            for line in 0..2 {
                let to = (width * (y - 1 + line) + x - 1) as usize;
                if is_inside {
                    let from = (width * (from_y + line) + from_x) as usize;
                    window[to..to + 2].copy_from_slice(&picture[from..from + 2]);
                } else {
                    window[to..to + 2].fill(0);
                }
            }
        }
    }
}
