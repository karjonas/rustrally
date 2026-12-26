//! The settings: volumes, keys and the controls of the gamepad.

use super::key_names::name_of_key;
use super::lists::{ListId, settings_menu};
use super::screen::BOX_COLOUR;
use super::sounds::*;
use super::text::Font;
use super::{Menus, keys};
use crate::game::config::{BUTTONS, KEYS};
use crate::texts::{translate, translation_of};

struct Control {
    label: &'static str, // as wide as the original, \u{FA} is the dot that fills the line
    prompt: &'static str,
    gamepad_prompt: &'static str,
}

/// In the order of the configuration. The horn has no control of the gamepad.
const CONTROLS: [Control; KEYS] = [
    Control {
        label: "Accelerate    ",
        prompt: "Press a key for accelerate...",
        gamepad_prompt: "Move gamepad for accelerate...",
    },
    Control { label: "Brake        ", prompt: "Press a key for brake...", gamepad_prompt: "Move gamepad for brake..." },
    Control {
        label: "Steer Left    \u{FA}\u{FA}",
        prompt: "Press a key for left steer...",
        gamepad_prompt: "Move gamepad for left steer...",
    },
    Control {
        label: "Steer Right   \u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}",
        prompt: "Press a key for right steer...",
        gamepad_prompt: "Move gamepad for right steer...",
    },
    Control {
        label: "Turbo Boost  \u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}",
        prompt: "Press a key for turbo boost...",
        gamepad_prompt: "Move gamepad for turbo boost...",
    },
    Control {
        label: "Machine Gun  \u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}",
        prompt: "Press a key for machine gun...",
        gamepad_prompt: "Move gamepad  for machine gun...",
    },
    Control {
        label: "Drop Mine    \u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}",
        prompt: "Press a key for drop mine...",
        gamepad_prompt: "Move gamepad for drop mine...",
    },
    Control {
        label: "Horn        \u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}\u{FA}",
        prompt: "Press a key for horn...",
        gamepad_prompt: "",
    },
];

// The controls of the gamepad, as in the configuration
const NO_CONTROL: i32 = 0;
const NAMES_OF_BUTTONS: [&str; 9] = ["-", "left", "right", "up", "down", "button 1", "button 2", "button 3", "button 4"];

fn name_of_button(button: i32) -> &'static str {
    usize::try_from(button).ok().and_then(|button| NAMES_OF_BUTTONS.get(button)).unwrap_or(&"")
}

/// On the help screen of the race, where they end at the right.
pub fn button_in_race(button: i32) -> String {
    match name_of_button(button) {
        "" => String::new(),
        "-" => ".........NONE".into(),
        name => format!("{name:.>13}").to_ascii_uppercase(),
    }
}

pub fn key_in_race(key: i32) -> String {
    name_of_key(key).map_or(String::new(), |name| format!("{name:.>13}").to_ascii_uppercase())
}

const VOLUME_STEPS: i32 = 128;
const VOLUME_OF_STEP: i32 = 512;

impl Menus {
    /// `None` for the option that leaves the menu.
    pub(super) fn text_of_control(&self, list: ListId, number: usize, name: &'static str) -> Option<String> {
        let value = if list == ListId::Keyboard {
            name_of_key(*self.config.keys.get(number)?).unwrap_or("UNAVAILABLE")
        } else {
            name_of_button(*self.config.buttons.get(number)?)
        };
        Some(match translation_of(name) {
            Some(translated) => format!("{translated}  {value}"),
            None => format!("{}{value}", CONTROLS[number].label),
        })
    }

    //--- Volumes ------------------------------------------------------------

    fn draw_volume(&mut self, step: i32) {
        const X: i32 = 314;
        const Y: i32 = 250;
        let screen = &mut self.screen;
        screen.fill(220, 246, 275, 30, BOX_COLOUR);
        screen.draw(self.pictures.volume_slider.at(0), X, Y);
        screen.draw(self.pictures.volume_knob.at(0), X + 15 + step, Y);
        self.show_area(X + 13 + step, Y, 14, 24);
        self.screen.write_left_of(Font::BigSelected, &format!("{}%", step * 100 / VOLUME_STEPS), 309, 245);
        self.show_area(224, 245, 120, 32);
    }

    /// Of the effects or of the music. The configuration has it once it is chosen.
    fn adjust_volume(&mut self, is_of_effects: bool) {
        let volume = if is_of_effects { self.config.effects_volume } else { self.config.music_volume };
        let mut step = volume / VOLUME_OF_STEP;
        self.draw_lower_list(ListId::Settings);
        self.screen.draw_box(214, 218, 330, 70);
        let title = if is_of_effects { "Adjust effect volume:" } else { "Adjust music volume:" };
        self.screen.write(Font::SmallBright, title, 224, 226);
        self.screen.draw(self.pictures.volume_slider.at(0), 314, 250);
        self.show_screen();
        loop {
            let key = self.read_key();
            match key {
                keys::LEFT if step > 0 => step -= 2,
                keys::RIGHT if step < VOLUME_STEPS => step += 2,
                _ => (),
            }
            self.draw_volume(step);
            if is_of_effects {
                self.computer.set_effects_volume(step * VOLUME_OF_STEP);
            } else {
                self.computer.set_song_volume(step * VOLUME_OF_STEP);
            }
            self.next_frame();
            if matches!(key, keys::ENTER | keys::ESCAPE) {
                break;
            }
        }
        let volume = if is_of_effects { &mut self.config.effects_volume } else { &mut self.config.music_volume };
        *volume = step * VOLUME_OF_STEP;
        self.play_click(CLICK_1);
    }

    //--- Choosing keys and controls -----------------------------------------

    fn draw_menus_below_settings(&mut self) {
        self.draw_lower_list(ListId::Main);
        self.draw_lower_list(ListId::Settings);
    }

    /// A control of the gamepad may be left out, but nothing may be used twice. The game keeps some
    /// keys for itself.
    fn are_controls_valid(&self, list: ListId) -> bool {
        let is_unique = |values: &[i32], number: usize| !values[..number].contains(&values[number]);
        if list == ListId::Gamepad {
            let buttons = &self.config.buttons;
            return (0..BUTTONS).all(|number| buttons[number] == NO_CONTROL || is_unique(buttons, number));
        }
        let is_reserved =
            |key: i32| matches!(key as usize, keys::P | keys::TAB | keys::F1..=keys::F10 | keys::F11 | keys::F12 | keys::ESCAPE);
        (0..KEYS).all(|number| !is_reserved(self.config.keys[number]) && is_unique(&self.config.keys, number))
    }

    fn show_invalid_controls(&mut self, title: &str) {
        let before = self.screen.clone();
        self.screen.draw_box(26, 194, 595, 86);
        self.screen.write_centred(Font::BigSelected, title, 322, 203);
        self.screen.write(Font::BigSelected, "Press any key to re-enter.", 95, 235);
        self.show_screen();
        self.play_click(WRONG);
        self.wait_for_any_key();
        self.screen = before;
        self.show_screen();
    }

    fn read_new_key(&mut self, number: usize) {
        const NOT_A_KEY: i32 = 170;
        loop {
            let key = self.last_key() as i32;
            self.config.keys[number] = key;
            self.wait_for_step();
            if key != 0 && key != NOT_A_KEY {
                return;
            }
        }
    }

    /// Enter and escape leave the control without anything.
    fn read_new_button(&mut self) -> i32 {
        const FRAMES_BEFORE_GAMEPAD: i32 = 15;
        self.computer.set_gamepad(self.config.uses_gamepad, false);
        let mut frame = 0;
        let button = loop {
            self.next_frame();
            let mut pressed = None;
            if self.config.uses_gamepad > 0 {
                self.read_gamepad();
                if frame > FRAMES_BEFORE_GAMEPAD {
                    pressed = (1..NAMES_OF_BUTTONS.len()).rev().find(|button| self.computer.is_button_down(*button));
                }
            }
            if matches!(self.read_key(), keys::ENTER | keys::ESCAPE) {
                pressed = Some(NO_CONTROL as usize);
            }
            if let Some(button) = pressed {
                break button;
            }
            frame += 1;
        };
        self.computer.set_gamepad(self.config.uses_gamepad, true);
        button as i32
    }

    fn redefine_control(&mut self, list: ListId, number: usize) {
        let y = 121 + 28 * number as i32;
        let control = &CONTROLS[number];
        self.draw_menus_below_settings();
        self.draw_lower_list(list);
        self.screen.draw_box(295, y, 323, 48);
        let prompt = if list == ListId::Keyboard { control.prompt } else { control.gamepad_prompt };
        self.screen.write(Font::SmallBright, prompt, 305, y + 13);
        self.show_screen();
        if list == ListId::Keyboard {
            self.read_new_key(number);
        } else {
            self.config.buttons[number] = self.read_new_button();
        }
        self.forget_keys();
    }

    /// The menu is left only with valid controls.
    fn redefine_controls(&mut self, list: ListId) {
        let (count, title) = match list {
            ListId::Keyboard => (KEYS, "Invalid key configuration!"),
            _ => (BUTTONS, "Invalid gamepad configuration!"),
        };
        loop {
            self.screen.clear_lines(105, 262);
            self.draw_menus_below_settings();
            self.draw_list(list);
            self.show_screen();
            let option = self.choose_option(list);
            if let Some(number) = option.filter(|number| *number < count) {
                self.redefine_control(list, number);
            } else if !self.are_controls_valid(list) {
                self.show_invalid_controls(title);
            } else {
                if option.is_some() {
                    self.list(list).select_first();
                }
                return;
            }
        }
    }

    //--- The gamepad --------------------------------------------------------

    pub(super) fn read_gamepad(&mut self) {
        self.computer.read_gamepad();
        self.config.uses_gamepad = self.computer.gamepad_use();
    }

    fn switch_gamepad(&mut self) {
        self.config.uses_gamepad = (self.config.uses_gamepad == 0) as i32;
        self.computer.set_gamepad(self.config.uses_gamepad, true);
        if self.config.uses_gamepad == 0 {
            return;
        }
        self.read_gamepad(); // switches it off again if there is none
        if self.config.uses_gamepad == 0 {
            self.show_gamepad_not_found();
        }
    }

    fn show_gamepad_not_found(&mut self) {
        self.play_click(WRONG);
        self.screen.clear_lines(105, 262);
        self.draw_menus_below_settings();
        self.screen.draw_box(28, 198, 595, 86);
        self.screen.write(Font::BigSelected, "Gamepad not detected!", 140, 208);
        self.screen.write(Font::BigSelected, translate("Press any key to continue."), 97, 240);
        self.show_screen();
        self.wait_for_any_key();
    }

    //--- The menu -----------------------------------------------------------

    pub(super) fn show_settings(&mut self) {
        loop {
            self.screen.clear_lines(84, 283);
            self.draw_lower_list(ListId::Main);
            self.draw_list(ListId::Settings);
            self.show_screen();
            match self.choose_option(ListId::Settings) {
                Some(settings_menu::MUSIC) => self.adjust_volume(false),
                Some(settings_menu::EFFECTS) => self.adjust_volume(true),
                Some(settings_menu::KEYBOARD) => self.redefine_controls(ListId::Keyboard),
                Some(settings_menu::GAMEPAD) => self.redefine_controls(ListId::Gamepad),
                Some(settings_menu::USE_GAMEPAD) => self.switch_gamepad(),
                Some(_) => {
                    self.list(ListId::Settings).select_first();
                    break;
                }
                None => break,
            }
        }
        self.save_configuration();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_the_race_end_at_the_right() {
        assert_eq!(
            (key_in_race(1), key_in_race(27), key_in_race(0)),
            ("..........ESC".into(), "RIGHT BRACKET".into(), "".into())
        );
        assert_eq!(
            (button_in_race(0), button_in_race(8), button_in_race(9)),
            (".........NONE".into(), ".....BUTTON 4".into(), "".into())
        );
    }
}
