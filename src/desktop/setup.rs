//! The launcher: the first screen, before the game. With the files of the original game it shows where they are and
//! the settings, and starts the game with Play now. Without them it asks for the installer of the free release,
//! which can be dropped on the window or chosen, and opens the page where it can be downloaded. It is drawn as large
//! as the window, with Open Sans (assets/fonts), and not with the fonts of the game, which may be missing. Once the
//! files are there, the background of the menus is behind it (backdrop.rs). The logo at the top needs none of them.

use super::backdrop::{self, Backdrop};
use super::settings::{Settings, Sound, language_name};
use fontdue::{Font, FontSettings, Metrics};
use rustrally::logo::{self, Logo};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

pub const DOWNLOAD_PAGE: &str =
    "https://www.moddb.com/groups/free-software-initiative/downloads/death-rally-windows-full-version";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Download,
    Choose,
    Use, // the installer that was found
    Change,
    OpenFolder,
    Play,
}

/// What the pointer can be on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Button(Button),
    Row(usize), // of ROWS
}

const ROWS: [&str; 4] = ["Sound", "Language", "Widescreen", "See the car under scenery"];
/// The headings of the rows, and how many of them come below each: those of the game, and those that change its
/// picture, which the original does not have.
const GROUPS: [(&str, usize); 2] = [("Game", 2), ("Extras", 2)];

/// The settings of the launcher, when the files of the game are there.
#[derive(Debug)]
pub struct Choices {
    pub settings: Settings,
    languages: Vec<String>, // besides English
    pub selected: usize,    // the row that the arrow keys change
    backdrop: Option<Backdrop>,
}

fn next<T: PartialEq + Clone>(list: &[T], current: &T, is_forward: bool) -> T {
    let place = list.iter().position(|value| value == current).unwrap_or(0);
    let place = if is_forward { (place + 1) % list.len() } else { (place + list.len() - 1) % list.len() };
    list[place].clone()
}

impl Choices {
    /// With the languages and the background of the menus of the current folder.
    pub fn new(settings: Settings) -> Choices {
        let backdrop = backdrop::load(Path::new("."));
        Choices { settings, languages: rustrally::texts::languages(), selected: 0, backdrop }
    }

    fn value(&self, row: usize) -> String {
        let on = |is_on: bool| if is_on { "On" } else { "Off" }.to_string();
        let settings = &self.settings;
        match row {
            0 => match settings.sound {
                Sound::On => "On".into(),
                Sound::MusicOnly => "Music only".into(),
                Sound::Off => "Off".into(),
            },
            1 => language_name(settings.language.as_deref()),
            2 => on(settings.is_wide),
            _ => on(settings.has_cutout),
        }
    }

    pub fn change(&mut self, row: usize, is_forward: bool) {
        let settings = &mut self.settings;
        match row {
            0 => settings.sound = next(&[Sound::On, Sound::MusicOnly, Sound::Off], &settings.sound, is_forward),
            1 => {
                let languages: Vec<Option<String>> = [None].into_iter().chain(self.languages.iter().cloned().map(Some)).collect();
                settings.language = next(&languages, &settings.language, is_forward);
            }
            2 => settings.is_wide = !settings.is_wide,
            _ => settings.has_cutout = !settings.has_cutout,
        }
    }

    pub fn select(&mut self, is_down: bool) {
        self.selected = if is_down { (self.selected + 1) % ROWS.len() } else { (self.selected + ROWS.len() - 1) % ROWS.len() };
    }
}

#[derive(Debug)]
pub enum Message {
    Nothing,
    Working,
    Problem(String),
}

pub struct Setup {
    pub folder: PathBuf,        // where the files are or go
    pub found: Option<PathBuf>, // an installer that the player may use
    pub message: Message,
    pub can_drop: bool, // Wayland gives no dropped files to the window
    pub hovered: Option<Target>,
    pub choices: Option<Choices>, // once the files are there
}

struct Fonts {
    regular: Font,
    bold: Font,
}

fn fonts() -> &'static Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS.get_or_init(|| {
        let font = |bytes: &[u8]| Font::from_bytes(bytes, FontSettings::default()).expect("a font of the program");
        Fonts {
            regular: font(include_bytes!("../../assets/fonts/OpenSans-Regular.ttf")),
            bold: font(include_bytes!("../../assets/fonts/OpenSans-Bold.ttf")),
        }
    })
}

type Colour = [f32; 3];
const TOP: Colour = [30.0, 21.0, 22.0];
const BOTTOM: Colour = [9.0, 9.0, 10.0];
const WHITE: Colour = [242.0, 240.0, 238.0];
const GREY: Colour = [168.0, 164.0, 164.0];
const DIM: Colour = [112.0, 108.0, 108.0];
const RED: Colour = [200.0, 44.0, 32.0];
const LIGHT_RED: Colour = [232.0, 72.0, 56.0];
const DISABLED: Colour = [52.0, 48.0, 48.0];
const ROW: Colour = [46.0, 36.0, 38.0]; // behind the selected one
const PROBLEM: Colour = [255.0, 122.0, 104.0];

/// Of the screen as it is laid out, before it is scaled to the window.
const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 480.0;
const LEFT: f32 = 60.0; // of the text
const TEXT_WIDTH: f32 = WIDTH - 2.0 * LEFT;
/// The place of the other choice and of the one that Enter makes, without the files of the game.
const OTHER: [f32; 4] = [60.0, 270.0, 244.0, 44.0];
const FIRST: [f32; 4] = [320.0, 270.0, 260.0, 44.0];
/// With them.
const PLAY: [f32; 4] = [60.0, 114.0, 160.0, 46.0];
const CHANGE: [f32; 4] = [60.0, 222.0, 120.0, 30.0];
const OPEN_FOLDER: [f32; 4] = [190.0, 222.0, 140.0, 30.0];
const FIRST_ROW: f32 = 264.0; // the top of the first heading
const HEADING: f32 = 32.0; // the height of one
const ROW_HEIGHT: f32 = 24.0;
const VALUES: f32 = 300.0; // where they start

/// The screen keeps its shape in the middle of the window.
struct Layout {
    scale: f32,
    left: f32,
    top: f32,
}

impl Layout {
    fn new(width: u32, height: u32) -> Layout {
        let scale = (width as f32 / WIDTH).min(height as f32 / HEIGHT);
        Layout { scale, left: (width as f32 - WIDTH * scale) / 2.0, top: (height as f32 - HEIGHT * scale) / 2.0 }
    }

    fn place(&self, [x, y, width, height]: [f32; 4]) -> [f32; 4] {
        [self.left + x * self.scale, self.top + y * self.scale, width * self.scale, height * self.scale]
    }
}

/// Red, green, blue and 255 for each point.
struct Canvas {
    width: usize,
    height: usize,
    points: Vec<u8>,
}

/// The letters drawn with a font of a size, kept: drawing them again is what takes long.
type Glyphs = HashMap<(usize, char, u32), (Metrics, Vec<u8>)>;

fn glyphs() -> MutexGuard<'static, Glyphs> {
    static GLYPHS: LazyLock<Mutex<Glyphs>> = LazyLock::new(Mutex::default);
    let mut glyphs = GLYPHS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if glyphs.len() > 2000 {
        glyphs.clear(); // those of other sizes of the window
    }
    glyphs
}

impl Canvas {
    /// Darker towards the bottom.
    fn new(width: usize, height: usize) -> Canvas {
        let mut points = Vec::with_capacity(4 * width * height);
        for y in 0..height {
            let mix = y as f32 / height as f32;
            let [red, green, blue]: [u8; 3] = std::array::from_fn(|part| (TOP[part] + (BOTTOM[part] - TOP[part]) * mix) as u8);
            points.extend_from_slice(&[red, green, blue, 255].repeat(width));
        }
        Canvas { width, height, points }
    }

    /// The picture as large as the screen, with its points square, and going on at the sides as far as the window
    /// is wide. Black above and below it.
    fn with_backdrop(width: usize, height: usize, layout: &Layout, backdrop: &Backdrop) -> Canvas {
        let mut points = Vec::with_capacity(4 * width * height);
        let columns: Vec<isize> = (0..width).map(|x| ((x as f32 + 0.5 - layout.left) / layout.scale).floor() as isize).collect();
        for y in 0..height {
            let row = ((y as f32 + 0.5 - layout.top) / layout.scale).floor();
            let row = Some(row).filter(|y| (0.0..backdrop::HEIGHT as f32).contains(y)).map(|y| y as usize);
            for column in &columns {
                let [red, green, blue] = row.map_or([0; 3], |row| backdrop.colour(*column, row));
                points.extend_from_slice(&[red, green, blue, 255]);
            }
        }
        Canvas { width, height, points }
    }

    /// Across the top, as wide as the window, with its points as large as those of the picture.
    fn logo(&mut self, layout: &Layout) {
        static LOGO: OnceLock<Logo> = OnceLock::new();
        let logo = LOGO.get_or_init(|| Logo::new(&fonts().bold));
        let columns: Vec<isize> =
            (0..self.width).map(|x| ((x as f32 + 0.5 - layout.left) / layout.scale).floor() as isize).collect();
        for y in 0..self.height {
            let row = ((y as f32 + 0.5 - layout.top) / layout.scale).floor();
            if !(0.0..logo::HIGH as f32).contains(&row) {
                continue;
            }
            for (x, column) in columns.iter().enumerate() {
                let [red, green, blue] = logo.colour(*column, row as usize);
                self.points[4 * (y * self.width + x)..][..3].copy_from_slice(&[red, green, blue]);
            }
        }
    }

    fn blend(&mut self, x: usize, y: usize, colour: Colour, cover: f32) {
        if x < self.width && y < self.height && cover > 0.0 {
            let start = 4 * (y * self.width + x);
            for (point, colour) in self.points[start..start + 3].iter_mut().zip(colour) {
                *point = (*point as f32 + (colour - *point as f32) * cover.min(1.0) + 0.5) as u8;
            }
        }
    }

    /// Of a rectangle with round corners, or only its border if `line` is not 0. The edges are smooth.
    fn rounded(&mut self, [left, top, width, height]: [f32; 4], radius: f32, line: f32, colour: Colour) {
        let (half_width, half_height) = (width / 2.0, height / 2.0);
        let (middle_x, middle_y) = (left + half_width, top + half_height);
        let rows = (top.floor().max(0.0) as usize)..((top + height).ceil() as usize).min(self.height);
        for y in rows {
            for x in (left.floor().max(0.0) as usize)..((left + width).ceil() as usize).min(self.width) {
                let dx = ((x as f32 + 0.5 - middle_x).abs() - half_width + radius).max(0.0);
                let dy = ((y as f32 + 0.5 - middle_y).abs() - half_height + radius).max(0.0);
                let inside = (dx * dx + dy * dy).sqrt() - radius; // below 0 inside
                let cover = (0.5 - inside).clamp(0.0, 1.0);
                let cover = if line > 0.0 { cover - (0.5 - inside - line).clamp(0.0, 1.0) } else { cover };
                self.blend(x, y, colour, cover);
            }
        }
    }

    /// From `x` on, with the bottom of most letters on `baseline`.
    fn text(&mut self, font: &Font, size: f32, x: f32, baseline: f32, colour: Colour, text: &str) {
        let mut glyphs = glyphs();
        let mut pen = x;
        let mut previous = None;
        for letter in text.chars() {
            if let Some(previous) = previous {
                pen += font.horizontal_kern(previous, letter, size).unwrap_or(0.0);
            }
            let key = (std::ptr::from_ref(font) as usize, letter, size.to_bits());
            let (metrics, cover) = glyphs.entry(key).or_insert_with(|| font.rasterize(letter, size));
            let left = (pen + metrics.xmin as f32).round() as isize;
            let top = (baseline - metrics.height as f32 - metrics.ymin as f32).round() as isize;
            for (row, line) in cover.chunks_exact(metrics.width.max(1)).enumerate() {
                for (column, cover) in line.iter().enumerate().filter(|(_, cover)| **cover > 0) {
                    let (x, y) = (left + column as isize, top + row as isize);
                    if x >= 0 && y >= 0 {
                        self.blend(x as usize, y as usize, colour, *cover as f32 / 255.0);
                    }
                }
            }
            pen += metrics.advance_width;
            previous = Some(letter);
        }
    }
}

fn text_width(font: &Font, size: f32, text: &str) -> f32 {
    let kerns =
        text.chars().zip(text.chars().skip(1)).map(|(first, second)| font.horizontal_kern(first, second, size).unwrap_or(0.0));
    text.chars().map(|letter| font.metrics(letter, size).advance_width).sum::<f32>() + kerns.sum::<f32>()
}

/// Smaller if it does not fit.
fn fitting(font: &Font, size: f32, text: &str, width: f32) -> f32 {
    size * (width / text_width(font, size, text)).min(1.0)
}

/// Lines that are at most `width` wide, broken between words.
fn lines(font: &Font, size: f32, text: &str, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if text_width(font, size, &format!("{line} {word}")) <= width => *line = format!("{line} {word}"),
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// A button as it is drawn.
struct Look {
    button: Button,
    label: &'static str,
    place: [f32; 4],
    is_first: bool, // the red one, which Enter presses
    size: f32,      // of the letters
}

/// The number of the group of a row and the first row of that group.
fn group_of(row: usize) -> (usize, usize) {
    let mut first = 0;
    for (group, (_, rows)) in GROUPS.iter().enumerate() {
        if row < first + rows || group == GROUPS.len() - 1 {
            return (group, first);
        }
        first += rows;
    }
    (0, 0)
}

fn row_place(row: usize) -> [f32; 4] {
    let headings = group_of(row).0 + 1;
    [LEFT - 10.0, FIRST_ROW + HEADING * headings as f32 + ROW_HEIGHT * row as f32, TEXT_WIDTH + 20.0, ROW_HEIGHT]
}

/// From `x` on, in the screen as it is laid out, and smaller if it is wider than `width`.
#[allow(clippy::too_many_arguments)]
fn write(canvas: &mut Canvas, layout: &Layout, font: &Font, size: f32, [x, y]: [f32; 2], colour: Colour, text: &str, width: f32) {
    let size = fitting(font, size, text, width) * layout.scale;
    let [x, y, _, _] = layout.place([x, y, 0.0, 0.0]);
    canvas.text(font, size, x, y, colour, text);
}

impl Setup {
    /// While the files are extracted, the buttons do nothing.
    pub fn is_working(&self) -> bool {
        matches!(self.message, Message::Working)
    }

    /// What the picture shows: the same one need not be drawn again.
    pub fn look(&self, width: u32, height: u32) -> String {
        format!(
            "{width} {height} {:?} {:?} {:?} {} {:?} {:?}",
            self.hovered,
            self.message,
            self.found,
            self.can_drop,
            self.folder,
            self.choices.as_ref().map(|choices| (&choices.settings, choices.selected))
        )
    }

    fn buttons(&self) -> Vec<Look> {
        let look = |button, label, place, is_first, size| Look { button, label, place, is_first, size };
        match (&self.choices, &self.found) {
            (Some(_), _) => vec![
                look(Button::Change, "Change…", CHANGE, false, 14.0),
                look(Button::OpenFolder, "Open folder", OPEN_FOLDER, false, 14.0),
                look(Button::Play, "Play now", PLAY, true, 20.0),
            ],
            (None, Some(_)) => {
                vec![look(Button::Choose, "Choose another…", OTHER, false, 16.0), look(Button::Use, "Use it", FIRST, true, 16.0)]
            }
            (None, None) => vec![
                look(Button::Download, "Open the download page", OTHER, false, 16.0),
                look(Button::Choose, "Choose the installer…", FIRST, true, 16.0),
            ],
        }
    }

    pub fn target_at(&self, width: u32, height: u32, x: f64, y: f64) -> Option<Target> {
        if self.is_working() {
            return None;
        }
        let layout = Layout::new(width, height);
        let (x, y) = (x as f32, y as f32);
        let is_in = |place: [f32; 4]| {
            let [left, top, wide, high] = layout.place(place);
            (left..left + wide).contains(&x) && (top..top + high).contains(&y)
        };
        let button = self.buttons().into_iter().find(|look| is_in(look.place)).map(|look| Target::Button(look.button));
        let rows = self.choices.as_ref().map_or(0, |_| ROWS.len());
        button.or_else(|| (0..rows).find(|row| is_in(row_place(*row))).map(Target::Row))
    }

    /// Red, green, blue and 255 for each point.
    pub fn draw(&self, width: u32, height: u32) -> Vec<u8> {
        let (width, height) = (width.max(1), height.max(1));
        let layout = Layout::new(width, height);
        let mut canvas = match self.choices.as_ref().and_then(|choices| choices.backdrop.as_ref()) {
            Some(backdrop) => Canvas::with_backdrop(width as usize, height as usize, &layout, backdrop),
            None => Canvas::new(width as usize, height as usize),
        };
        let Fonts { regular, bold } = fonts();
        let scale = layout.scale;
        let canvas = &mut canvas;
        let line = |canvas: &mut Canvas, font, size, y, colour, text: &str| {
            write(canvas, &layout, font, size, [LEFT, y], colour, text, TEXT_WIDTH);
        };
        canvas.logo(&layout);
        line(canvas, regular, 17.0, 98.0, WHITE, "An open source re-implementation of Death Rally (1996).");
        let message_top = match &self.choices {
            None => {
                line(canvas, bold, 19.0, 196.0, WHITE, "It needs the files of the original game.");
                if let Some(found) = &self.found {
                    line(canvas, regular, 16.0, 226.0, WHITE, "Found the installer of the free Windows release:");
                    line(canvas, regular, 16.0, 252.0, WHITE, &found.display().to_string());
                } else {
                    line(canvas, regular, 16.0, 226.0, WHITE, "1.   Download the free Windows release, DeathRallyWin_10.exe.");
                    let second =
                        if self.can_drop { "2.   Drop it on this window, or choose it." } else { "2.   Choose it below." };
                    line(canvas, regular, 16.0, 252.0, WHITE, second);
                }
                line(canvas, regular, 13.0, 428.0, DIM, &format!("The files go into {}", self.folder.display()));
                let keys = match self.found {
                    Some(_) => "Enter: use it      C: choose another      D: download page      Esc: quit",
                    None => "Enter: choose the installer      D: download page      Esc: quit",
                };
                line(canvas, regular, 13.0, 450.0, DIM, keys);
                362.0
            }
            Some(choices) => {
                line(canvas, bold, 15.0, 190.0, GREY, "Game files");
                line(canvas, regular, 15.0, 212.0, WHITE, &self.folder.display().to_string());
                for (row, label) in ROWS.iter().enumerate() {
                    let place = row_place(row);
                    let (group, first) = group_of(row);
                    if row == first {
                        line(canvas, bold, 15.0, place[1] - 9.0, GREY, GROUPS[group].0);
                    }
                    if choices.selected == row || self.hovered == Some(Target::Row(row)) {
                        canvas.rounded(layout.place(place), 6.0 * scale, 0.0, ROW);
                    }
                    let baseline = place[1] + 17.0;
                    write(canvas, &layout, regular, 16.0, [LEFT, baseline], GREY, label, VALUES - LEFT - 10.0);
                    let value = format!("‹   {}   ›", choices.value(row));
                    write(canvas, &layout, bold, 16.0, [VALUES, baseline], WHITE, &value, WIDTH - LEFT - VALUES);
                }
                line(
                    canvas,
                    regular,
                    12.0,
                    466.0,
                    DIM,
                    "Enter: play now      Arrows: change the settings      C: change the files      Esc: quit",
                );
                440.0
            }
        };
        match &self.message {
            Message::Nothing => (),
            Message::Working => line(canvas, regular, 16.0, message_top, GREY, "Extracting the files from the installer…"),
            Message::Problem(problem) => {
                for (number, text) in lines(regular, 16.0, problem, TEXT_WIDTH).iter().take(3).enumerate() {
                    line(canvas, regular, 16.0, message_top + 22.0 * number as f32, PROBLEM, text);
                }
            }
        }
        for Look { button, label, place, is_first, size } in self.buttons() {
            let is_hovered = self.hovered == Some(Target::Button(button)) && !self.is_working();
            let colour = match (self.is_working(), is_first || is_hovered) {
                (true, _) => DIM,
                (false, true) => WHITE,
                (false, false) => GREY,
            };
            let fill = match (self.is_working(), is_hovered) {
                (true, _) => DISABLED,
                (false, true) => LIGHT_RED,
                (false, false) => RED,
            };
            let place = layout.place(place);
            match is_first {
                // With a border that lights up under the pointer.
                true => {
                    canvas.rounded(place, 8.0 * scale, 0.0, fill);
                    let border = match (self.is_working(), is_hovered) {
                        (true, _) => DISABLED,
                        (false, true) => WHITE,
                        (false, false) => LIGHT_RED,
                    };
                    canvas.rounded(place, 8.0 * scale, 2.0 * scale, border);
                }
                false => canvas.rounded(place, 8.0 * scale, 1.5 * scale, if self.is_working() { DISABLED } else { colour }), // only the border
            }
            let size = size * scale;
            let wide = text_width(bold, size, label);
            let [left, top, width, height] = place;
            canvas.text(bold, size, left + (width - wide) / 2.0, top + height / 2.0 + 0.36 * size, colour, label);
        }
        std::mem::take(&mut canvas.points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Setup {
        Setup {
            folder: PathBuf::from("/home/player/.local/share/rustrally"),
            found: None,
            message: Message::Nothing,
            can_drop: true,
            hovered: None,
            choices: None,
        }
    }

    fn button(button: Button) -> Option<Target> {
        Some(Target::Button(button))
    }

    #[test]
    fn buttons_are_found_in_a_window_of_any_shape() {
        let setup = setup();
        assert_eq!(setup.target_at(640, 480, 100.0, 290.0), button(Button::Download));
        assert_eq!(setup.target_at(640, 480, 400.0, 290.0), button(Button::Choose));
        assert_eq!(setup.target_at(640, 480, 400.0, 100.0), None);
        // twice as large, and 320 points wider at each side
        assert_eq!(setup.target_at(1920, 960, 320.0 + 800.0, 580.0), button(Button::Choose));
        assert_eq!(setup.target_at(1920, 960, 100.0, 580.0), None);
        let found = Setup { found: Some(PathBuf::from("/home/player/Downloads/DeathRallyWin_10.exe")), ..setup };
        assert_eq!(found.target_at(640, 480, 100.0, 290.0), button(Button::Choose));
        assert_eq!(found.target_at(640, 480, 400.0, 290.0), button(Button::Use));
        let working = Setup { message: Message::Working, ..found };
        assert_eq!(working.target_at(640, 480, 400.0, 290.0), None);
    }

    #[test]
    fn the_launcher_has_its_buttons_and_rows() {
        let launcher = Setup { choices: Some(Choices::new(Settings::default())), ..setup() };
        assert_eq!(launcher.target_at(640, 480, 100.0, 140.0), button(Button::Play));
        assert_eq!(launcher.target_at(640, 480, 100.0, 235.0), button(Button::Change));
        assert_eq!(launcher.target_at(640, 480, 100.0, 290.0), None); // the first heading
        assert_eq!(launcher.target_at(640, 480, 100.0, 305.0), Some(Target::Row(0)));
        assert_eq!(launcher.target_at(640, 480, 400.0, 330.0), Some(Target::Row(1)));
        assert_eq!(launcher.target_at(640, 480, 400.0, 360.0), None); // the second
        assert_eq!(launcher.target_at(640, 480, 400.0, 385.0), Some(Target::Row(2)));
        assert_eq!(launcher.target_at(640, 480, 400.0, 410.0), Some(Target::Row(3)));
    }

    #[test]
    fn settings_change_in_both_directions() {
        let mut choices = Choices::new(Settings::default());
        choices.change(0, true);
        assert_eq!(choices.settings.sound, Sound::MusicOnly);
        choices.change(0, false);
        choices.change(0, false);
        assert_eq!(choices.settings.sound, Sound::Off);
        choices.change(1, true);
        assert_eq!(choices.value(1), "Português"); // the first after English
        choices.change(1, false);
        assert_eq!(choices.settings.language, None);
        choices.change(3, true);
        assert_eq!(choices.value(3), "Off");
        choices.select(false);
        assert_eq!(choices.selected, 3);
    }

    #[test]
    fn long_problems_are_broken_between_words() {
        let font = &fonts().regular;
        let problem = "The installer lacks ENGINE.BPA, MENU.BPA, TR0.BPA. It has to be that of Death Rally 1.0 for Windows.";
        let lines = lines(font, 16.0, problem, 300.0);
        assert!(lines.len() > 1 && lines.iter().all(|line| text_width(font, 16.0, line) <= 300.0), "{lines:?}");
        assert_eq!(lines.join(" "), problem);
    }

    #[test]
    fn the_border_of_play_now_lights_up_under_the_pointer() {
        let launcher = Setup { choices: Some(Choices::new(Settings::default())), ..setup() };
        let hovered = Setup { hovered: button(Button::Play), choices: Some(Choices::new(Settings::default())), ..setup() };
        let border = |setup: &Setup| setup.draw(640, 480)[4 * (137 * 640 + 60)..][..3].to_vec(); // its left edge
        assert_eq!(border(&launcher), LIGHT_RED.map(|part| part as u8));
        assert_eq!(border(&hovered), WHITE.map(|part| part as u8));
    }

    #[test]
    fn the_screen_has_text_and_buttons() {
        let points = setup().draw(640, 480);
        assert_eq!(points.len(), 640 * 480 * 4);
        let point = |x: usize, y: usize| &points[4 * (y * 640 + x)..4 * (y * 640 + x) + 3];
        assert_eq!(point(330, 275)[0], RED[0] as u8); // in the button to choose
        let bright = points.chunks_exact(4).filter(|point| point[0] > 200 && point[1] > 200).count();
        assert!(bright > 2000, "{bright}"); // the white letters
    }
}
