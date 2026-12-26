//! The messages of a race: they fly in, wait for a key and fall apart.

use super::Scene;
use crate::computer::keys;
use crate::drawing::message::{Lines, Message};
use crate::race::sounds::{self, *};
use std::sync::Arc;

/// What closes a message.
#[derive(Clone, Copy, PartialEq)]
enum Waits {
    ForKey,
    ForAnswer, // the key Y ends the race
}

const PAUSED: Lines = ["", "", "", "     G A M E   P A U S E D !    ", "", "", "", "", "    PRESS ENTER TO CONTINUE     "];
const RACE_OVER: Lines = ["", "", "", "      R A C E    O V E R !      ", "", "", "", "", "    PRESS ENTER TO CONTINUE     "];
const ABORT: Lines = ["", "", "", "      A B O R T   R A C E !     ", "", "             Y / N              ", "", "", ""];
const WELCOME: Lines = [
    "     WELCOME TO DEATH RALLY!    ",
    "",
    " PRESS                          ",
    "    F1-INFO SCREEN              ",
    "     P-PAUSE                    ",
    "   TAB-TOGGLE STATUS BAR        ",
    "   ESC-ABORT RACE               ",
    "",
    "    PRESS ENTER TO CONTINUE     ",
];

impl Scene<'_> {
    /// Returns whether the player closes the message.
    fn read_keys(&mut self, waits: Waits, wants_help: &mut bool) -> bool {
        self.computer.press_keys_of_gamepad();
        let keyboard = &self.computer.keyboard;
        self.is_over |= waits == Waits::ForAnswer && keyboard.is_down(keys::Y);
        *wants_help |= keyboard.is_down(keys::F1);
        [keys::ENTER, keys::KEYPAD_ENTER, keys::Y, keys::N, keys::F1].into_iter().any(|key| keyboard.is_down(key))
    }

    fn show_pieces(&mut self, message: &mut Message) {
        self.memory.progress.pending_ticks = 0;
        self.memory.progress.ticks_to_simulate = 0;
        self.wait_for_step();
        let covered = message.show(self.computer.window.points_of_race());
        if let Some(modern) = &mut self.computer.window.modern {
            modern.message = Some(Arc::new(covered));
        }
    }

    fn ticks_of_picture(&self) -> i32 {
        self.memory.progress.pending_ticks.max(1)
    }

    fn play_hit(&mut self, number: i32) {
        self.computer.play(Sound::Play { channel: CHANNEL_HIT, number, volume: FULL_VOLUME, pitch: NORMAL_PITCH });
    }

    fn stop_hit(&mut self) {
        self.computer.play(Sound::Stop { channel: CHANNEL_HIT });
    }

    fn show_message(&mut self, lines: &Lines, waits: Waits) {
        let (drawing, computer) = (&self.drawing, &mut *self.computer);
        let random = &mut || computer.random.next_15_bits();
        let mut message = Message::new(&self.empty_message, &drawing.letters, lines, &drawing.frame, drawing.view.left, random);
        drawing.frame.copy_to(computer.window.points_of_race());
        self.show_modern_picture();
        self.stop_hit();
        self.play_hit(sounds::MONSTER);
        self.computer.keyboard.release_all();
        let (mut has_arrived, mut is_flying, mut ticks, mut wants_help) = (false, true, 1, false);
        loop {
            if has_arrived && is_flying {
                is_flying = false;
                self.stop_hit();
            }
            let is_closed = self.read_keys(waits, &mut wants_help);
            self.show_pieces(&mut message);
            has_arrived = message.fly_in(ticks);
            ticks = self.ticks_of_picture();
            if is_closed {
                break;
            }
        }
        self.computer.keyboard.release_all();
        self.computer.last_key(); // the results after the race would take the key that closed the message for theirs

        self.stop_hit();
        message.break_apart(&mut || self.computer.random.next_15_bits());
        self.play_hit(sounds::EXPLOSION);
        self.show_pieces(&mut message);
        while message.fall(ticks) {
            ticks = self.ticks_of_picture();
            self.show_pieces(&mut message);
        }
        self.stop_hit();
        self.restart_ticks();
        if wants_help {
            self.computer.keyboard.set(keys::F1, true); // for the loop of the race
        }
    }

    pub(super) fn show_paused(&mut self) {
        self.show_message(&PAUSED, Waits::ForKey);
    }

    pub(super) fn show_race_over(&mut self) {
        self.show_message(&RACE_OVER, Waits::ForKey);
    }

    pub(super) fn show_welcome(&mut self) {
        self.show_message(&WELCOME, Waits::ForKey);
    }

    /// The race is over afterwards if the player wants to leave.
    pub(super) fn show_question_to_abort(&mut self) {
        self.show_message(&ABORT, Waits::ForAnswer);
    }
}
