//! The start light and the chequered flag. Both slide in at the top right.

use super::frame::{Frame, VIEW_WIDTH, nth};
use crate::race::sounds::{self, *};
use crate::race::{Light, Race};

const WIDTH: i32 = 80;
pub const HEIGHT: i32 = 60;

/// `x` goes from its place to the right, out of the view.
fn draw_sign(frame: &mut Frame, pictures: &[u8], number: i32, x: i32) {
    frame.copy(nth(pictures, (WIDTH * HEIGHT) as usize, number), WIDTH, HEIGHT, VIEW_WIDTH - WIDTH + x, 0);
}

pub struct StartLight {
    x: i32,
    was_announced: bool,
}

impl Default for StartLight {
    fn default() -> StartLight {
        StartLight { x: WIDTH, was_announced: false }
    }
}

impl StartLight {
    /// It slides in, changes, and slides out when the race starts.
    /// Returns where it starts.
    pub fn draw(&mut self, frame: &mut Frame, race: &mut Race) -> Option<i32> {
        let ticks = race.progress.ticks_since_last_picture;
        let picture = match race.progress.frame {
            ..=130 => {
                if !std::mem::replace(&mut self.was_announced, true) {
                    race.play_voice(sounds::GET_READY);
                }
                self.x = (self.x - ticks).max(0);
                0
            }
            131..=190 => {
                if race.progress.light == Light::Off {
                    race.play(CHANNEL_HIT, sounds::BEEP, FULL_VOLUME, 0x20000);
                }
                race.progress.light = Light::Ready;
                self.x = 0;
                1
            }
            191..290 => {
                if race.progress.light == Light::Ready {
                    race.progress.restart_clock(&mut race.cars[race.player]);
                    race.play(CHANNEL_HIT, sounds::BEEP, FULL_VOLUME, NORMAL_PITCH);
                }
                race.progress.light = Light::Go;
                self.x = if self.x + ticks > WIDTH { WIDTH } else { self.x + 2 * ticks };
                2
            }
            _ => return None,
        };
        draw_sign(frame, &race.pictures.start_light, picture, self.x);
        Some(VIEW_WIDTH - WIDTH + self.x)
    }
}

pub struct EndFlag {
    x: i32,
    picture: i32, // with 16 bits of fraction
}

impl Default for EndFlag {
    fn default() -> EndFlag {
        EndFlag { x: WIDTH, picture: 0 }
    }
}

impl EndFlag {
    /// When the winner finishes. Returns where it starts.
    pub fn draw(&mut self, frame: &mut Frame, race: &Race) -> i32 {
        const PICTURES: i32 = 64;
        let ticks = race.progress.ticks_since_last_picture;
        self.x = (self.x - ticks).max(0);
        draw_sign(frame, &race.pictures.end_flag, (self.picture + 0x8000) >> 16, self.x);
        self.picture += ticks * 0x8000;
        if (self.picture + 0x8000) >> 16 >= PICTURES {
            self.picture = 0;
        }
        VIEW_WIDTH - WIDTH + self.x
    }
}
