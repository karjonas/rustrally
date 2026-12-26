//! The shop. After a race it tells its news in popups, one after the other.

use super::Menus;
use super::counter::{Counter, LEAVE};
use super::frame::{Music, is_odd, rising};
use super::offers::{CARS, FIRST_PART, REPAIR};
use super::sounds::*;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::LAST_PLACE;
use crate::texts::is_switched_on;

pub struct Shop {
    place: usize,
    /// What the car was worth when the shop was opened from the menus. It decides later if all is lost.
    refund_at_start: i32,
    typed: [u8; 5], // the last keys, for the cheats
}

impl Default for Shop {
    fn default() -> Shop {
        Shop { place: LEAVE, refund_at_start: 0, typed: [b' '; 5] } // as in the original, where it is also the key D
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Welcome,
    Lapped,
    WinStreak,
    NoScratch,
    AllWrecked,
    Drugs,
    Hit,
    Loan,
    EndOfGame,
}

const EVENTS: [Event; 9] = [
    Event::Welcome,
    Event::Lapped,
    Event::WinStreak,
    Event::NoScratch,
    Event::AllWrecked,
    Event::Drugs,
    Event::Hit,
    Event::Loan,
    Event::EndOfGame,
];

const LITTLE_MONEY: i32 = 1000;
const NEARLY_WRECKED: i32 = 95;

//--- What has happened ------------------------------------------------------

impl Menus {
    fn has_little_money(&self) -> bool {
        self.game.player().money + self.shop.refund_at_start < LITTLE_MONEY
    }

    fn has_happened(&self, event: Event) -> bool {
        const WINNING_STREAK: i32 = 3;
        const RACES_OF_LOAN: i32 = 4;
        let player = self.game.player();
        let feats = &self.game.feats;
        match event {
            Event::Welcome => self.game.explains.welcome,
            Event::Lapped => feats.was_lapped,
            Event::WinStreak => feats.consecutive_wins == WINNING_STREAK,
            Event::NoScratch => feats.has_no_scratch,
            Event::AllWrecked => feats.has_wrecked_all,
            Event::Drugs => feats.drugs.is_some(),
            Event::Hit => feats.hit.is_some(),
            Event::Loan => player.loan_races == RACES_OF_LOAN,
            Event::EndOfGame => {
                self.has_little_money() && player.money < self.game.price_of_repair() && player.damage > NEARLY_WRECKED
            }
        }
    }

    fn first_event(&self) -> Option<Event> {
        EVENTS.into_iter().find(|event| self.has_happened(*event))
    }

    fn draw_event(&mut self, event: Event) {
        match event {
            Event::Welcome => self.draw_shop_welcome(),
            Event::Lapped => self.draw_lapped(),
            Event::WinStreak => self.draw_win_streak(),
            Event::NoScratch => self.draw_no_paint_job(),
            Event::AllWrecked => self.draw_all_cars_crashed(),
            Event::Drugs => {
                if let Some(job) = self.game.feats.drugs {
                    self.draw_result_of_drugs(job);
                }
            }
            Event::Hit => {
                if let Some(job) = self.game.feats.hit {
                    self.draw_result_of_hit(job);
                }
            }
            Event::Loan => self.draw_result_of_loan(),
            Event::EndOfGame => self.draw_end_of_game(),
        }
    }

    fn forget_event(&mut self, event: Event) {
        let feats = &mut self.game.feats;
        match event {
            Event::Welcome => self.game.explains.welcome = false,
            Event::Lapped => feats.was_lapped = false,
            Event::WinStreak => feats.consecutive_wins = 0,
            Event::NoScratch => feats.has_no_scratch = false,
            Event::AllWrecked => feats.has_wrecked_all = false,
            Event::Drugs => feats.drugs = None,
            Event::Hit => feats.hit = None,
            Event::Loan => self.game.forget_loan(),
            Event::EndOfGame => (),
        }
    }
}

//--- Drawing ----------------------------------------------------------------

impl Menus {
    pub(super) fn draw_shop(&mut self) {
        self.screen.draw(self.pictures.shop_title.at(0), 0, 92);
        self.draw_player_panel();
        // The frame of the way out shows beside the first popup only when the player was lapped or lost all.
        let is_hidden = |event: &Event| !matches!(event, Event::Lapped | Event::EndOfGame) && self.has_happened(*event);
        if !EVENTS.iter().any(is_hidden) {
            self.screen.draw_counter_frame(Counter::Shop, LEAVE);
        }
        (CARS..=LEAVE).for_each(|place| self.draw_offer(place));
        self.was_shop_open = true;
    }

    fn draw_shop_and_background(&mut self) {
        self.screen.clear_lines(96, 267);
        self.draw_shop();
    }

    fn wipe_to_shop(&mut self) {
        let before = self.screen.clone();
        self.draw_shop_and_background();
        self.wipe_menu(before, Music::Stays);
        self.show_screen();
    }

    fn fade_in_shop(&mut self, has_event: bool) {
        // The picture of the way out stands still while the player has little money or a bad car.
        let player = self.game.player();
        let is_well_off =
            !self.has_little_money() && player.money >= self.game.price_of_repair() && player.damage <= NEARLY_WRECKED;
        for brightness in rising() {
            self.wait_for_step();
            if self.restarts_shop_song {
                self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            }
            if is_odd(brightness) && has_event {
                self.turn_cursor_of_popup();
            } else if is_odd(brightness) && is_well_off {
                self.show_next_leave_picture();
            }
            self.show_colours_without_logo(brightness);
        }
    }
}

//--- Back from a race -------------------------------------------------------

impl Menus {
    /// The first popup is already seen. Returns whether the game is over.
    fn tell_events(&mut self, first: Option<Event>) -> bool {
        let (mut next, mut is_told_to_be_slow) = (first, false);
        while let Some(event) = next {
            self.wait_for_popup();
            self.forget_event(event);
            self.draw_player_panel();
            self.show_screen();
            if event == Event::EndOfGame {
                self.game.feats.place = 0;
                return true;
            }
            is_told_to_be_slow |= event == Event::Lapped;
            next = self.first_event();
            if let Some(event) = next {
                self.draw_event(event);
                self.show_screen();
            }
        }
        if self.game.feats.place == LAST_PLACE {
            if !is_told_to_be_slow {
                self.show_too_slow();
            }
            self.game.feats.place = 0;
        }
        false
    }

    /// Returns whether the game is over.
    fn come_back_to_shop(&mut self) -> bool {
        const BEST_RANKS: i32 = 7;
        self.opens_shop = false;
        self.screen.clear_all();
        self.draw_shop();
        let event = self.first_event();
        if let Some(event) = event {
            self.draw_event(event);
        }
        self.shop.place = LEAVE;
        self.draw_news();
        self.show_screen();
        if self.restarts_shop_song {
            self.computer.set_song_position(self.shop_song_position);
        }
        self.rebuild_colours();
        self.fade_in_shop(event.is_some());
        // The best drivers always get it drawn again: that shows the colours of the car at their full strength.
        let mut is_game_over = false;
        if event.is_some() || self.game.feats.place == LAST_PLACE || self.game.player().rank <= BEST_RANKS {
            is_game_over = self.tell_events(event);
            self.draw_shop_and_background();
            self.draw_news();
            self.screen.draw_counter_frame(Counter::Shop, LEAVE);
            self.show_screen();
        }
        self.restarts_shop_song = false;
        is_game_over
    }
}

//--- Keys -------------------------------------------------------------------

impl Menus {
    fn move_in_shop(&mut self, place: usize) {
        self.play_click(CLICK_3);
        self.draw_offer(place);
        self.screen.move_counter_frame(Counter::Shop, self.shop.place, place);
        self.shop.place = place;
        self.show_screen();
    }

    fn move_sideways_in_shop(&mut self, is_right: bool) {
        match (self.shop.place, is_right) {
            (CARS, _) => {
                self.play_click(CLICK_3);
                self.show_other_car(is_right);
            }
            (LEAVE, true) => (),
            (place, true) => self.move_in_shop(place + 1),
            (place, false) => self.move_in_shop(place - 1),
        }
    }

    fn leave_shop(&mut self) {
        if self.game.uses_weapons {
            self.visit_black_market();
            return;
        }
        self.play_click(ENGINE);
        if self.game.has_more_points_than_all() {
            self.challenge_adversary();
        } else {
            self.select_race();
        }
    }

    fn try_to_leave_shop(&mut self) {
        const REPAIR_FIRST: [&str; 6] = [
            "[Repair your car first.",
            "",
            "What'cha gonna do with that pile of",
            "junk, carry it around? Let me spell",
            "this out for you: R-E-P-A-I-R.",
            "",
        ];
        // The black market asks for it too.
        if !self.game.has_wreck() || self.game.uses_weapons {
            self.leave_shop();
            return;
        }
        self.screen.draw_counter_text(&REPAIR_FIRST);
        self.show_screen();
        self.refuse();
    }

    fn choose_in_shop(&mut self) {
        match self.shop.place {
            _ if is_switched_on("FEATURE_SKIP_SHOP_SCREEN") => self.leave_shop(),
            CARS => self.buy_car(),
            REPAIR => self.repair_car(),
            LEAVE => self.try_to_leave_shop(),
            place => self.buy_part(place),
        }
    }

    fn add_points_of_cheat(&mut self, points: i32) {
        self.game.player_mut().points += points;
        self.game.rank_drivers();
    }

    /// The words of the original that help when they are typed.
    fn read_cheats(&mut self, key: usize) {
        if key == 0 {
            return;
        }
        self.shop.typed.rotate_left(1);
        self.shop.typed[4] = key as u8;
        match self.shop.typed {
            [_, 32, 19, 30, 17] => self.game.player_mut().money += 1000, // draw
            [32, 19, 24, 24, 38] => {
                self.laugh_deeply();
                self.game.player_mut().money = 500_000; // drool
            }
            [32, 19, 23, 47, 18] => self.add_points_of_cheat(10), // drive
            [_, 32, 19, 24, 25] => self.add_points_of_cheat(-10), // drop
            _ => return,
        }
        self.draw_player_panel();
        self.show_screen();
    }

    /// Returns whether the player leaves the shop for the menus.
    fn next_frame_of_shop(&mut self) -> bool {
        self.wait_frames(2);
        let is_text_over = self.purchase_text.is_over();
        self.show_next_offer_picture(self.shop.place);
        if is_text_over && self.shop.place < REPAIR {
            self.draw_offer(self.shop.place);
            self.show_screen();
        }
        let key = self.read_key();
        self.read_cheats(key);
        match key {
            keys::UP if self.shop.place == FIRST_PART => self.move_in_shop(CARS),
            keys::DOWN if self.shop.place == CARS => self.move_in_shop(FIRST_PART),
            keys::LEFT => self.move_sideways_in_shop(false),
            keys::RIGHT => self.move_sideways_in_shop(true),
            keys::ENTER => self.choose_in_shop(),
            _ => (),
        }
        self.finish_quick_save(Counter::Shop, self.shop.place);
        key == keys::ESCAPE
    }

    /// For tests: RUSTRALLY_FORCE_ENDING=1 shows the end of the game once, as if the adversary had lost.
    fn force_ending(&mut self) {
        let is_wanted = self.computer.system.variable("RUSTRALLY_FORCE_ENDING").is_some_and(|value| value.starts_with('1'));
        if self.is_ending_forced || !is_wanted {
            return;
        }
        self.is_ending_forced = true;
        log(&format!("test: forced end of the game for {}", self.game.player().name()));
        self.computer.stop_song();
        self.computer.free_sounds();
        self.show_ending();
        self.is_game_won = true;
    }

    /// Until the player goes back to the menus or the game ends.
    pub(super) fn run_shop(&mut self) {
        log("screen: shop");
        self.report();
        self.computer.system.enter_shop(&mut self.game);
        self.force_ending();
        self.shop.refund_at_start = self.game.refund();
        if !self.is_game_won && !self.game.explains.welcome {
            self.wipe_to_shop();
        }
        self.shop.place = LEAVE;
        self.opens_shop = false;
        while !self.is_game_won {
            if self.game.explains.welcome {
                // A new game starts with a race.
                self.rebuild_colours();
                self.select_race();
            }
            if self.opens_shop && self.come_back_to_shop() {
                // The last frame of the original still reads a key.
                self.next_frame_of_shop();
                self.end_game();
                return;
            }
            if self.next_frame_of_shop() {
                return;
            }
        }
    }
}
