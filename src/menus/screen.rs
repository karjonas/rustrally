//! Drawing in the menus: pictures, boxes and frames. What is drawn is seen once it is shown.

use super::pictures::{Picture, Pictures, Sheet};

pub const WIDTH: i32 = 640;
pub const HEIGHT: i32 = 480;
pub const SIZE: usize = (WIDTH * HEIGHT) as usize;

pub const BOX_COLOUR: u8 = 0xC4;
const FRAME_COLOUR: u8 = 22;

#[derive(Clone)]
pub struct Screen {
    pub points: Vec<u8>,
    pub pictures: &'static Pictures,
}

/// What is visible of a row or a column.
fn visible(start: i32, size: i32, end: i32) -> std::ops::Range<usize> {
    let first = start.clamp(0, end);
    first as usize..(start + size).clamp(first, end) as usize
}

impl Screen {
    pub fn new(pictures: &'static Pictures) -> Screen {
        Screen { points: vec![0; SIZE], pictures }
    }

    /// The visible points of one line of an area, and how many are left out at the left.
    fn line(&mut self, x: i32, y: i32, width: i32) -> (&mut [u8], usize) {
        let columns = if (0..HEIGHT).contains(&y) { visible(x, width, WIDTH) } else { 0..0 };
        let left_out = (-x).clamp(0, width.max(0)) as usize;
        let start = (WIDTH * y.clamp(0, HEIGHT - 1)) as usize;
        (&mut self.points[start + columns.start..start + columns.end], left_out)
    }

    //--- Pictures -----------------------------------------------------------

    /// Colour 0 is transparent.
    pub fn draw(&mut self, picture: Picture, x: i32, y: i32) {
        for (from, y) in picture.points.chunks(picture.width).zip(y..) {
            let (to, left_out) = self.line(x, y, picture.width as i32);
            for (to, point) in to.iter_mut().zip(from.iter().skip(left_out)) {
                if *point != 0 {
                    *to = *point;
                }
            }
        }
    }

    pub fn draw_solid(&mut self, picture: Picture, x: i32, y: i32) {
        for (from, y) in picture.points.chunks(picture.width).zip(y..) {
            let (to, left_out) = self.line(x, y, picture.width as i32);
            let end = left_out + to.len();
            to.copy_from_slice(&from[left_out..end]);
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, width: i32, height: i32, colour: u8) {
        for y in y..y + height {
            self.line(x, y, width).0.fill(colour);
        }
    }

    /// Every second point of an area gets the colour of the boxes.
    pub fn dim(&mut self, x: i32, y: i32, width: i32, height: i32) {
        for line in 0..height {
            for column in (line % 2..width).step_by(2) {
                self.fill(x + column, y + line, 1, 1, BOX_COLOUR);
            }
        }
    }

    /// Puts back the background of the menus.
    pub fn clear(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let background = self.pictures.background.at(0).points;
        for y in visible(y, height, HEIGHT) {
            let line = WIDTH as usize * y;
            let columns = visible(x, width, WIDTH);
            let points = line + columns.start..line + columns.end;
            self.points[points.clone()].copy_from_slice(&background[points]);
        }
    }

    pub fn clear_lines(&mut self, y: i32, height: i32) {
        self.clear(0, y, WIDTH, height);
    }

    pub fn clear_all(&mut self) {
        self.clear_lines(0, HEIGHT);
    }

    //--- Boxes and frames ---------------------------------------------------

    pub fn draw_box(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.draw_box_with(&self.pictures.active_corners, 7, x, y, width, height);
    }

    /// Of a menu below another one.
    pub fn draw_inactive_box(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.draw_box_with(&self.pictures.corners, 4, x, y, width, height);
    }

    fn draw_box_with(&mut self, corners: &Sheet, colour: u8, x: i32, y: i32, width: i32, height: i32) {
        const CORNER_WIDTH: i32 = 32;
        const CORNER_HEIGHT: i32 = 20;
        let (right, bottom) = (x + width - CORNER_WIDTH, y + height - CORNER_HEIGHT);
        self.fill(x + 2, y + 2, width - 6, height - 8, BOX_COLOUR);
        for (number, (x, y)) in [(x, y), (right, y), (x, bottom), (right, bottom)].into_iter().enumerate() {
            self.draw(corners.at(number), x, y);
        }
        let (line_width, line_height) = (width - 2 * CORNER_WIDTH, height - 2 * CORNER_HEIGHT);
        self.fill(x + CORNER_WIDTH, y + 1, line_width, 1, colour);
        self.fill(x + CORNER_WIDTH, y + height - 7, line_width, 1, colour);
        self.fill(x + 1, y + CORNER_HEIGHT, 1, line_height, colour);
        self.fill(x + width - 5, y + CORNER_HEIGHT, 1, line_height, colour);
    }

    /// Around what is selected.
    pub fn draw_frame(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.draw_frame_with(x, y, width, height, CORNER);
    }

    /// With flatter corners.
    pub fn draw_low_frame(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.draw_frame_with(x, y, width, height, CORNER / 2);
    }

    fn draw_frame_with(&mut self, x: i32, y: i32, width: i32, height: i32, corner_height: i32) {
        let corners = &self.pictures.frame_corners;
        let (right, bottom) = (x + width - CORNER, y + height - corner_height);
        for (number, (x, y)) in [(x, y), (right, y), (x, bottom), (right, bottom)].into_iter().enumerate() {
            // Of the lower corners a low frame uses only the lower half.
            let first = if number < 2 { 0 } else { CORNER - corner_height };
            self.draw(corners.at(number).lines(first as usize, corner_height as usize), x, y);
        }
        self.fill(x + CORNER, y + 2, width - 2 * CORNER, 1, FRAME_COLOUR);
        self.fill(x + CORNER, y + height - 3, width - 2 * CORNER, 1, FRAME_COLOUR);
        self.fill(x + 2, y + CORNER, 1, height - 2 * CORNER, FRAME_COLOUR);
        self.fill(x + width - 3, y + CORNER, 1, height - 2 * CORNER, FRAME_COLOUR);
    }

    pub fn erase_frame(&mut self, x: i32, y: i32, width: i32, height: i32) {
        const THICKNESS: i32 = 5;
        self.clear(x, y, width, THICKNESS);
        self.clear(x, y + height - THICKNESS, width, THICKNESS);
        self.clear(x, y, THICKNESS, height);
        self.clear(x + width - THICKNESS, y, THICKNESS, height);
    }
}

const CORNER: i32 = 24;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_on_the_screen_is_visible() {
        assert_eq!(visible(-5, 10, 100), 0..5);
        assert_eq!(visible(95, 10, 100), 95..100);
        assert_eq!(visible(-20, 10, 100), 0..0);
        assert_eq!(visible(120, 10, 100), 100..100);
        assert_eq!(visible(3, -4, 100), 3..3);
    }
}
