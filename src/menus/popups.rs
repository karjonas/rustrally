//! The popups: explanations, offers before a race, and what comes after it.

use super::Menus;
use super::pictures::Sheet;
use super::shop_texts::*;
use super::sounds::SPECIAL_EVENT;
use super::text::Font;
use crate::computer::keys;
use crate::diagnostics::log;
use crate::game::cars::CAR_TYPES;
use crate::game::{GRID_PLACES, Job};
use crate::random::Random;

// `[` starts bright letters and `{` normal ones. A `%` is for a value.

const WELCOME: &[&str] = &[
    "[Welcome to Death Rally.",
    "",
    "The race is on, in [Death Rally{, where life is",
    "short & hot, fast & deadly. Watch the road,",
    "hear the rumble. [Start out easy{, get the",
    "feel of it. But remember: by the rules or",
    "fry the rules, [play to win{. 'nuff said. Now",
    "[ride your machine{, your motor-war-chariot.",
];

const SHOP_WELCOME: &[&str] = &[
    "[Welcome to The Shop",
    "",
    "Zillions more miles to go. That junk of yours",
    "is no juggernaut, she won't take you all",
    "the way. [You need to gear up{, to upgrade,",
    "make headlong headway, strive to stride,",
    "stride to strive, evolve, improve, better,",
    "best. [Buy & be one shining perfection.{",
];

const BLACK_MARKET_WELCOME: &[&str] = &[
    "[Psst...yeah you, driver.",
    "",
    "Jealousy burns you like a dragon inside, you",
    "[want that road all to yourself?{ So jinx",
    "those rival suckers, let them go out in a",
    "blaze; you take the glory. [Welcome to the",
    "[Underground Market.{ What you want, we got.",
    "Dig out the dough, this gonna cost you.",
];

const END_OF_GAME: &[&str] = &[
    "[End of the road, driver.",
    "",
    "[This then is how it ends{, not with a bang, but",
    "with a whimper. You had your shot at glory",
    "road, but [you blew it{. Life is hard and all",
    "that. In [Death Rally{, you get only one go, only",
    "the best can make it. But look at the bright",
    "side, at least you lived to tell the tale.",
];

const TOO_SLOW: &[&str] = &[
    "[Too slow, no dough!",
    "",
    "Death Rally is for winners. You",
    "totally lost this race. [All the",
    "[bonus $$ you collected on the way",
    "[are null and void.{ You get nothing,",
    "get it? Zero, none, naught, nix,",
    "nada, zilch. Next time, be better.",
];

const LAPPED: &[&str] = &[
    "[You were lapped, you loser!",
    "",
    "The pain, the humiliation! Your stunt",
    "made me the laughing stock of the",
    "races. What were you trying to do,",
    "mimic slow-motion? No one is going",
    "to take me seriously after this.",
    "[No money or points awarded.",
];

const SABOTAGE: &[&str] = &[
    "Money talks, and [the damage is",
    "[done, % worth! Sabotage says that",
    "[% is going down{ and staying",
    "down. That's dough baked luck for",
    "you. And luck, she ain't no lady.",
];

const HIT_OFFER: &[&str] = &[
    "[Wanna be my hitman, driver?",
    "",
    "Wanna get rich, tough guy? OK.",
    "[Here's the deal{. I have put some",
    "major funds on this race, betting",
    "that [%{ won't reach the",
    "[finish line{. Make me right, and",
    "[it'll pay you $%.",
];

const DRUG_OFFER: &[&str] = &[
    "[A slick steroid run, anyone?",
    "",
    "[Extra $%{, anyone? You? This is",
    "easy as shifting gears 1-2-3.",
    "[Just pick up some pills along the",
    "[way, and get them to the finish",
    "[line before things get crowded{, be",
    "first, like, floor it, like.",
];

const HIT_DONE: &[&str] = &[
    "[You totally slew that car.",
    "",
    "A killer race! The bullets took the",
    "sky like clouds of locusts, and",
    "the screams of motors were a",
    "banshee wail. [Death!{ You were",
    "beautiful, [% is in a car-",
    "[coffin grave. $%, your money.",
];

const HIT_MISSED: &[&str] = &[
    "[Your hit missed!",
    "",
    "You sissy Sunday driver. [The",
    "[simplest job, and you screw it up!",
    "I bet you are afraid of the dark as",
    "well. I'll show you what happens",
    "when you break your promises to me.",
    "[I'm gonna make you pay!",
];

const DRUGS_BROUGHT: &[&str] = &[
    "[What motorized steroid peddling!",
    "",
    "Wow, my main man. I didn't know",
    "there was that much smoke in the",
    "whole burning hell, and through",
    "it all, bearing gifts like some",
    "blessed beast, you came. And [this",
    "[here is prime stuff! $%, to you.",
];

const DRUGS_LOST: &[&str] = &[
    "[Where're my steroids?",
    "",
    "[The whole deal went sour{ because",
    "of your incompetence. A few slick",
    "turns of the wheel, but no, nope!",
    "I'm not happy, and when I'm not",
    "happy I am mad, and when I am",
    "mad [bad things happen - to you!",
];

const LOAN_PAID: &[&str] = &[
    "     [It's pay-back time, driver.",
    "",
    "     This is what I like to see, a guy",
    "     who keeps his part of the bargain.",
    "     Ah, the sweet smell of money. Come",
    "     to papa, my babies. [Real nice doing",
    "     [business with you{, thunderboy.{",
    "     Thanks, and good racing riddance.",
];

const LOAN_NOT_PAID: &[&str] = &[
    "     [It's pay-back time, driver.",
    "",
    "     Tut tut, hotshot, [I can't see my",
    "     [money anywhere.{ I ain't amused,",
    "     joker. A deal is a deal. I got a",
    "     reputation to look after. Too bad.",
    "     Nothing personal, but [I got to hurt",
    "     [you some now.{ Hurt 'im, boyz.",
];

// For each car of the player
type Pay = [i32; CAR_TYPES];
const HIT_PAY: Pay = [500, 1000, 2000, 3000, 4000, 6000];
const HIT_FINE: Pay = [250, 500, 750, 1000, 2000, 3000];
const DRUG_PAY: Pay = [1000, 2000, 4000, 6000, 8000, 12000];
const DRUG_FINE: Pay = [500, 1000, 2000, 3000, 4000, 6000];
const WIN_STREAK_PAY: Pay = [600, 1000, 2000, 3000, 4000, 5000];
const NO_PAINT_JOB_PAY: Pay = [350, 750, 1500, 3000, 4500, 6000];
const ALL_CARS_CRASHED_PAY: Pay = [600, 1000, 2000, 3000, 4000, 5000];

const SMALLEST_CHANCE: i32 = 5; // of an offer, in percent
const LARGEST_CHANCE: i32 = 97;

#[derive(Clone, Copy, PartialEq)]
enum ForcedOffer {
    Hit,
    Drugs,
    Sabotage,
}

pub struct Offers {
    chance: i32, // grows with every race without an offer
    forced: Option<ForcedOffer>,
    forced_count: usize,
}

impl Default for Offers {
    fn default() -> Offers {
        Offers { chance: SMALLEST_CHANCE, forced: None, forced_count: 0 }
    }
}

//--- Drawing ----------------------------------------------------------------

impl Menus {
    fn draw_lines(&mut self, lines: &[&str], values: &[&str], x: i32, y: i32) {
        let mut values = values.iter();
        for (line, y) in lines.iter().zip((y..).step_by(16)) {
            match line.split_once('%') {
                Some((start, end)) => {
                    let value = values.next().unwrap_or(&"");
                    self.screen.write_marked(&format!("{start}{value}{end}"), x, y);
                }
                None => self.screen.write_marked(line, x, y),
            }
        }
    }

    fn draw_continue(&mut self) {
        self.screen.write(Font::BigSelected, "CONTINUE", 192, 316);
    }

    fn draw_wide_popup(&mut self, lines: &[&str]) {
        self.screen.draw_box(45, 131, 458, 230);
        self.draw_lines(lines, &[], 60, 157);
        self.draw_continue();
    }

    fn draw_speaker(&mut self, speaker: &Sheet, width: i32) {
        self.screen.draw_box(33, 131, width, 230);
        self.screen.draw(speaker.at(0), 45, 168);
    }

    /// Beside the picture of who is speaking.
    fn draw_speech(&mut self, speaker: &Sheet, lines: &[&str], values: &[&str]) {
        self.draw_speaker(speaker, 482);
        self.draw_lines(lines, values, 161, 168);
    }

    //--- Explanations -------------------------------------------------------

    pub(super) fn draw_welcome(&mut self) {
        self.draw_wide_popup(WELCOME);
    }

    pub(super) fn draw_shop_welcome(&mut self) {
        self.draw_wide_popup(SHOP_WELCOME);
    }

    pub(super) fn draw_black_market_welcome(&mut self) {
        self.draw_wide_popup(BLACK_MARKET_WELCOME);
    }

    pub(super) fn draw_end_of_game(&mut self) {
        self.screen.draw_box(33, 131, 482, 230);
        self.draw_lines(END_OF_GAME, &[], 60, 157);
        self.draw_continue();
        self.computer.keyboard.set(keys::ENTER, false);
    }
}

//--- Offers before a race ---------------------------------------------------

impl Menus {
    /// For tests: with RUSTRALLY_FORCE_EVENTS=1 there is an offer before every race, each kind in turn.
    fn next_forced_offer(&mut self) -> Option<ForcedOffer> {
        const KINDS: [ForcedOffer; 3] = [ForcedOffer::Hit, ForcedOffer::Drugs, ForcedOffer::Sabotage];
        let is_forced = self
            .computer
            .system
            .variable("RUSTRALLY_FORCE_EVENTS")
            .is_some_and(|value| !value.is_empty() && !value.starts_with('0'));
        is_forced.then(|| {
            self.offers.forced_count += 1;
            KINDS[(self.offers.forced_count - 1) % KINDS.len()]
        })
    }

    /// It was paid in the black market. Returns whether there is something to tell.
    fn show_sabotage(&mut self, race: usize) -> bool {
        for (i, driver) in self.game.drivers.iter_mut().enumerate() {
            if i != self.game.player_number {
                driver.damage = 0;
            }
        }
        self.offers.forced = self.next_forced_offer();
        let is_paid = !self.game.has_more_points_than_all() && self.game.uses_weapons && self.game.player().sabotage == 1;
        if self.offers.forced != Some(ForcedOffer::Sabotage) && !is_paid {
            return false;
        }
        let target = self.game.best_rival(race);
        let time = self.milliseconds();
        self.computer.random = Random::new(time);
        let damage = self.computer.random.number() % 25 + 25;
        let target = &mut self.game.drivers[target];
        target.damage = damage;
        let name = target.name();
        log(&format!("event: sabotage of {name}, damage {damage}"));
        self.screen.draw_box(45, 165, 458, 195);
        self.draw_lines(SABOTAGE, &[&format!("{damage}%"), &name], 101, 205);
        self.screen.write(Font::BigSelected, "CONTINUE", 192, 315);
        self.show_screen();
        self.wait_for_popup();
        true
    }

    fn is_offer_accepted(&mut self) -> bool {
        self.show_screen();
        self.wait_frames(50);
        self.say(SPECIAL_EVENT);
        self.wait_frames(20);
        self.ask_yes_or_no((161, 321), false, true) == Some(true)
    }

    fn offer_hit(&mut self, race: usize, car: usize) {
        let grid = self.game.grids[race].drivers;
        let target = loop {
            let target = grid[self.computer.random.number() as usize % GRID_PLACES];
            if target != self.game.player_number {
                break target;
            }
        };
        let name = self.game.drivers[target].name();
        log(&format!("event: hit on {name} for ${}", HIT_PAY[car]));
        self.draw_speech(&self.pictures.hitman, HIT_OFFER, &[&name, &HIT_PAY[car].to_string()]);
        if self.is_offer_accepted() {
            self.game.feats.hit = Some(Job { car, has_failed: false });
            self.game.feats.target = target;
            self.game.feats.target_name = name;
        }
    }

    fn offer_drugs(&mut self, car: usize) {
        log(&format!("event: drugs for ${}", DRUG_PAY[car]));
        self.draw_speech(&self.pictures.drug_dealer, DRUG_OFFER, &[&DRUG_PAY[car].to_string()]);
        if self.is_offer_accepted() {
            self.game.feats.drugs = Some(Job { car, has_failed: false });
        }
    }

    fn offer_job(&mut self, race: usize) -> bool {
        let forced = self.offers.forced;
        if forced.is_none() && (self.computer.random.number() % 100 >= self.offers.chance || !self.game.uses_weapons) {
            if self.offers.chance < LARGEST_CHANCE {
                self.offers.chance += 2;
            }
            return false;
        }
        self.offers.chance = SMALLEST_CHANCE;
        let car = self.game.player().car();
        if forced == Some(ForcedOffer::Hit) || forced.is_none() && self.computer.random.number() % 100 >= 50 {
            self.offer_hit(race, car);
        } else {
            self.offer_drugs(car);
        }
        self.stop_voice();
        true
    }

    /// Returns whether there was one.
    pub(super) fn show_offer_before_race(&mut self, race: usize) -> bool {
        self.show_sabotage(race) || self.offer_job(race)
    }
}

//--- After a race -----------------------------------------------------------

impl Menus {
    pub(super) fn draw_result_of_drugs(&mut self, job: Job) {
        let dealer = &self.pictures.drug_dealer;
        if job.has_failed {
            self.game.pay_fine(DRUG_FINE[job.car]);
            self.draw_speech(dealer, DRUGS_LOST, &[]);
        } else {
            let pay = DRUG_PAY[job.car];
            self.game.player_mut().money += pay;
            self.draw_speech(dealer, DRUGS_BROUGHT, &[&pay.to_string()]);
        }
        self.draw_continue();
    }

    pub(super) fn draw_result_of_hit(&mut self, job: Job) {
        let name = self.game.feats.target_name.clone();
        log(&format!("event: the hit on {name} {}", if job.has_failed { "missed" } else { "is done" }));
        if job.has_failed {
            self.game.pay_fine(HIT_FINE[job.car]);
            self.draw_speech(&self.pictures.hitman, HIT_MISSED, &[]);
        } else {
            let pay = HIT_PAY[job.car];
            self.game.player_mut().money += pay;
            self.draw_speech(&self.pictures.hitman, HIT_DONE, &[&name, &pay.to_string()]);
        }
        self.draw_continue();
    }

    pub(super) fn draw_result_of_loan(&mut self) {
        let is_paid = self.game.settle_loan();
        self.screen.draw_box(33, 131, 482, 230);
        self.screen.draw_solid(self.pictures.loan_shark.at(0), 45, 184);
        self.draw_lines(if is_paid { LOAN_PAID } else { LOAN_NOT_PAID }, &[], 128, 152);
        self.draw_continue();
    }

    /// A sponsor has a text for every car.
    fn draw_sponsor(&mut self, picture: &Sheet, texts: &[SponsorText; CAR_TYPES], pay: &Pay) {
        let car = self.game.player().car();
        self.game.player_mut().money += pay[car];
        self.draw_speaker(picture, 482);
        self.draw_lines(&texts[car], &[], 161, 136);
        self.draw_continue();
    }

    pub(super) fn draw_win_streak(&mut self) {
        self.draw_sponsor(&self.pictures.sponsor, &SPONSOR_WIN_STREAK_TEXTS, &WIN_STREAK_PAY);
    }

    pub(super) fn draw_no_paint_job(&mut self) {
        self.draw_sponsor(&self.pictures.hitman, &SPONSOR_NO_PAINT_JOB_TEXTS, &NO_PAINT_JOB_PAY);
    }

    pub(super) fn draw_all_cars_crashed(&mut self) {
        self.draw_sponsor(&self.pictures.reaper, &SPONSOR_ALL_CARS_CRASH_TEXTS, &ALL_CARS_CRASHED_PAY);
    }

    pub(super) fn draw_lapped(&mut self) {
        self.draw_speech(&self.pictures.sponsor, LAPPED, &[]);
        self.draw_continue();
    }

    pub(super) fn show_too_slow(&mut self) {
        self.draw_speaker(&self.pictures.sponsor, 497);
        self.draw_lines(TOO_SLOW, &[], 161, 168);
        self.draw_continue();
        self.computer.keyboard.set(keys::ENTER, false);
        self.show_screen();
        self.wait_for_popup();
    }

    //--- Messages -----------------------------------------------------------

    pub(super) fn show_notice(&mut self, text: &str) {
        self.screen.draw_box(110, 210, 428, 90);
        self.screen.write_centred(Font::BigSelected, text, 324, 230);
        self.screen.write(Font::SmallBright, "Press any key to continue.", 208, 271);
        self.show_screen();
        self.forget_keys();
        while self.last_key() == 0 {
            self.next_frame();
        }
        self.computer.keyboard.set(keys::F2, false);
        self.computer.keyboard.set(keys::F3, false);
        self.forget_keys();
    }

    /// While the colours of the menu go on. Returns the key.
    pub(super) fn wait_for_key(&mut self) -> usize {
        loop {
            self.next_frame();
            let key = self.last_key();
            if key != 0 {
                return key;
            }
        }
    }
}
