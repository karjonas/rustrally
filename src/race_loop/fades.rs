//! How a race comes and goes, step by step. The pictures are in drawing/fades.rs.

use super::Scene;
use crate::drawing::fades::*;
use crate::drawing::frame::{VIEW_HEIGHT, WINDOW_SIZE};
use crate::drawing::modern::ModernPicture;
use crate::drawing::status_bar::BAR_WIDTH;
use crate::race::sounds::FULL_VOLUME;

fn next_tilt_step(step: f32, ticks: i32) -> f32 {
    (0..=ticks).fold(step, |step, _| step * 1.02) // it grows by 2% per tick
}

impl Scene<'_> {
    fn show_palette(&mut self, palette: &Palette) {
        self.computer.window.set_palette(palette);
    }

    /// The menu gets dark, with the music.
    pub(super) fn fade_out_menus(&mut self) {
        const STEPS: i32 = 40;
        let palette = self.computer.window.palette();
        self.memory.shown_palette = palette;
        for step in (0..=STEPS).rev() {
            self.show_palette(&darkened(&palette, step as f64 * 0.025));
            self.wait_for_step();
            self.computer.set_volume(FULL_VOLUME * step / STEPS);
        }
    }

    fn wait(&mut self, steps: i32) {
        (0..steps).for_each(|_| self.wait_for_step());
    }

    /// How many steps passed since the last call, and starts again.
    fn take_pending_ticks(&mut self) -> i32 {
        std::mem::take(&mut self.memory.progress.pending_ticks)
    }

    /// What was counted during a fade or a message does not matter for the race.
    pub(super) fn restart_ticks(&mut self) {
        let progress = &mut self.memory.progress;
        progress.pending_ticks = 0;
        progress.ticks_to_simulate = 0;
        progress.race_tick = 0;
        progress.previous_race_tick = 0;
    }

    /// Of the original and of the modern picture.
    fn tilted_track(&self, is_upside_down: bool) -> (TiltedTrack, Option<(TiltedTrack, i32)>) {
        let modern = self.drawing.modern.as_ref().map(|modern| {
            let frame = modern.flat();
            (TiltedTrack::new(&frame, is_upside_down), frame.width())
        });
        (TiltedTrack::new(&self.drawing.frame, is_upside_down), modern)
    }

    fn show_track(&mut self, (track, modern): &(TiltedTrack, Option<(TiltedTrack, i32)>), angle: f32) {
        track.draw(self.computer.window.points_of_race(), angle);
        self.computer.window.modern = modern.as_ref().map(|(track, width)| {
            let mut points = vec![0; (width * VIEW_HEIGHT) as usize];
            track.draw(&mut points, angle);
            ModernPicture::plain(points, *width)
        });
    }

    /// The track swings up in grey with only the car of the player in colour, the car flashes and then
    /// the other colours come in.
    pub(super) fn show_race_coming(&mut self) {
        let (palette, player) = (self.palette, self.setup.player);
        let greys = greys(&palette);
        let (mut angle, mut step) = (1.0_f32, 0.9_f32);
        self.computer.window.points_of_race().fill(0);
        let track = self.tilted_track(false);
        self.take_pending_ticks();
        let mut shown = loop {
            let shown = grey_track(&palette, &greys, player, angle);
            self.show_palette(&shown);
            self.computer.set_volume(FULL_VOLUME / 90 * angle as i32);
            self.show_track(&track, angle);
            if angle == 90.0 {
                break shown;
            }
            step = next_tilt_step(step, self.take_pending_ticks());
            angle = (angle + step).min(90.0);
            self.wait_for_step();
        };
        self.show_modern_picture();
        self.wait(20);

        // Quickly up and slowly down.
        for brightness in (0..=256).step_by(50).chain((0..=256).rev().step_by(10)).chain([0]) {
            flash_car(&mut shown, &palette, player, brightness);
            self.show_palette(&shown);
            self.wait_for_step();
        }
        self.wait(50);
        // The original stops at 248 of 256; the last step here leaves the exact palette.
        for weight in (0..=256).step_by(8) {
            mix_colours(&mut shown, &palette, &greys, player, weight);
            self.show_palette(&shown);
            self.wait_for_step();
        }
        self.restart_ticks();
    }

    fn tilt_race_away(&mut self) {
        let palette = self.palette;
        let (mut angle, mut step) = (90.0_f32, 0.9_f32);
        let track = self.tilted_track(true);
        loop {
            self.show_palette(&darkened(&palette, angle as f64 / 90.0));
            self.computer.set_volume(FULL_VOLUME / 90 * angle as i32);
            self.show_track(&track, angle);
            if angle == 1.0 {
                return;
            }
            step = next_tilt_step(step, self.take_pending_ticks());
            angle = (angle - step).max(1.0);
            self.wait_for_step();
        }
    }

    /// Without the status bar the picture swings down around its top left corner.
    fn swing_race_away(&mut self) {
        let palette = self.palette;
        let mut picture = vec![0; WINDOW_SIZE];
        self.drawing.frame.copy_to(&mut picture);
        let modern = self.drawing.modern.as_ref().map(|modern| {
            let frame = modern.flat();
            let mut picture = vec![0; (frame.width() * VIEW_HEIGHT) as usize];
            frame.copy_to(&mut picture);
            (picture, frame.width())
        });
        let mut way = 8.0_f32;
        while way < 150.0 {
            self.memory.progress.pending_ticks = 0;
            self.memory.progress.ticks_to_simulate = 0;
            self.wait_for_step();
            let left = 150.0 - way as f64;
            self.show_palette(&darkened(&palette, left / 150.0));
            self.computer.set_volume(FULL_VOLUME / 150 * left as i32);
            let angle = (599 - (way as i32 - 8)) as f64 * 0.01046666666666667;
            draw_turned_picture(self.computer.window.points_of_race(), &picture, angle);
            self.computer.window.modern = modern.as_ref().map(|(picture, width)| {
                let mut points = vec![0; picture.len()];
                draw_turned_picture(&mut points, picture, angle);
                ModernPicture::plain(points, *width)
            });
            way = (0..=self.memory.progress.pending_ticks).fold(way, |way, _| way * 1.04);
        }
    }

    /// The picture falls away and gets darker, and the sound fades out.
    pub(super) fn show_race_going(&mut self) {
        self.take_pending_ticks();
        if self.drawing.view.left == BAR_WIDTH {
            self.tilt_race_away();
        } else {
            self.swing_race_away();
        }
        self.restart_ticks();
    }
}
