//! What the places of the shop offer: cars, parts and repairs.

use super::Menus;
use super::colour_slider::next_colour;
use super::counter::*;
use super::films::Film;
use super::shop_texts::*;
use super::sounds::{A_NEW_CAR, ANVIL, CLICK_4};
use super::text::Font;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::cars::{CAR_TYPES, MODELS, PARTS, Part};

pub const CARS: usize = 0; // the places
pub const FIRST_PART: usize = 1;
pub const REPAIR: usize = 4;

const FILMS: [Film; 3] = [Film::Engine, Film::Tire, Film::Armour];
const WITHOUT_WEAPONS: usize = 0; // the texts of a car
const WITH_WEAPONS: usize = 1;
const CAR_BOUGHT: usize = 2;

//--- The parts of a car -----------------------------------------------------

impl Menus {
    /// The picture of a part, with the price of the next one if the car can have it.
    fn draw_part_place(&mut self, place: usize, next_level: usize) {
        let (number, x) = (place - FIRST_PART, x_of_place(place));
        let player = *self.game.player();
        let prices = player.model().prices(PARTS[number]);
        self.screen.draw_place(self.pictures.counter_places.at(number), place);
        if let Some(price) = prices.get(next_level) {
            self.draw_film(FILMS[number], player.level(PARTS[number]), x, ROW_Y + PICTURE_OFFSET);
            self.screen.write_price(*price, x, ROW_Y + PRICE_OFFSET);
        } else {
            let picture = self.pictures.fully_equipped.at(4 * number + prices.len() - 1);
            self.screen.draw_solid(picture, x, ROW_Y + PICTURE_OFFSET);
        }
    }

    fn draw_part_offer(&mut self, place: usize) {
        let part = PARTS[place - FIRST_PART];
        let player = self.game.player();
        let (car, level) = (player.car(), player.level(part));
        let text = match part {
            _ if self.game.price_of_part(part).is_none() => &NO_MORE_UPGRADES_TEXTS[part as usize],
            Part::Engine => &ENGINE_TEXTS[car][level],
            Part::Tire => &TIRE_TEXTS[level],
            Part::Armour => &ARMOUR_TEXTS[level],
        };
        self.draw_part_place(place, level);
        self.screen.draw_counter_text(text);
    }

    pub(super) fn buy_part(&mut self, place: usize) {
        let part = PARTS[place - FIRST_PART];
        let Some(price) = self.game.price_of_part(part) else {
            self.draw_part_offer(place);
            self.show_screen();
            return;
        };
        if !self.can_pay(price) {
            return;
        }
        self.play_click(CLICK_4);
        // While the text is there the old part goes on turning, for one picture.
        let level = self.game.player().level(part);
        self.draw_part_place(place, level + 1);
        let texts = [&ENGINE_BOUGHT_TEXTS, &TIRE_BOUGHT_TEXTS, &ARMOUR_BOUGHT_TEXTS][part as usize];
        self.screen.draw_counter_text(&texts[level]);
        self.purchase_text.start();
        self.game.buy_part(part);
        self.draw_player_panel();
        self.show_screen();
    }
}

//--- Repairs ----------------------------------------------------------------

/// From a wreck to no damage at all.
fn repair_text_of(damage: i32) -> &'static BoxText {
    &REPAIR_TEXTS[match damage {
        100.. => 0,
        1.. => 10 - damage as usize / 10,
        _ => 11,
    }]
}

impl Menus {
    /// The sign of the per cent is in the picture.
    fn draw_repair_offer(&mut self) {
        let x = x_of_place(REPAIR);
        self.screen.draw_place(self.pictures.counter_places.at(3), REPAIR);
        self.draw_film(Film::Repair, 0, x, ROW_Y + PICTURE_OFFSET);
        self.screen.write_left_of(Font::Medium, &self.game.next_repair().to_string(), 410, 255);
        self.screen.write_price(self.game.price_of_next_repair(), x, ROW_Y + PRICE_OFFSET);
        self.screen.draw_counter_text(repair_text_of(self.game.player().damage));
    }

    pub(super) fn repair_car(&mut self) {
        if self.game.player().damage <= 0 || !self.can_pay(self.game.price_of_next_repair()) {
            return;
        }
        self.play_click(ANVIL);
        self.game.repair();
        self.draw_player_panel();
        self.draw_repair_offer();
        self.show_screen();
    }
}

//--- Cars -------------------------------------------------------------------

const SLIDER_X: i32 = 182;
const SLIDER_Y: i32 = 191;

impl Menus {
    fn draw_car_arrow(&mut self, is_right: bool, is_pressed: bool) {
        let picture = self.pictures.car_arrows.at(is_right as usize + 2 * is_pressed as usize);
        self.screen.draw(picture, if is_right { 112 } else { 0 }, FIRST_Y + PICTURE_OFFSET);
    }

    fn draw_offered_car(&mut self, text: &BoxText) {
        let car = self.offered_car;
        self.screen.draw_place(self.pictures.empty_car_place.at(0), CARS);
        self.screen.draw_solid(self.pictures.car_names.at(car), FIRST_X, FIRST_Y);
        self.draw_film(Film::Car, car, FIRST_X, FIRST_Y + PICTURE_OFFSET);
        self.screen.write_price(MODELS[car].cost, FIRST_X, FIRST_Y + PRICE_OFFSET);
        self.screen.draw_counter_text(text);
        self.draw_car_arrow(false, false);
        self.draw_car_arrow(true, false);
    }

    fn draw_car_offer(&mut self) {
        let text = if self.game.uses_weapons { WITH_WEAPONS } else { WITHOUT_WEAPONS };
        self.draw_offered_car(&CAR_TEXTS[self.offered_car][text]);
    }

    fn offer_next_car(&mut self) {
        self.offered_car = (self.game.player().car() + 1).min(CAR_TYPES - 1);
    }

    /// The arrow stays pressed while the car turns four times.
    pub(super) fn show_other_car(&mut self, is_next: bool) {
        self.offered_car = (self.offered_car + if is_next { 1 } else { CAR_TYPES - 1 }) % CAR_TYPES;
        self.draw_car_offer();
        self.draw_car_arrow(is_next, true);
        self.show_screen();
        self.draw_car_offer();
        for _ in 0..4 {
            self.wait_frames(2);
            self.draw_film(Film::Car, self.offered_car, FIRST_X, FIRST_Y + PICTURE_OFFSET);
            self.turn_film(Film::Car, self.offered_car);
        }
        self.show_screen();
    }

    fn show_next_car_picture(&mut self) {
        self.show_next_picture(Film::Car, self.offered_car, FIRST_X, FIRST_Y + PICTURE_OFFSET);
    }

    fn ask_to_buy_car(&mut self, refund: i32) -> bool {
        let car = &MODELS[self.offered_car];
        let is_dearer = car.cost >= refund;
        let lines = [
            format!("You would get a ${refund} refund"),
            "from your old car and upgrades.".into(),
            if is_dearer {
                format!("{} would cost ${}", car.name, car.cost - refund)
            } else {
                format!("Money returned: ${}", refund - car.cost)
            },
            if is_dearer { "Purchase it ?".into() } else { format!("Buy a {} ?", car.name) },
        ];
        self.screen.draw_counter_box();
        for (line, number) in lines.iter().zip(0..) {
            self.screen.write_counter_line(line, number);
        }
        let Some(is_yes) = self.choose_yes_or_no((210, 192), true, true, Menus::show_next_car_picture) else {
            return false;
        };
        self.play_click(CLICK_4);
        is_yes
    }

    fn show_chosen_colour(&mut self, colour: i32) {
        const COLOURS_OF_KNOB: usize = 224;
        self.colours.set_car(COLOURS_OF_KNOB, self.pictures.player_colours[colour as usize]);
        self.show_colour_of_car(colour as usize);
        self.screen.redraw_colour_slider(colour, SLIDER_X, SLIDER_Y);
    }

    fn choose_colour(&mut self) {
        self.screen.draw_counter_box();
        self.screen.draw_colour_bar(SLIDER_X, SLIDER_Y);
        self.screen.write_counter_line("Use arrows to change the color", 0);
        self.screen.write_counter_line("of your car and press Enter", 1);
        self.screen.write_counter_line("when finished.", 2);
        self.show_screen();
        loop {
            let key = self.read_key();
            let colour = next_colour(self.game.player().colour, key);
            self.game.player_mut().colour = colour;
            self.show_chosen_colour(colour);
            self.wait_frames(2);
            self.show_colour_knob(colour, SLIDER_X, SLIDER_Y);
            self.show_next_car_picture();
            if key == keys::ENTER {
                return;
            }
        }
    }

    pub(super) fn buy_car(&mut self) {
        let refund = self.game.refund() / 10 * 10;
        if !self.can_pay(MODELS[self.offered_car].cost - refund) {
            return;
        }
        self.play_click(CLICK_4);
        if !self.ask_to_buy_car(refund) {
            self.draw_car_offer();
            self.show_screen();
            return;
        }
        self.say(A_NEW_CAR);
        self.game.change_car(self.offered_car, refund);
        log(&format!("shop: car {} bought, {refund} returned", self.offered_car));
        self.draw_player_panel();
        (CARS..=REPAIR).rev().for_each(|place| self.draw_offer(place));
        self.choose_colour();
        self.offer_next_car();
        self.draw_offered_car(&CAR_TEXTS[self.game.player().car()][CAR_BOUGHT]);
        self.purchase_text.start();
        self.show_screen();
    }
}

//--- All places -------------------------------------------------------------

impl Menus {
    pub(super) fn draw_offer(&mut self, place: usize) {
        match place {
            CARS => self.draw_car_offer(),
            REPAIR => self.draw_repair_offer(),
            LEAVE if self.game.uses_weapons => self.draw_leave_place(&LEAVE_SHOP_TO_MARKET_TEXT),
            LEAVE => self.draw_leave_place(&LEAVE_SHOP_TO_RACE_TEXT),
            _ => self.draw_part_offer(place),
        }
    }

    pub(super) fn show_next_offer_picture(&mut self, place: usize) {
        match place {
            CARS => self.show_next_car_picture(),
            REPAIR => self.show_next_picture(Film::Repair, 0, x_of_place(REPAIR), ROW_Y + PICTURE_OFFSET),
            LEAVE => self.show_next_leave_picture(),
            _ => {
                let number = place - FIRST_PART;
                if self.game.price_of_part(PARTS[number]).is_some() {
                    let level = self.game.player().level(PARTS[number]);
                    self.show_next_picture(FILMS[number], level, x_of_place(place), ROW_Y + PICTURE_OFFSET);
                }
            }
        }
    }

    pub(super) fn reset_shop(&mut self) {
        self.films.reset();
        self.offer_next_car();
    }
}
