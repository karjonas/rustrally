//! A message that flies in in small pieces and falls apart again. What it waits for is in
//! messages.rs.

use super::frame::{Frame, Letters, VIEW_HEIGHT, VIEW_WIDTH, WINDOW_SIZE};

pub const MESSAGE_LINES: usize = 9; // of 32 characters
pub type Lines = [&'static str; MESSAGE_LINES];

const WIDTH: i32 = 204;
const HEIGHT: i32 = 76;
pub const POPUP_SIZE: usize = (WIDTH * HEIGHT) as usize;
const X: i32 = 57; // with half of the status bar more
const Y: i32 = 64;

const PIECE: i32 = 4;
const ROWS: i32 = HEIGHT / PIECE;
pub const PIECES: usize = (WIDTH / PIECE * ROWS) as usize;
const PIECES_PER_PICTURE: usize = 19;
const FLIGHT_TICKS: i32 = 70;
const START_PLACES: usize = 100;
const LAST_X: i32 = VIEW_WIDTH - PIECE;
const LAST_Y: i32 = VIEW_HEIGHT - PIECE;

const ONE: i32 = 0x10000; // positions and speeds have 16 bits of fraction
const GRAVITY: i32 = 13107;

/// They are ordered by columns.
#[derive(Clone, Copy, Default)]
struct Piece {
    x: i32,
    y: i32,
    speed_x: i32,
    speed_y: i32,
    age: Option<i32>, // none before it has left
}

pub struct Message {
    popup: Vec<u8>,
    background: Vec<u8>,
    picture: Vec<u8>,
    covered: Vec<bool>, // by its pieces
    pieces: Vec<Piece>,
    start_places: [i32; START_PLACES],
    left: i32,
}

/// Where a piece is in the message.
fn column_of(piece: usize) -> i32 {
    piece as i32 / ROWS * PIECE
}

fn row_of(piece: usize) -> i32 {
    piece as i32 % ROWS * PIECE
}

impl Message {
    /// `left` is where the track begins.
    pub fn new(
        empty: &[u8],
        letters: &Letters,
        lines: &Lines,
        frame: &Frame,
        left: i32,
        random: &mut dyn FnMut() -> i32,
    ) -> Message {
        let mut popup = empty.to_vec();
        for (line, y) in lines.iter().zip((6..).step_by(8)) {
            letters.write(&mut popup, WIDTH as usize, line.as_bytes(), 6, y);
        }
        let mut background = vec![0; WINDOW_SIZE];
        frame.copy_to(&mut background);
        Message {
            popup,
            picture: background.clone(),
            background,
            covered: vec![false; WINDOW_SIZE],
            pieces: vec![Piece::default(); PIECES],
            start_places: std::array::from_fn(|_| random() % LAST_X),
            left,
        }
    }

    /// Returns which points belong to the message.
    pub fn show(&mut self, window: &mut [u8]) -> Vec<bool> {
        window.copy_from_slice(&self.picture);
        self.picture.copy_from_slice(&self.background);
        std::mem::replace(&mut self.covered, vec![false; WINDOW_SIZE])
    }

    fn draw_piece(&mut self, number: usize) {
        let x = (self.pieces[number].x + ONE / 2) >> 16;
        let y = (self.pieces[number].y + ONE / 2) >> 16;
        if !(0..=LAST_X).contains(&x) || !(0..=LAST_Y).contains(&y) {
            return;
        }
        for line in 0..PIECE {
            let to = (VIEW_WIDTH * (y + line) + x) as usize;
            let from = (WIDTH * (row_of(number) + line) + column_of(number)) as usize;
            self.covered[to..to + PIECE as usize].fill(true);
            self.picture[to..to + PIECE as usize].copy_from_slice(&self.popup[from..from + PIECE as usize]);
        }
    }

    /// From a random place at the bottom to its place in the message.
    fn launch(&mut self, number: usize) {
        let (x, y) = (self.start_places[number % START_PLACES] * ONE, LAST_Y * ONE);
        self.pieces[number] = Piece {
            x,
            y,
            speed_x: ((self.left / 2 + column_of(number) + X) * ONE - x) / FLIGHT_TICKS,
            speed_y: ((row_of(number) + Y) * ONE - y) / FLIGHT_TICKS,
            age: Some(0),
        };
    }

    /// Returns whether all have arrived.
    pub fn fly_in(&mut self, ticks: i32) -> bool {
        let (mut arrived, mut launched) = (0, 0);
        for i in 0..PIECES {
            let piece = &mut self.pieces[i];
            let Some(age) = piece.age else {
                if launched < PIECES_PER_PICTURE {
                    self.launch(i);
                }
                launched += 1;
                continue;
            };
            let step = ticks.min(FLIGHT_TICKS - age);
            piece.x += step * piece.speed_x;
            piece.y += step * piece.speed_y;
            piece.age = Some(age + step);
            arrived += (age + step == FLIGHT_TICKS) as usize;
            self.draw_piece(i);
        }
        arrived >= PIECES - 1
    }

    /// The middle of the message is thrown higher than the sides.
    pub fn break_apart(&mut self, random: &mut dyn FnMut() -> i32) {
        for (i, piece) in self.pieces.iter_mut().enumerate() {
            let column = column_of(i);
            let from_side = if column < WIDTH / 2 { column } else { WIDTH - 1 - column };
            piece.speed_y = (random() % 3 - from_side / 25) * ONE;
            piece.speed_x = (random() % 4 - 2) * ONE;
        }
    }

    /// Returns whether some are still to be seen.
    pub fn fall(&mut self, ticks: i32) -> bool {
        let mut is_any_left = false;
        for i in 0..PIECES {
            let piece = &mut self.pieces[i];
            if piece.age.is_none() {
                continue;
            }
            piece.speed_y += ticks * GRAVITY;
            piece.x += ticks * piece.speed_x;
            piece.y += ticks * piece.speed_y;
            if piece.x <= 0 || piece.x >= LAST_X * ONE {
                piece.x = piece.x.clamp(0, LAST_X * ONE);
                piece.speed_x = -piece.speed_x;
            }
            if (piece.y + ONE / 2) >> 16 <= LAST_Y {
                self.draw_piece(i);
                is_any_left = true;
            }
        }
        is_any_left
    }
}
