//! The fonts of the menus. Letters are ASCII; `ONE_POINT` only moves what follows it.

use super::pictures::Sheet;
use super::screen::Screen;

pub const ONE_POINT: char = '\u{FA}';
const LETTERS: usize = 96; // from the space on

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Font {
    BigSelected,
    Big,
    BigInactive,
    SmallBright,
    Small,
    SmallColoured,
    Medium, // has no small letters
}

const BIG_WIDTHS: [u8; LETTERS] = [
    20, 9, 14, 20, 21, 24, 21, 10, 12, 11, 16, 21, 9, 20, 8, 19, 21, 10, 20, 19, 20, 20, 19, 18, 19, 18, 8, 9, 16, 21, 16,
    15, //
    22, 22, 21, 20, 22, 19, 18, 22, 22, 10, 17, 21, 19, 27, 21, 22, 20, 22, 21, 20, 20, 22, 24, 31, 22, 23, 19, 12, 20, 12, 20,
    19, 9, 20, 18, 17, 18, 16, 15, 19, 18, 8, 14, 19, 16, 22, 18, 18, 16, 18, 18, 17, 16, 18, 19, 26, 18, 19, 16, 11, 6, 11, 15,
    20,
];
const SMALL_WIDTHS: [u8; LETTERS] = [
    10, 5, 8, 11, 11, 13, 11, 5, 6, 6, 9, 11, 5, 11, 4, 10, 11, 5, 9, 10, 10, 10, 10, 10, 10, 10, 4, 5, 9, 11, 8, 8, //
    12, 11, 11, 10, 11, 10, 10, 12, 11, 5, 9, 11, 10, 14, 11, 11, 10, 11, 11, 10, 10, 11, 12, 15, 11, 11, 10, 7, 10, 6, 10, 10,
    5, 11, 10, 9, 10, 9, 9, 10, 10, 5, 8, 10, 9, 12, 10, 10, 9, 10, 10, 9, 9, 10, 10, 14, 10, 10, 9, 7, 4, 7, 9, 11,
];
const MEDIUM_WIDTH: i32 = 9;
const DIGIT_WIDTHS: [i32; 10] = [13, 9, 13, 13, 13, 13, 13, 12, 13, 13]; // of the prices

impl Font {
    /// The number of the picture of a letter.
    fn number(self, letter: char) -> Option<usize> {
        let letter = if self == Font::Medium { letter.to_ascii_uppercase() } else { letter };
        (letter as usize).checked_sub(' ' as usize).filter(|number| *number < LETTERS)
    }

    fn width_of(self, letter: char) -> i32 {
        if letter == ONE_POINT {
            return 1;
        }
        self.number(letter).map_or(0, |number| match self {
            Font::BigSelected | Font::Big | Font::BigInactive => BIG_WIDTHS[number] as i32,
            Font::SmallBright | Font::Small | Font::SmallColoured => SMALL_WIDTHS[number] as i32,
            Font::Medium => MEDIUM_WIDTH,
        })
    }

    pub fn width(self, text: &str) -> i32 {
        text.chars().map(|letter| self.width_of(letter)).sum()
    }
}

impl Screen {
    fn letters_of(&self, font: Font) -> &'static Sheet {
        match font {
            Font::BigSelected => &self.pictures.big_selected,
            Font::Big => &self.pictures.big,
            Font::BigInactive => &self.pictures.big_inactive,
            Font::SmallBright => &self.pictures.small_bright,
            Font::Small => &self.pictures.small,
            Font::SmallColoured => &self.pictures.small_coloured,
            Font::Medium => &self.pictures.medium,
        }
    }

    /// Returns where the next letter would be.
    fn write_letter(&mut self, font: Font, letter: char, x: i32, y: i32) -> i32 {
        let letters = self.letters_of(font);
        if let Some(number) = font.number(letter).filter(|number| *number < letters.count()) {
            self.draw(letters.at(number), x, y);
        }
        x + font.width_of(letter)
    }

    pub fn write(&mut self, font: Font, text: &str, x: i32, y: i32) {
        text.chars().fold(x, |x, letter| self.write_letter(font, letter, x, y));
    }

    pub fn write_centred(&mut self, font: Font, text: &str, middle: i32, y: i32) {
        self.write(font, text, middle - font.width(text) / 2, y);
    }

    /// In the middle of an area. Half a point too much goes the other way than in `write_centred`.
    pub fn write_centred_in(&mut self, font: Font, text: &str, x: i32, width: i32, y: i32) {
        self.write(font, text, x + (width - font.width(text)) / 2, y);
    }

    /// Ends at `x`.
    pub fn write_left_of(&mut self, font: Font, text: &str, x: i32, y: i32) {
        self.write(font, text, x - font.width(text), y);
    }

    /// A small text in which `[` starts bright letters, `}` coloured and `{` normal ones.
    pub fn write_marked(&mut self, text: &str, x: i32, y: i32) {
        let (mut font, mut x) = (Font::Small, x);
        for letter in text.chars() {
            match letter {
                '[' => font = Font::SmallBright,
                '{' => font = Font::Small,
                '}' => font = Font::SmallColoured,
                _ => x = self.write_letter(font, letter, x, y),
            }
        }
    }

    /// In a font that has only digits and the dollar sign, in the middle of a place of the shop. The
    /// sign counts less for that than it takes.
    pub fn write_price(&mut self, price: i32, x: i32, y: i32) {
        const PLACE_WIDTH: i32 = 96;
        const DOLLAR_WIDTH: i32 = 16;
        const DOLLAR_WIDTH_TO_CENTRE: i32 = 11;
        let digits: Vec<_> =
            price.to_string().bytes().map(|digit| digit.wrapping_sub(b'0') as usize).filter(|digit| *digit < 10).collect();
        let width = DOLLAR_WIDTH_TO_CENTRE + digits.iter().map(|digit| DIGIT_WIDTHS[*digit]).sum::<i32>();
        let mut x = x + (PLACE_WIDTH - width) / 2;
        let letters = &self.pictures.price;
        self.draw_solid(letters.at(0), x, y);
        x += DOLLAR_WIDTH;
        for digit in digits {
            self.draw_solid(letters.at(digit + 1), x, y);
            x += DIGIT_WIDTHS[digit];
        }
    }
}
