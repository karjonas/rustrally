//! The menus of the original: everything between the races. `Menus::run` is the whole game.
//!
//! They draw in a `Screen` of their own and show it, or a part of it, in the window. The time goes on
//! in steps of a 70th of a second.

mod black_market;
mod colour_slider;
mod colours;
mod counter;
mod films;
mod frame;
mod hall_of_fame;
pub mod key_names;
mod license;
mod lists;
mod main_menu;
mod name_entry;
mod news;
mod offers;
mod pages;
pub mod pictures;
mod player_panel;
mod popups;
mod race;
mod results;
mod savegames;
mod screen;
mod select_race;
pub mod settings;
mod shop;
mod shop_texts;
mod sounds;
mod text;
pub mod wide;

use crate::computer::{Computer, keys};
use crate::game::Game;
use crate::game::config::Configuration;
use crate::race::car::{CARS, Participant};
use crate::race_loop::Memory;
use pictures::Pictures;
use screen::Screen;
use std::sync::Arc;

pub struct Menus {
    computer: Computer,
    pictures: &'static Pictures,
    screen: Screen,
    colours: colours::MenuColours,

    game: Game,
    config: Configuration,
    participants: [Participant; CARS], // of the last race
    races: Memory,

    lists: [lists::List; 6],
    is_game_running: bool, // while the menus are open too
    is_game_won: bool,     // then the main menu comes next
    opens_shop: bool,      // after a race or the black market
    was_shop_open: bool,
    restarts_shop_song: bool,
    shop_song_position: i32, // also that of the main menu
    is_ending_forced: bool,

    news: news::News,
    films: films::Films,
    offers: popups::Offers,
    shop: shop::Shop,
    market_place: usize,
    offered_car: usize,
    purchase_text: counter::PurchaseText,

    // What moves goes on from one screen to the next.
    cursor_picture: usize,
    hint_frame: i32,
    text_cursor_frame: usize,
    is_license_car_waiting: bool,
}

impl Menus {
    /// There is one for the whole time that the program runs, and so are its pictures.
    pub fn new(mut computer: Computer) -> Menus {
        let pictures: &Pictures = Box::leak(Box::new(Pictures::load(&mut computer)));
        computer.window.menu_background = Some(Arc::new(pictures.background.at(0).points.to_vec()));
        Menus {
            computer,
            pictures,
            screen: Screen::new(pictures),
            colours: Default::default(),
            game: Game::default(),
            config: Configuration::default(),
            participants: [Participant::default(); _],
            races: Memory::default(),
            lists: lists::all_lists(),
            is_game_running: false,
            is_game_won: false,
            opens_shop: false,
            was_shop_open: false,
            restarts_shop_song: false,
            shop_song_position: 0,
            is_ending_forced: false,
            news: Default::default(),
            films: Default::default(),
            offers: Default::default(),
            shop: Default::default(),
            market_place: 0,
            offered_car: 0,
            purchase_text: Default::default(),
            cursor_picture: 0,
            hint_frame: 0,
            text_cursor_frame: 0,
            is_license_car_waiting: false,
        }
    }

    //--- The computer -------------------------------------------------------

    fn report(&mut self) {
        self.computer.report_menus(&self.game, &self.config);
    }

    fn milliseconds(&mut self) -> u32 {
        self.report();
        self.computer.milliseconds()
    }

    fn restart_clock(&mut self) {
        self.report();
        self.computer.restart_clock();
    }

    /// Where the original loaded the pictures of the shop, some things start again.
    fn reset_menus(&mut self) {
        self.cursor_picture = 0;
        self.colours.reset_pulse();
        self.reset_shop();
    }
}
