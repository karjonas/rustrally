//! Loading and saving games.

use super::Menus;
use super::lists::ListId;
use super::sounds::WRONG;
use super::text::Font;
use crate::computer::keys;
use crate::game::savegame::{NAME_LENGTH, QUICK_SLOT, Savegame, file_of_slot};

pub enum QuickSave {
    Saved,
    Loaded,
    NotFound,
}

impl Menus {
    pub(super) fn read_savegame(&mut self, slot: usize) -> Option<Savegame> {
        Savegame::read(&self.computer.system.load_file(&file_of_slot(slot))?)
    }

    fn save_game(&mut self, slot: usize, name: &str) {
        const HIDING_KEYS: i32 = 255;
        let key = (self.computer.random.next_15_bits() % HIDING_KEYS) as u8;
        let file = self.game.save(name, self.config.difficulty, key);
        self.computer.system.save_file(&file_of_slot(slot), &file);
    }

    /// Returns `false` if there is none.
    fn restore_game(&mut self, slot: usize) -> bool {
        let Some(saved) = self.read_savegame(slot) else { return false };
        self.config.difficulty = saved.difficulty;
        self.game.restore(&saved);
        true
    }

    fn forget_last_race(&mut self) {
        self.game.explains.race = false;
        self.game.had_more_points = false;
    }

    //--- The menus ----------------------------------------------------------

    fn draw_menus_below(&mut self) {
        self.draw_lower_list(ListId::Main);
        self.draw_lower_list(ListId::Game);
    }

    fn choose_savegame(&mut self) -> Option<usize> {
        self.screen.clear_lines(105, 262);
        self.draw_menus_below();
        self.draw_list(ListId::Savegames);
        self.show_screen();
        self.choose_option(ListId::Savegames)
    }

    /// Returns whether the player has loaded one.
    pub(super) fn load_game(&mut self) -> bool {
        loop {
            let Some(slot) = self.choose_savegame() else { return false };
            if self.restore_game(slot) {
                break;
            }
            self.play_click(WRONG);
        }
        self.set_game_running(true);
        self.game.explains.set_all(false);
        self.forget_last_race();
        self.show_notice("Game Loaded.");
        true
    }

    fn ask_for_name(&mut self, slot: usize) -> Option<String> {
        const WIDTH: i32 = 320;
        let old_name = self.read_savegame(slot).map_or(String::new(), |saved| saved.name);
        self.draw_lower_list(ListId::Savegames);
        self.screen.draw_box(120, 275, 390, 70);
        self.screen.write(Font::SmallBright, "Enter the name of save game?", 130, 282);
        self.show_screen();
        self.enter_name(&old_name, NAME_LENGTH, WIDTH, 130, 298)
    }

    pub(super) fn ask_to_save_game(&mut self) {
        let (slot, name) = loop {
            let Some(slot) = self.choose_savegame() else { return };
            if let Some(name) = self.ask_for_name(slot) {
                break (slot, name);
            }
        };
        self.save_game(slot, &name);
        self.draw_menus_below();
        self.draw_lower_list(ListId::Savegames);
        self.show_notice("Game Saved.");
    }

    /// F2 saves and F3 loads at any time in the shop.
    pub(super) fn read_quick_save_keys(&mut self) -> Option<QuickSave> {
        let mut done = None;
        if self.computer.keyboard.is_down(keys::F2) {
            self.save_game(QUICK_SLOT, "Quicksave Slot");
            done = Some(QuickSave::Saved);
        }
        if self.computer.keyboard.is_down(keys::F3) {
            self.forget_last_race();
            done = Some(if self.restore_game(QUICK_SLOT) { QuickSave::Loaded } else { QuickSave::NotFound });
        }
        done
    }
}
