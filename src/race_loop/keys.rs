//! What the player presses during a race.

use crate::computer::{Computer, Keyboard, keys};
use crate::game::config::*;
use crate::race::car::Keys;

fn read_keyboard(config: &Configuration, keyboard: &mut Keyboard) -> i32 {
    let is_down = |action: usize| keyboard.is_down(config.keys[action] as usize);
    // The arrows of the numbers count like the grey ones.
    let is_down_or =
        |action: usize, grey: usize, key: usize| is_down(action) || config.keys[action] as usize == grey && keyboard.is_down(key);
    let mut pressed = 0;
    let mut add = |bits: i32, is_pressed: bool| pressed |= if is_pressed { bits } else { 0 };
    add(Keys::ACCELERATE, is_down(ACCELERATE) || keyboard.is_down(keys::UP) || keyboard.is_down(keys::GREY_UP));
    add(Keys::BRAKE, is_down(BRAKE) || keyboard.is_down(keys::DOWN) || keyboard.is_down(keys::GREY_DOWN));
    add(Keys::LEFT, is_down_or(LEFT, keys::GREY_LEFT, keys::LEFT));
    add(Keys::RIGHT, is_down_or(RIGHT, keys::GREY_RIGHT, keys::RIGHT));
    add(Keys::TURBO, is_down(TURBO));
    add(Keys::GUN, is_down(GUN));
    if keyboard.was_pressed(config.keys[MINE] as usize) {
        pressed = pressed & !Keys::BRAKE | Keys::MINE; // both together are the horn
    }
    if keyboard.is_down(config.keys[HORN] as usize) {
        pressed |= Keys::HORN;
    }
    pressed
}

fn read_gamepad(config: &Configuration, computer: &mut Computer) -> i32 {
    const BITS: [i32; BUTTONS] = [Keys::ACCELERATE, Keys::BRAKE, Keys::LEFT, Keys::RIGHT, Keys::TURBO, Keys::GUN, Keys::MINE];
    computer.read_gamepad();
    let pressed = config.buttons.into_iter().zip(BITS).filter(|(button, _)| computer.is_button_down(*button as usize));
    pressed.fold(0, |pressed, (_, bits)| pressed | bits)
}

pub fn pressed_keys(config: &Configuration, computer: &mut Computer) -> Keys {
    let mut pressed = read_keyboard(config, &mut computer.keyboard);
    if computer.gamepad_use() > 0 {
        pressed |= read_gamepad(config, computer);
    }
    Keys(pressed)
}
