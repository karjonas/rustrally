//! The black market: goods for the next race, and a loan shark.

use super::Menus;
use super::counter::*;
use super::frame::{Music, falling, is_odd, rising};
use super::shop_texts::*;
use super::sounds::*;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::{ALL_GOODS, Goods};
use crate::texts::is_switched_on;

const LOAN_SHARK: usize = 0; // the places
const FIRST_GOODS: usize = 1;

#[derive(Clone, Copy, PartialEq)]
enum Moving {
    Nothing,
    WayOut,
    Cursor,
}

//--- Loans ------------------------------------------------------------------

impl Menus {
    fn draw_loan_offer(&mut self) {
        if !self.game.has_loan() {
            self.screen.draw_counter_text(&LOAN_OFFER_TEXTS[self.game.loan_for_car()]);
            return;
        }
        let title = format!("{}{}.", LOAN_DUE_TEXT[0], self.game.loan_due());
        let mut text: [&str; 6] = LOAN_DUE_TEXT;
        text[0] = &title;
        self.screen.draw_counter_text(&text);
    }

    fn finish_purchase(&mut self) {
        self.purchase_text.start();
        self.draw_player_panel();
        self.show_screen();
    }

    fn borrow(&mut self) {
        if self.game.player().car_type == 0 {
            self.refuse();
            self.purchase_text.start();
            self.screen.draw_counter_text(&LOAN_DENIED_TEXT);
            self.show_screen();
            return;
        }
        self.play_click(WRONG);
        self.game.borrow();
        self.screen.draw_counter_text(&LOAN_GRANTED_TEXTS[self.game.loan_for_car()]);
        self.finish_purchase();
    }

    fn pay_back(&mut self) {
        if self.game.player().money < self.game.loan_due() {
            self.refuse();
            return;
        }
        self.play_click(WRONG);
        self.game.pay_back();
        self.screen.draw_counter_text(&LOAN_PAID_BACK_TEXT);
        self.finish_purchase();
    }
}

//--- Goods ------------------------------------------------------------------

impl Menus {
    fn draw_goods(&mut self, goods: Goods) {
        const SOLD_OUT: usize = 8;
        let (number, place) = (goods as usize, FIRST_GOODS + goods as usize);
        let is_in_stock = self.game.is_in_stock[number];
        self.screen.draw_place(self.pictures.goods.at(if is_in_stock { number } else { SOLD_OUT + number }), place);
        if is_in_stock {
            self.screen.draw_counter_text(&GOODS_TEXTS[number]);
            self.screen.write_price(self.game.price_of_goods(goods), x_of_place(place), ROW_Y + PRICE_OFFSET);
        } else if goods == Goods::Sabotage && self.game.has_more_points_than_all() {
            self.screen.draw_counter_text(&NO_SABOTAGE_TEXT);
        } else {
            self.screen.draw_counter_text(&OUT_OF_STOCK_TEXT);
        }
    }

    fn buy_goods(&mut self, goods: Goods) {
        if !self.game.is_in_stock[goods as usize] || !self.can_pay(self.game.price_of_goods(goods)) {
            self.refuse();
            return;
        }
        self.play_click(CLICK_4);
        self.game.buy_goods(goods);
        self.draw_goods(goods);
        self.screen.draw_counter_text(&GOODS_BOUGHT_TEXTS[goods as usize]);
        self.finish_purchase();
    }
}

//--- All places -------------------------------------------------------------

impl Menus {
    pub(super) fn draw_market_offer(&mut self, place: usize) {
        match place {
            LOAN_SHARK => self.draw_loan_offer(),
            LEAVE => self.draw_leave_place(&LEAVE_MARKET_TEXT),
            _ => self.draw_goods(ALL_GOODS[place - FIRST_GOODS]),
        }
    }

    pub(super) fn draw_market(&mut self) {
        self.screen.clear_lines(92, 271);
        self.screen.draw(self.pictures.black_market_title.at(0), 0, 92);
        self.draw_player_panel();
        self.screen.draw_place(self.pictures.loan_shark.at(0), LOAN_SHARK);
        (FIRST_GOODS..=LEAVE).for_each(|place| self.draw_market_offer(place));
    }

    fn move_in_market(&mut self, place: usize) {
        self.play_click(CLICK_3);
        self.draw_market_offer(place);
        self.screen.move_counter_frame(Counter::BlackMarket, self.market_place, place);
        self.market_place = place;
        self.show_screen();
    }

    fn go_to_races(&mut self) {
        if self.game.player().rank > 1 {
            self.select_race();
        } else {
            self.challenge_adversary();
        }
        self.opens_shop = true;
    }

    fn try_to_leave_market(&mut self) {
        const REPAIR_FIRST: [&str; 6] = [
            "[Repair your car first.",
            "",
            "What'cha gonna do with that pile of",
            "junk, carry it around? Let me spell",
            "this to you: R-E-P-A-I-R.",
            "",
        ];
        if self.game.has_wreck() {
            self.screen.draw_counter_text(&REPAIR_FIRST);
            self.show_screen();
            self.refuse();
            return;
        }
        self.play_click(ENGINE);
        self.go_to_races();
    }

    fn choose_in_market(&mut self) {
        match self.market_place {
            LOAN_SHARK if self.game.has_loan() => self.pay_back(),
            LOAN_SHARK => self.borrow(),
            LEAVE => self.try_to_leave_market(),
            place => self.buy_goods(ALL_GOODS[place - FIRST_GOODS]),
        }
    }

    /// Returns whether the player goes back to the shop.
    fn next_frame_of_market(&mut self) -> bool {
        self.wait_frames(2);
        let is_text_over = self.purchase_text.is_over();
        if self.market_place == LEAVE {
            self.show_next_leave_picture();
        } else if is_text_over {
            self.draw_market_offer(self.market_place);
            self.show_screen();
        }
        let key = self.read_key();
        match (key, self.market_place) {
            (keys::UP, FIRST_GOODS) => self.move_in_market(LOAN_SHARK),
            (keys::DOWN, LOAN_SHARK) => self.move_in_market(FIRST_GOODS),
            // Only the down key leads away from the loan shark, but the right one clicks too.
            (keys::RIGHT, LOAN_SHARK) => self.play_click(CLICK_3),
            (keys::LEFT, place) if place > LOAN_SHARK => self.move_in_market(place - 1),
            (keys::RIGHT, place) if place < LEAVE => self.move_in_market(place + 1),
            (keys::ENTER, _) => self.choose_in_market(),
            (keys::ESCAPE, _) => self.restarts_shop_song = true,
            _ => (),
        }
        self.finish_quick_save(Counter::BlackMarket, self.market_place);
        key == keys::ESCAPE
    }
}

//--- The screen -------------------------------------------------------------

impl Menus {
    fn fade_market(&mut self, brightness: i32, moving: Moving) {
        match moving {
            Moving::WayOut if is_odd(brightness) => self.show_next_leave_picture(),
            Moving::Cursor if is_odd(brightness) => self.turn_cursor_of_popup(),
            _ => (),
        }
        self.show_colours_without_logo(brightness);
    }

    /// The shop, and later the market.
    fn fade_out_counter(&mut self, music: Music, moving: Moving) {
        self.rebuild_colours();
        for brightness in falling() {
            self.wait_for_step();
            if music == Music::FadesOut {
                self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            }
            self.fade_market(brightness, moving);
        }
    }

    fn open_market(&mut self) {
        let is_first_time = self.game.explains.black_market;
        self.market_place = LEAVE;
        self.draw_market();
        if is_first_time {
            self.draw_black_market_welcome();
        } else {
            self.screen.draw_counter_frame(Counter::BlackMarket, LEAVE);
        }
        self.show_screen();
        self.rebuild_colours();
        for brightness in rising().chain([100]) {
            self.wait_for_step();
            self.computer.set_volume(VOLUME_OF_BRIGHTNESS * brightness);
            self.fade_market(brightness, if is_first_time { Moving::Cursor } else { Moving::WayOut });
        }
        if is_first_time {
            self.wait_for_popup();
            self.game.explains.black_market = false;
            self.draw_market();
            self.screen.draw_counter_frame(Counter::BlackMarket, LEAVE);
            self.show_screen();
        }
    }

    pub(super) fn visit_black_market(&mut self) {
        const SONG_POSITION: i32 = 0x31;
        log("screen: black market");
        if is_switched_on("FEATURE_SKIP_BLACK_MARKET_SCREEN") {
            self.go_to_races();
            return;
        }
        if self.game.has_more_points_than_all() {
            self.game.is_in_stock[Goods::Sabotage as usize] = false;
        }
        self.fade_out_counter(Music::FadesOut, Moving::WayOut);
        self.shop_song_position = self.computer.song_position();
        self.computer.set_song_position(SONG_POSITION);
        self.open_market();
        let mut is_left = false;
        while !self.opens_shop && !is_left {
            is_left = self.next_frame_of_market();
        }
        self.opens_shop = true;
        if !self.is_game_won {
            let music = if is_left { Music::FadesOut } else { Music::Stays };
            let moving = if is_left && self.market_place == LEAVE { Moving::WayOut } else { Moving::Nothing };
            self.fade_out_counter(music, moving);
        }
    }
}
