//! The intro, and the animations for a player who has passed all or beaten the Adversary.

use crate::computer::{Computer, Mode};
use crate::diagnostics::log;
use crate::drawing::frame::{VIEW_WIDTH, WINDOW_SIZE};
use crate::files::Files;
use crate::haf::{Animation, PICTURE_SIZE, Picture};
use crate::race::sounds::{FULL_VOLUME, Sound};
use crate::texts::is_switched_on;
use std::io::Cursor;

const CHANNELS: i32 = 6;
const PITCH: i32 = 0x10000;
const PICTURE_TOP: usize = 40;
const FRAME_COLOURS: usize = 16; // the first ones stay for the frame around the pictures

fn show_colours(computer: &mut Computer, first: usize, colours: &[u8]) {
    for (number, colour) in (first..).zip(colours.as_chunks().0) {
        computer.set_colour(number, *colour);
    }
}

fn draw_frame_around(computer: &mut Computer) {
    const PALETTE_SIZE: usize = 768;
    let unpacked = computer.picture("MENU.BPA", "FRAMES.BPK", PALETTE_SIZE + WINDOW_SIZE);
    let (palette, picture) = unpacked.split_at(PALETTE_SIZE);
    computer.window.points_of_race().copy_from_slice(picture);
    show_colours(computer, 0, &palette[..3 * FRAME_COLOURS]);
}

fn play_pictures(computer: &mut Computer, file: Vec<u8>) -> std::io::Result<()> {
    let mut animation = Animation::new(Cursor::new(file))?;
    let mut picture = Picture::default();
    let mut channels = (1..=CHANNELS).cycle();
    for number in 0..animation.ticks.len() {
        if computer.last_key() != 0 {
            break;
        }
        let end = computer.clock() + animation.ticks[number] as i32;
        animation.read_picture(&mut picture)?;
        computer.wait_until(end);
        show_colours(computer, FRAME_COLOURS, &picture.palette[3 * FRAME_COLOURS..]);
        let start = VIEW_WIDTH as usize * PICTURE_TOP;
        computer.window.points_of_race()[start..][..PICTURE_SIZE].copy_from_slice(&picture.points);
        let sound = animation.sounds[number] as i32;
        if sound != 0 {
            let channel = channels.next().unwrap_or(1);
            computer.play(Sound::Play { channel, number: sound, volume: FULL_VOLUME, pitch: PITCH });
        }
    }
    Ok(())
}

/// Until it ends or a key is pressed. The data of some versions comes without them: then this does
/// nothing and returns `false`.
pub fn play_animation(computer: &mut Computer, name: &str, effects: &str) -> bool {
    let Some(file) = computer.system.load_file(name).filter(|file| !file.is_empty()) else { return false };
    if is_switched_on("FEATURE_SKIP_VIDEO") {
        return true;
    }
    computer.load_sounds("tr0-mus.cmf", effects);
    computer.show_mode(Mode::Race);
    computer.restart_clock();
    computer.play_song();
    computer.window.set_palette(&[0; _]);
    draw_frame_around(computer);
    if let Err(error) = play_pictures(computer, file) {
        log(&format!("ERROR {name}: {error}"));
    }
    computer.window.set_palette(&[0; _]);
    for channel in 1..=CHANNELS {
        computer.play(Sound::Stop { channel });
    }
    true
}

pub fn show_intro(computer: &mut Computer) {
    if play_animation(computer, "SANIM.haf", "sanim-e.cmf") {
        computer.stop_song();
        computer.free_sounds();
    }
}
