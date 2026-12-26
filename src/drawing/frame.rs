//! The picture of a race before it is shown: 320x200 points inside lines of 512, so that what sticks
//! out to the left or right needs no clipping. Like in the original, what sticks out further appears
//! at the other side, a line higher or lower.

pub const VIEW_WIDTH: i32 = 320;
pub const VIEW_HEIGHT: i32 = 200;
pub const WINDOW_SIZE: usize = (VIEW_WIDTH * VIEW_HEIGHT) as usize;
const MARGIN: i32 = 96;

/// One of many pictures of the same size. The last one if there are not so many.
pub fn nth(pictures: &[u8], size: usize, number: i32) -> &[u8] {
    let last = (pictures.len() / size).saturating_sub(1);
    let start = size * (number.max(0) as usize).min(last);
    &pictures[start..start + size]
}

#[derive(Clone)]
pub struct Frame {
    points: Vec<u8>, // with a line more at the top and at the bottom
    width: i32,
    pub first_line_of_triangles: i32,
}

impl Default for Frame {
    fn default() -> Frame {
        Frame { first_line_of_triangles: 1, ..Frame::modern(VIEW_WIDTH) }
    }
}

impl Frame {
    /// The original always has `VIEW_WIDTH`, and forgets the scenery in its first line.
    pub fn modern(width: i32) -> Frame {
        let points = vec![0; ((width + 2 * MARGIN) * (VIEW_HEIGHT + 2)) as usize];
        Frame { points, width, first_line_of_triangles: 0 }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    /// From one line to the next.
    pub fn pitch(&self) -> i32 {
        self.width + 2 * MARGIN
    }

    fn offset(&self, x: i32, y: i32) -> usize {
        (self.pitch() * (y + 1) + MARGIN + x) as usize
    }

    pub fn row(&self, x: i32, y: i32, width: i32) -> &[u8] {
        let start = self.offset(x, y);
        &self.points[start..start + width as usize]
    }

    pub fn row_mut(&mut self, x: i32, y: i32, width: i32) -> &mut [u8] {
        let start = self.offset(x, y);
        &mut self.points[start..start + width as usize]
    }

    /// Colour 0 is transparent. Lines above or below the view are left out.
    pub fn draw(&mut self, picture: &[u8], width: i32, height: i32, x: i32, y: i32) {
        for (line, y) in picture.chunks_exact(width as usize).zip(y..y + height) {
            if !(0..VIEW_HEIGHT).contains(&y) {
                continue;
            }
            for (point, colour) in self.row_mut(x, y, width).iter_mut().zip(line) {
                if *colour != 0 {
                    *point = *colour;
                }
            }
        }
    }

    /// How many points the picture has, and how many of them something covered since `under`.
    pub fn covered(&self, under: &Frame, picture: &[u8], width: i32, height: i32, x: i32, y: i32) -> (usize, usize) {
        let (mut points, mut covered) = (0, 0);
        for (line, y) in picture.chunks_exact(width as usize).zip(y..y + height) {
            if !(0..VIEW_HEIGHT).contains(&y) {
                continue;
            }
            let start = self.offset(x, y);
            for (column, _) in line.iter().enumerate().filter(|(_, colour)| **colour != 0) {
                points += 1;
                covered += (self.points[start + column] != under.points[start + column]) as usize;
            }
        }
        (points, covered)
    }

    /// Nothing is transparent.
    pub fn copy(&mut self, picture: &[u8], width: i32, height: i32, x: i32, y: i32) {
        for (line, y) in picture.chunks_exact(width as usize).zip(y..y + height) {
            if (0..VIEW_HEIGHT).contains(&y) {
                self.row_mut(x, y, width).copy_from_slice(line);
            }
        }
    }

    /// Small pictures disappear as soon as they touch the border of the view. Returns whether this
    /// one was drawn.
    pub fn draw_whole(&mut self, picture: &[u8], size: i32, x: i32, y: i32) -> bool {
        let is_inside = x >= 0 && x + size < self.width && y >= 0 && y + size < VIEW_HEIGHT;
        if is_inside {
            self.draw(picture, size, size, x, y);
        }
        is_inside
    }

    pub fn write(&mut self, letters: &Letters, text: &[u8], x: i32, y: i32) {
        for (letter, x) in text.iter().zip((x..).step_by(LETTER as usize)) {
            if let Some(picture) = letters.picture(*letter) {
                self.draw(picture, LETTER, LETTER, x, y);
            }
        }
    }

    pub fn copy_to(&self, window: &mut [u8]) {
        for (line, y) in window.chunks_exact_mut(self.width as usize).zip(0..VIEW_HEIGHT) {
            line.copy_from_slice(self.row(0, y, self.width));
        }
    }
}

//--- Letters ----------------------------------------------------------------

/// They are 6x6 points.
pub const LETTER: i32 = 6;
pub const LETTER_SIZE: usize = (LETTER * LETTER) as usize;

#[derive(Default)]
pub struct Letters {
    pub pictures: Vec<u8>, // from the space on, in the order of ASCII
}

impl Letters {
    fn picture(&self, letter: u8) -> Option<&[u8]> {
        self.pictures.chunks_exact(LETTER_SIZE).nth(letter.checked_sub(b' ')? as usize)
    }

    pub fn digits(&self) -> &[u8] {
        &self.pictures[LETTER_SIZE * (b'0' - b' ') as usize..]
    }

    /// On any picture, where there is room for the text.
    pub fn write(&self, picture: &mut [u8], width: usize, text: &[u8], x: usize, y: usize) {
        for (i, letter) in text.iter().enumerate() {
            for (j, colour) in self.picture(*letter).unwrap_or_default().iter().enumerate() {
                if *colour != 0 {
                    let (row, column) = (j / LETTER as usize, j % LETTER as usize);
                    picture[width * (y + row) + x + LETTER as usize * i + column] = *colour;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_covered_picture_is_counted() {
        let mut frame = Frame::modern(16);
        let car = [0, 5, 5, 0].repeat(4);
        frame.draw(&car, 4, 4, 2, 3);
        let under = frame.clone();
        frame.copy(&[9; 8], 8, 1, 0, 4); // a roof over a line of the car
        assert_eq!(frame.covered(&under, &car, 4, 4, 2, 3), (8, 2));
    }
}
