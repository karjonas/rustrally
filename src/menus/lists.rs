//! The menus with a list of options. They lie over each other: the last one is the active one.

use super::screen::BOX_COLOUR;
use super::sounds::*;
use super::text::Font;
use super::{Menus, keys};
use crate::game::savegame::SLOTS;
use crate::texts::translate;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ListId {
    Main,
    Game,
    Settings,
    Savegames,
    Keyboard,
    Gamepad,
}

/// The options of the main menu
pub mod main_menu {
    pub const RACING: usize = 0;
    pub const MULTIPLAYER: usize = 1;
    pub const SETTINGS: usize = 2;
    pub const HALL_OF_FAME: usize = 3;
    pub const CREDITS: usize = 4;
}

pub mod game_menu {
    pub const START: usize = 0;
    pub const END: usize = 1;
    pub const STATISTICS: usize = 2;
    pub const LOAD: usize = 3;
    pub const SAVE: usize = 4;
}

pub mod settings_menu {
    pub const MUSIC: usize = 0;
    pub const EFFECTS: usize = 1;
    pub const KEYBOARD: usize = 2;
    pub const GAMEPAD: usize = 3;
    pub const USE_GAMEPAD: usize = 4;
}

const OPTION_HEIGHT: i32 = 28;
const CURSOR_X: i32 = 9; // from the corner of the menu
const CURSOR_Y: i32 = 11;

pub struct List {
    area: (i32, i32, i32, i32), // x, y, width and height
    texts: &'static [&'static str],
    inactive: Vec<usize>,
    selected: usize,
}

impl List {
    const fn new(area: (i32, i32, i32, i32), texts: &'static [&'static str], inactive: Vec<usize>) -> List {
        List { area, texts, inactive, selected: 0 }
    }

    fn y_of(&self, option: usize) -> i32 {
        self.area.1 + OPTION_HEIGHT * option as i32
    }

    fn is_active(&self, option: usize) -> bool {
        !self.inactive.contains(&option)
    }

    /// The next active option in one direction, around the end.
    fn neighbour(&self, step: usize) -> usize {
        let mut option = self.selected;
        loop {
            option = (option + step) % self.texts.len();
            if self.is_active(option) {
                return option;
            }
        }
    }

    pub fn select_first(&mut self) {
        self.selected = (0..self.texts.len()).find(|option| self.is_active(*option)).unwrap_or(0);
    }
}

pub fn all_lists() -> [List; 6] {
    const CONTROLS: &[&str] =
        &["Accelerate", "Brake", "Steer Left", "Steer Right", "Turbo Boost", "Machine Gun", "Drop Mine", "Horn", "Previous Menu"];
    const BUTTONS: &[&str] =
        &["Accelerate", "Brake", "Steer Left", "Steer Right", "Turbo Boost", "Machine Gun", "Drop Mine", "Previous Menu"];
    const SAVEGAMES: [&str; SLOTS] =
        ["Empty Slot", "Empty Slot", "Empty Slot", "Empty Slot", "Empty Slot", "Empty Slot", "Empty Slot", "Quicksave Slot"];
    [
        List::new(
            (145, 124, 349, 192),
            &["Start Racing", "Multiplayer Race", "Configure", "See Hall Of Fame", "Credits", "Exit To OS"],
            vec![main_menu::MULTIPLAYER],
        ),
        List::new(
            (109, 171, 421, 192),
            &["Start A New Game", "End Current Game", "See Current Statistics", "Load Game", "Save Game", "Previous Menu"],
            NEEDS_A_GAME.into(),
        ),
        List::new(
            (95, 146, 485, 192),
            &[
                "Music Volume",
                "Effect Volume",
                "Define Keyboard",
                "Define Gamepad/Joystick",
                "Gamepad/Joystick Disabled",
                "Previous Menu",
            ],
            vec![],
        ),
        List::new((231, 114, 383, 250), &SAVEGAMES, vec![]),
        List::new((50, 93, 532, 278), CONTROLS, vec![]),
        List::new((50, 113, 532, 250), BUTTONS, vec![]),
    ]
}

/// Of the menu of the game.
const NEEDS_A_GAME: [usize; 3] = [game_menu::END, game_menu::STATISTICS, game_menu::SAVE];

impl Menus {
    pub(super) fn list(&mut self, id: ListId) -> &mut List {
        &mut self.lists[id as usize]
    }

    /// While a game runs, the first options go on with it, and it can be ended, seen and saved.
    pub(super) fn set_game_running(&mut self, is_running: bool) {
        self.is_game_running = is_running;
        let list = self.list(ListId::Game);
        list.inactive = if is_running { vec![] } else { NEEDS_A_GAME.into() };
        if !is_running {
            list.selected = game_menu::START;
        }
    }

    fn text_of(&mut self, id: ListId, option: usize) -> String {
        let text = match (id, option) {
            (ListId::Main, main_menu::RACING) if self.is_game_running => "Continue Racing",
            (ListId::Game, game_menu::START) if self.is_game_running => "Enter The Shop",
            (ListId::Settings, settings_menu::USE_GAMEPAD) if self.config.uses_gamepad != 0 => "Gamepad/Joystick Enabled",
            _ => self.list(id).texts[option],
        };
        match id {
            ListId::Savegames => {
                if let Some(saved) = self.read_savegame(option) {
                    return saved.name;
                }
            }
            ListId::Keyboard | ListId::Gamepad => {
                if let Some(text) = self.text_of_control(id, option, text) {
                    return text;
                }
            }
            _ => (),
        }
        translate(text).into()
    }

    //--- Drawing ------------------------------------------------------------

    fn draw_option(&mut self, id: ListId, option: usize, font: Font) {
        let text = self.text_of(id, option);
        let list = &self.lists[id as usize];
        self.screen.write(font, &text, list.area.0 + 32, list.y_of(option) + 5);
    }

    fn draw_cursor_of(&mut self, id: ListId) {
        let list = &self.lists[id as usize];
        self.draw_cursor(list.area.0 + CURSOR_X, list.y_of(list.selected) + CURSOR_Y);
    }

    pub(super) fn turn_cursor_of(&mut self, id: ListId) {
        let list = &self.lists[id as usize];
        self.turn_cursor(list.area.0 + CURSOR_X, list.y_of(list.selected) + CURSOR_Y);
    }

    pub(super) fn draw_list(&mut self, id: ListId) {
        let (x, y, width, height) = self.list(id).area;
        self.screen.draw_box(x, y, width, height);
        for option in 0..self.list(id).texts.len() {
            let font = if option == self.list(id).selected {
                self.draw_cursor_of(id);
                Font::BigSelected
            } else if self.list(id).is_active(option) {
                Font::Big
            } else {
                Font::BigInactive
            };
            self.draw_option(id, option, font);
        }
    }

    /// Below another one.
    pub(super) fn draw_lower_list(&mut self, id: ListId) {
        let (x, y, width, height) = self.list(id).area;
        self.screen.draw_inactive_box(x, y, width, height);
        for option in 0..self.list(id).texts.len() {
            self.draw_option(id, option, Font::BigInactive);
        }
    }

    /// `top` is where the lines begin that are drawn again, which depends on the direction.
    fn change_selection(&mut self, id: ListId, option: usize, top: i32) {
        let before = std::mem::replace(&mut self.list(id).selected, option);
        for (option, font) in [(before, Font::Big), (option, Font::BigSelected)] {
            let list = &self.lists[id as usize];
            let ((x, _, width, _), y) = (list.area, list.y_of(option));
            self.screen.fill(x + CURSOR_X, y + top + 4, width - 20, 22, BOX_COLOUR);
            self.draw_option(id, option, font);
        }
        self.draw_cursor_of(id);
        for option in [before, option] {
            let list = &self.lists[id as usize];
            let ((x, _, width, _), y) = (list.area, list.y_of(option));
            self.show_area(x + 7, y + top, width - 10, 32);
        }
    }

    //--- Choosing -----------------------------------------------------------

    /// `None` if it was left with escape. From the main menu escape goes to the exit.
    pub(super) fn choose_option(&mut self, id: ListId) -> Option<usize> {
        loop {
            self.wait_frames(2);
            self.turn_cursor_of(id);
            let last = self.list(id).texts.len() - 1;
            match self.read_key() {
                keys::ESCAPE if id != ListId::Main => {
                    self.play_click(CLICK_1);
                    return None;
                }
                keys::ESCAPE if self.list(id).selected != last => {
                    self.change_selection(id, last, 6);
                    self.play_click(CLICK_2);
                }
                keys::ENTER | keys::SPACE | keys::F7 => {
                    self.play_click(CLICK_4);
                    return Some(self.list(id).selected);
                }
                keys::UP => {
                    let option = self.list(id).neighbour(last); // one back
                    self.change_selection(id, option, 6);
                    self.play_click(CLICK_2);
                }
                keys::DOWN => {
                    let option = self.list(id).neighbour(1);
                    self.change_selection(id, option, 5);
                    self.play_click(CLICK_2);
                }
                _ => (),
            }
        }
    }

    //--- Yes or no ----------------------------------------------------------

    fn draw_answers(&mut self, x: i32, y: i32, is_yes: bool) {
        for (is_selected, text, x) in [(is_yes, "yes", x + 30), (!is_yes, "no", x + 200)] {
            self.screen.write(if is_selected { Font::BigSelected } else { Font::Big }, translate(text), x, y - 7);
        }
    }

    /// In a box that is already there. `draw_more` is called at every frame. `None` if it was left
    /// with escape, which is not always possible.
    pub(super) fn choose_yes_or_no(
        &mut self,
        (x, y): (i32, i32),
        can_leave: bool,
        mut is_yes: bool,
        draw_more: fn(&mut Menus),
    ) -> Option<bool> {
        self.draw_answers(x, y, is_yes);
        self.show_screen();
        loop {
            self.wait_frames(2);
            draw_more(self);
            self.turn_cursor(x + if is_yes { 7 } else { 177 }, y);
            self.show_area(x + 2, y, 240, 28);
            let answer = match self.read_key() {
                keys::LEFT | keys::Y => true,
                keys::RIGHT | keys::N => false,
                keys::ENTER => return Some(is_yes),
                keys::ESCAPE if can_leave => return None,
                _ => continue,
            };
            if answer != is_yes {
                self.play_click(CLICK_2);
            }
            is_yes = answer;
            self.screen.fill(x + 2, y, 240, 25, BOX_COLOUR);
            self.draw_answers(x, y, is_yes);
        }
    }

    pub(super) fn ask_yes_or_no(&mut self, place: (i32, i32), can_leave: bool, is_yes: bool) -> Option<bool> {
        let answer = self.choose_yes_or_no(place, can_leave, is_yes, |_| ());
        self.play_click(CLICK_4);
        answer
    }
}
