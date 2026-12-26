//! The news below the menus. True Tom has some after each race.

use super::Menus;
use super::screen::{HEIGHT, Screen, WIDTH};
use super::text::Font;
use crate::NAME;
use std::borrow::Cow;
use std::collections::VecDeque;

const LINES: usize = 6;

const TALES: [[&str; 4]; 19] = [
    [
        "This is it. Here. Now. In Death Rally, where life is short and hot,",
        "fast and deadly. The race is on. Watch the road. Hear the",
        "rumble. Wanna play it sweet or play it dirty, by the rules or",
        "fry the rules, there's only one way to do it, play to win.",
    ],
    [
        "Ride your machine, your motor-war-chariot. Go for that Grail.",
        "Only one can be the king of the race, the fastest man on the",
        "track, the number one. And there are plenty of takers. Gas is",
        "the only pedal. Floor it. You have been warned.",
    ],
    [
        "Perk up. This is a free newsflash. I am True Tom Rhymer, and I",
        "know the road. I got petrol in my veins, I got wind in my engine-",
        "oiled hair. I've been where you are now, hotshot, thunderboy,",
        "youngblood. I've been farther down the road than you'll ever get.",
    ],
    [
        "Listen. This is True Tom talking. I speak to you through the",
        "mystic ring-shapes of your wheels. A genie in a bottle, I sing",
        "to you from that beer bottle, half drank, on the side of the",
        "road. Smell my sweat in the reek and excitement of petrol pumps.",
    ],
    [
        "Listen. This is True Tom talking. Hear me groan mantras and",
        "mysteries over the roar and rumble of boastful motor monsters.",
        "I am the man in the machine, the guru of cars, the rocket petrol",
        "daddy. I know that twisted road. Listen close. I tell no lies.",
    ],
    [
        "Are you ready for the ride, magical and mysterious? A long long",
        "way down the yellow brick road? Through zillions miles of",
        "blitzkrieg battle, prolonged and blazing? Trailblaze through the",
        "multitude of unknown uphill struggles the road sends your way.",
    ],
    [
        "That junk of yours is no juggernaut, she won't hold, she won't",
        "take you all the way, half the way. You need to gear up, to",
        "upgrade, make headlong headway, strive to stride, stride to strive,",
        "evolve, improve, better, best. Buy and be one shining perfection.",
    ],
    [
        "Ride that whirlwind. Put some heavy-metal to the pedal, put that",
        "hammer down, and aim your nose towards that myth-shrouded final",
        "challenge. The Adversary awaits. Here you come now, there's no",
        "turning back now. True Tom can see you coming. I tell no lies.",
    ],
    [
        "This is how it goes. You are driving. You are saying, 'Hang on",
        "baby, this is what I do.' It's doable, all right? Winnable. And the",
        "bullets take the sky, like clouds of locusts. The end is nigh.",
        "Race over, get it? Budda budda budda. You have been warned.",
    ],
    [
        "This is how it goes. All you can see from the rear mirror is",
        "rocket fume, and you know there isn't that much smoke in the",
        "whole burning hell. And your engine, it screams and moans like a",
        "banshee. Death is coming, death is coming, that's what it's saying.",
    ],
    [
        "This is how it goes. Your heart pumps that winning beat. This is",
        "race time, real time. And your brakes are gone. Don't miss them,",
        "don't care. Gas is the only pedal. Floor it; did long time ago.",
        "See the lap of honor, bullets turned into confetti. Win, win, win!",
    ],
    [
        "Through the hot rod road-hell purgatory, where motor souls",
        "scream and way-tired wheels burn. To the final challenge.",
        "There awaits the demon king of the race. The flame-crowned demon",
        "king. The Adversary. Fear him. Listen to True Tom. I tell no lies.",
    ],
    [
        "Listen. This is True Tom talking. Once, I tried to prove my gas-",
        "pedal mettle in a race against the Adversary. I lost. Only once did",
        "I hear him speak. It was when he raised his fire-crowned head, and",
        "said, 'Racer boy, now I'm going to mow you dead.'",
    ],
    [
        "Listen. This is True Tom Talking. Yes, I speak to you now from my",
        "car-coffin grave. It was the Adversary that put me here, the",
        "demon king of the race. You would do well to fear him. I tell no",
        "lies. I know, True Tom does. Listen, and listen close. Fear him.",
    ],
    [
        "Body and soul; yin and yang. You, my roadward apprentice, are the",
        "soul in this exponentially accelerating equation. Your vehicle is",
        "the body. Can you feel the precious equilibrium slipping and tail-",
        "sliding from your control? Don't lose it now, stay tuned: race time!",
    ],
    [
        "Those other wannabe victory hounds are just taillights blazing",
        "away in the far horizon. Gone daddy gone! Not enough juice, not",
        "enough potential power in your engine box. True Tom too, has been",
        "in the same fix you are now, oh yeah. Shoot 'em down.",
    ],
    [
        "You wanna know if it's safe. Listen to True Tom, this is the score.",
        "Things can get out of hand real speedy like. I'm talking 'bout the",
        "world lighting up shining blast white and then nothing, I'm talking",
        "'bout going out in a blaze of glory. You have been warned.",
    ],
    [
        "So jealousy burns you like a diesel engine inside, you want that",
        "road all to yourself? The black cat of bad luck haunts you? Jinx",
        "those rival wheels so they'll reap only burning engine death, and",
        "the road is all yours. But beware, the road can be a fickle lover.",
    ],
    [
        "So my baby walked when I bought me a new set of wheels instead",
        "of a wedding ring. Any regrets? For a while there, but now all",
        "bitter regrets are in the past, blurred sweet streetlights speeding",
        "past, fast. The rush, the high, Death Rally! Drive it. Love it.",
    ],
];

#[derive(Default)]
pub struct News {
    lines: VecDeque<(Font, Cow<'static, str>)>,
    is_told: [bool; TALES.len()],
}

impl News {
    pub fn add(&mut self, font: Font, text: impl Into<Cow<'static, str>>) {
        if self.lines.len() == LINES {
            self.lines.pop_front();
        }
        self.lines.push_back((font, text.into()));
    }

    /// With an empty line before and after it.
    pub fn add_story(&mut self, lines: &[&'static str; 4]) {
        self.add(Font::SmallBright, "");
        lines.iter().for_each(|line| self.add(Font::Small, *line));
        self.add(Font::SmallBright, "");
    }

    /// None of them comes again before all were told.
    fn tell(&mut self, random: &mut dyn FnMut() -> i32) {
        let tale = loop {
            let tale = random() as usize % TALES.len();
            if !self.is_told[tale] {
                break tale;
            }
        };
        self.is_told[tale] = true;
        self.add_story(&TALES[tale]);
        if self.is_told == [true; _] {
            self.is_told = [false; _];
        }
    }
}

impl Screen {
    /// The lines above and below the news, with the background between them.
    fn draw_news_area(&mut self) {
        const Y: i32 = 371;
        const AREA_HEIGHT: i32 = HEIGHT - Y;
        let line = self.pictures.news_line.at(0);
        self.clear(2, Y - 4, WIDTH - 7, AREA_HEIGHT);
        self.draw(line, 0, Y + 1);
        self.draw(line, 0, Y + AREA_HEIGHT - 9);
    }

    pub fn draw_news(&mut self, news: &News) {
        self.clear_lines(380, 89);
        for ((font, text), line) in news.lines.iter().zip(0..) {
            self.write(*font, text, 12, 378 + 15 * line);
        }
    }

    pub fn draw_news_with_lines(&mut self, news: &News) {
        self.draw_news_area();
        self.draw_news(news);
    }
}

impl Menus {
    pub(super) fn start_news(&mut self) {
        let version = self.computer.system.version();
        self.news.add(Font::Small, "");
        self.news.add(Font::Small, "      Welcome to Death Rally - (c) Remedy Entertainment");
        self.news.add(Font::Small, format!("   {NAME} {version} - github.com/karjonas/rustrally"));
        self.news.add(Font::Small, "");
        self.news.add(Font::Small, "Use arrow keys to change selection and press enter to confirm.");
    }

    pub(super) fn add_tale(&mut self) {
        self.news.tell(&mut || self.computer.random.number());
    }

    pub(super) fn draw_news(&mut self) {
        self.screen.draw_news_with_lines(&self.news);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tale_is_told_once() {
        let mut news = News::default();
        let mut number = 0;
        let mut random = || {
            number += 7;
            number
        };
        for told in 1..TALES.len() {
            news.tell(&mut random);
            assert_eq!((news.is_told.iter().filter(|is_told| **is_told).count(), news.lines.len()), (told, LINES));
        }
        news.tell(&mut random);
        assert_eq!(news.is_told, [false; _]);
    }
}
