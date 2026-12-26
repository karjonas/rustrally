//! The logo of Rust Rally: RUST RALLY in a black band between two glowing lines, in the style of the menus of the
//! original game but drawn here, so that it needs none of its files. The letters are those of a font, such as Open
//! Sans Bold (assets/fonts), stretched and slanted, from orange to white, with streaks behind them. The launcher
//! shows it, and `examples/files.rs logo` saves it.

use fontdue::Font;

pub const WIDTH: usize = 640;
pub const HIGH: usize = 70; // as the band of the title of the menus
pub type Rgb = [u8; 3];

const TOP: usize = 14; // of the letters
const LETTERS_HIGH: usize = 46;
const SLANT: f32 = 0.39; // to the right for each row up
const STRETCH: f32 = 1.25; // wider than the font, if they fit
const MOST_WIDE: f32 = 580.0;
/// The rows of the lines and how bright they are: each has two bright rows with darker ones around them.
const LINES: [(usize, f32); 10] =
    [(2, 0.55), (3, 1.0), (4, 0.7), (5, 1.0), (6, 0.55), (64, 0.55), (65, 1.0), (66, 0.7), (67, 1.0), (68, 0.55)];
/// How far from the middle, in widths of the logo, the lines fade to black.
const LINE_LENGTH: f32 = 0.8;

/// From black through orange to white, `level` from 0 to 1.
fn glow(level: f32) -> Rgb {
    const RAMP: [[f32; 3]; 6] =
        [[0.0; 3], [90.0, 14.0, 0.0], [170.0, 62.0, 10.0], [226.0, 142.0, 58.0], [248.0, 202.0, 142.0], [248.0; 3]];
    let place = level.clamp(0.0, 1.0) * (RAMP.len() - 1) as f32;
    let (step, mix) = ((place as usize).min(RAMP.len() - 2), place - (place as usize).min(RAMP.len() - 2) as f32);
    std::array::from_fn(|part| (RAMP[step][part] + (RAMP[step + 1][part] - RAMP[step][part]) * mix) as u8)
}

/// The colour of the letters in a row of them: orange at the top, white from the middle down.
fn colour_of_letters(row: usize) -> Rgb {
    let height = row as f32 / (LETTERS_HIGH - 1) as f32;
    glow(0.55 + 0.45 * (height / 0.45).min(1.0))
}

/// `WIDTH` × `HIGH` points of the letters and their streaks, and the lines, which go on beside them.
pub struct Logo {
    letters: Vec<Rgb>,
}

impl Logo {
    /// With the letters of a bold font.
    pub fn new(font: &Font) -> Logo {
        let mut letters = vec![[0; 3]; WIDTH * HIGH];
        let (cover, width) = cover_of_letters(font, "RUST RALLY");
        let left = ((WIDTH - width) / 2 + 10).min(WIDTH - width);
        // The streaks: the same for a row, of a strength that changes from row to row.
        let mut seed: u32 = 7;
        let mut strength = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            0.35 + 0.65 * ((seed >> 16) & 0x7fff) as f32 / 32767.0
        };
        for row in 0..LETTERS_HIGH {
            let y = TOP + row;
            let strength = strength();
            let line = &cover[row * width..(row + 1) * width];
            // To the left of each letter, as far as the one before it: further from the first one.
            let mut is_first = true;
            for x in (0..width).filter(|x| line[*x] > 0.5 && (*x == 0 || line[x - 1] <= 0.5)) {
                let length = if is_first { 70.0 } else { 40.0 } * strength;
                is_first = false;
                let start = left + x;
                for step in (1..length as usize).take_while(|step| *step <= start && (*step > x || line[x - step] <= 0.5)) {
                    letters[y * WIDTH + start - step] = glow(0.6 * strength * (1.0 - step as f32 / length));
                }
            }
            let colour = colour_of_letters(row);
            for (x, cover) in line.iter().enumerate().filter(|(_, cover)| **cover > 0.0) {
                let point = &mut letters[y * WIDTH + left + x];
                *point =
                    std::array::from_fn(|part| (point[part] as f32 + (colour[part] as f32 - point[part] as f32) * cover) as u8);
            }
        }
        Logo { letters }
    }

    /// Also left and right of the logo, `x` from its left edge, where only the lines go on.
    pub fn colour(&self, x: isize, y: usize) -> Rgb {
        if let Some((_, brightness)) = LINES.iter().find(|(row, _)| *row == y) {
            let from_middle = (x as f32 + 0.5 - WIDTH as f32 / 2.0).abs() / WIDTH as f32;
            return glow(brightness * (1.0 - from_middle / LINE_LENGTH).max(0.0));
        }
        match x {
            0..640 if y < HIGH => self.letters[y * WIDTH + x as usize],
            _ => [0; 3],
        }
    }

    /// As a picture of `WIDTH` × `HIGH` points.
    pub fn picture(&self) -> Vec<Rgb> {
        (0..HIGH).flat_map(|y| (0..WIDTH as isize).map(move |x| self.colour(x, y))).collect()
    }
}

/// How much of each point the letters cover, `width` points in a row: slanted, stretched and `LETTERS_HIGH` high.
fn cover_of_letters(font: &Font, text: &str) -> (Vec<f32>, usize) {
    const SIZE: f32 = 160.0;
    // As large as needed, from the top of the capitals to the baseline.
    let ascent = font.metrics('H', SIZE).height as isize;
    let (mut pen, mut previous) = (0.0, None);
    let mut glyphs = Vec::new();
    for letter in text.chars() {
        if let Some(previous) = previous {
            pen += font.horizontal_kern(previous, letter, SIZE).unwrap_or(0.0);
        }
        let (metrics, cover) = font.rasterize(letter, SIZE);
        glyphs.push(((pen + metrics.xmin as f32).round() as isize, metrics, cover));
        pen += metrics.advance_width;
        previous = Some(letter);
    }
    let left = glyphs.iter().map(|(x, _, _)| *x).min().unwrap_or(0);
    let right = glyphs.iter().map(|(x, metrics, _)| x + metrics.width as isize).max().unwrap_or(1);
    let (big_width, big_height) = ((right - left) as usize, ascent as usize);
    let mut big = vec![0u8; big_width * big_height];
    for (x, metrics, cover) in &glyphs {
        let top = ascent - metrics.height as isize - metrics.ymin as isize;
        for (row, line) in cover.chunks_exact(metrics.width.max(1)).enumerate() {
            for (column, cover) in line.iter().enumerate() {
                let (x, y) = (x - left + column as isize, top + row as isize);
                if (0..big_height as isize).contains(&y) && (0..big_width as isize).contains(&x) {
                    let point = &mut big[y as usize * big_width + x as usize];
                    *point = (*point).max(*cover);
                }
            }
        }
    }
    // Smaller, with 4 × 4 samples in each point.
    let high = LETTERS_HIGH as f32;
    let wide = (big_width as f32 * high / big_height as f32 * STRETCH).min(MOST_WIDE - SLANT * high);
    let width = (wide + SLANT * high).ceil() as usize + 1;
    let mut small = vec![0.0; width * LETTERS_HIGH];
    for y in 0..LETTERS_HIGH {
        for x in 0..width {
            let mut sum = 0.0;
            for sample in 0..16 {
                let sample_y = y as f32 + (sample / 4) as f32 * 0.25 + 0.125;
                let sample_x = x as f32 + (sample % 4) as f32 * 0.25 + 0.125 - SLANT * (high - sample_y);
                let (big_x, big_y) = (sample_x / wide * big_width as f32, sample_y / high * big_height as f32);
                if big_x >= 0.0 && (big_x as usize) < big_width && (big_y as usize) < big_height {
                    sum += big[big_y as usize * big_width + big_x as usize] as f32 / 255.0;
                }
            }
            small[y * width + x] = sum / 16.0;
        }
    }
    (small, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Font {
        Font::from_bytes(&include_bytes!("../assets/fonts/OpenSans-Bold.ttf")[..], Default::default()).unwrap()
    }

    #[test]
    fn the_letters_are_slanted_and_fit() {
        let (cover, width) = cover_of_letters(&font(), "RUST RALLY");
        assert!((400..=MOST_WIDE as usize + 2).contains(&width), "{width}");
        let first = |row: usize| cover[row * width..(row + 1) * width].iter().position(|cover| *cover > 0.5).unwrap();
        // The R leans to the right like the letters of the menus.
        let lean = (first(LETTERS_HIGH - 1) as f32 - first(0) as f32) / (LETTERS_HIGH - 1) as f32;
        assert!((lean + SLANT).abs() < 0.1, "{lean}");
        assert!(cover.iter().all(|cover| (0.0..=1.0).contains(cover)));
    }

    #[test]
    fn the_lines_glow_in_the_middle_and_go_on_beside_it() {
        let logo = Logo::new(&font());
        assert!(logo.colour(320, 3).iter().all(|part| *part >= 245), "white in the middle");
        let [red, green, _] = logo.colour(0, 3);
        assert!(red > 100 && green < red, "orange at the edge");
        assert_ne!(logo.colour(-100, 3), [0; 3]);
        assert_eq!(logo.colour(-1000, 3), [0; 3], "faded");
        assert_eq!(logo.colour(-1, 30), [0; 3], "only the lines go on");
        let white = logo.picture().iter().filter(|point| **point == [248; 3]).count();
        assert!(white > 3000, "{white}"); // the letters
    }
}
