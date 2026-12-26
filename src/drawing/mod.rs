//! The picture of a race, as the original draws it.

pub mod cars;
pub mod effects;
pub mod fades;
pub mod frame;
pub mod message;
pub mod modern;
pub mod scenery;
pub mod shadows;
pub mod signs;
pub mod status_bar;
pub mod triangles;

use crate::files::Files;
use crate::race::Race;
use cars::Camera;
use frame::{Frame, LETTER_SIZE, Letters, VIEW_HEIGHT, VIEW_WIDTH, WINDOW_SIZE};
use modern::Modern;
use scenery::Scenery;
use shadows::Shadows;
use signs::{EndFlag, StartLight};
use status_bar::{BAR_WIDTH, StatusBar};

/// The part of the track that is seen. The status bar is at the left of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub left: i32, // where the track begins
    right: i32,    // and where it ends, always the border of the screen
    pub width: i32,
    pub half_width: i32,
    pub height: i32,
    pub half_height: i32,
    pub x: i32, // its corner on the track
    pub y: i32,
}

impl View {
    /// With the status bar.
    fn new(width_of_screen: i32) -> View {
        let mut view = View { right: width_of_screen, height: VIEW_HEIGHT, half_height: VIEW_HEIGHT / 2, ..View::default() };
        view.set_width(width_of_screen - BAR_WIDTH);
        view
    }

    fn set_width(&mut self, width: i32) {
        self.width = width.clamp(self.right - BAR_WIDTH, self.right);
        self.half_width = self.width / 2;
        self.left = self.right - self.width;
    }

    /// A place of the track in the frame.
    fn place(&self, x: i32, y: i32) -> (i32, i32) {
        (self.left + x - self.x, y - self.y)
    }
}

/// What the player can switch off.
#[derive(Clone, Copy)]
pub struct Options {
    pub shadows: bool,
    pub pictures: bool, // on the scenery
    pub cutout: bool,   // in the scenery above the car of the player, in the wide picture
}

pub struct Drawing {
    pub frame: Frame,
    pub view: View,
    pub camera: Camera,
    pub letters: Letters,
    pub shadows: Shadows,
    pub scenery: Scenery,
    pub status_bar: StatusBar,
    pub start_light: StartLight,
    pub end_flag: EndFlag,
    pub modern: Option<Modern>, // for a window that can show more than the original
}

impl Default for Drawing {
    fn default() -> Drawing {
        Drawing {
            frame: Frame::default(),
            view: View::new(VIEW_WIDTH),
            camera: Camera::default(),
            letters: Letters::default(),
            shadows: Shadows::default(),
            scenery: Scenery::default(),
            status_bar: StatusBar::default(),
            start_light: StartLight::default(),
            end_flag: EndFlag::default(),
            modern: None,
        }
    }
}

pub fn load_letters(files: &mut dyn Files) -> Letters {
    Letters { pictures: files.picture("IBFILES.BPA", "SMALFO4A.BPK", 205 * LETTER_SIZE) }
}

impl Drawing {
    /// Before a race.
    pub fn reset(&mut self) {
        self.view = View::new(VIEW_WIDTH);
        self.adapt_modern_view();
        self.camera = Camera::default();
        self.start_light = StartLight::default();
        self.status_bar.forget_comments();
    }

    /// The last one is the original. What is below the scenery in the wide one gets it too.
    fn draw_on_all(&mut self, mut draw: impl FnMut(&mut Frame, &mut View)) {
        if let Some(modern) = &mut self.modern {
            draw(&mut modern.frame, &mut modern.view);
            if let Some(under) = &mut modern.under {
                draw(under, &mut modern.view);
            }
        }
        draw(&mut self.frame, &mut self.view);
    }

    /// A small picture at a place of the track.
    fn draw_whole(&mut self, picture: &[u8], size: i32, x: i32, y: i32) {
        self.draw_on_all(|frame, view| {
            let (x, y) = view.place(x, y);
            frame.draw_whole(picture, size, x, y);
        });
    }

    /// All but what is in front of everything.
    pub fn draw_scene(&mut self, race: &mut Race, options: Options) {
        if let Some(modern) = &mut self.modern {
            modern.under = None;
        }
        self.draw_track(race);
        self.draw_people(race);
        for i in 0..race.cars.len() {
            self.draw_smoke(race, i);
        }
        self.draw_cars(race);
        self.draw_explosions(race);
        if options.shadows {
            if let Some(modern) = &mut self.modern {
                self.shadows.draw(&mut modern.frame, &modern.view);
            }
            self.shadows.draw(&mut self.frame, &self.view);
        }
        for i in 0..race.cars.len() {
            self.draw_gun_flame(race, i);
        }
        for i in 0..race.cars.len() {
            self.draw_rocket_flame(race, i);
        }
        if let Some(modern) = &mut self.modern {
            self.scenery.update_positions(&modern.view, race.is_arena());
            let under = modern.frame.clone();
            self.scenery.draw(&mut modern.frame, &modern.view, options.pictures);
            if let Some(car) = race.cars.get(race.player).filter(|_| options.cutout) {
                let place = modern.view.places_of_cars(race, &self.camera)[race.player];
                modern.look_under(under, car.picture(&race.pictures.cars), place);
            }
        }
        self.scenery.update_positions(&self.view, race.is_arena());
        self.scenery.draw(&mut self.frame, &self.view, options.pictures);
        for i in 0..race.cars.len() {
            self.draw_impacts(race, i);
        }
        self.draw_labels(race);
    }

    /// The start light, the status bar and the flag at the end. Also counts the time.
    pub fn draw_signs(&mut self, race: &mut Race) {
        let mut before = Vec::new();
        if self.modern.is_some() {
            before.resize(WINDOW_SIZE, 0);
            self.frame.copy_to(&mut before);
        }
        let light = self.start_light.draw(&mut self.frame, race);
        race.count_time();
        self.status_bar.draw(&mut self.frame, &self.view, race, &self.letters);
        let mut flag = None;
        if race.progress.is_finished {
            for _ in race.cars.iter().filter(|car| car.race_position == 1) {
                flag = Some(self.end_flag.draw(&mut self.frame, race));
            }
        }
        if let Some(modern) = &mut self.modern {
            modern.keep_signs(&before, &self.frame, self.view.left, &self.status_bar, [light, flag]);
        }
    }

    fn draw_track(&mut self, race: &Race) {
        self.draw_on_all(|frame, view| {
            let View { left, width, x, .. } = *view;
            for y in 0..VIEW_HEIGHT {
                let start = race.track.offset(x, view.y + y) as usize;
                frame.row_mut(left, y, width).copy_from_slice(&race.track.picture[start..start + width as usize]);
            }
        });
    }

    /// The bar slides in and out, and the track uses the rest of the screen.
    pub fn slide_status_bar(&mut self, is_shown: bool, ticks: i32) {
        self.view.set_width(self.view.width + if is_shown { -4 * ticks } else { 2 * ticks });
        self.adapt_modern_view();
    }

    /// The same bar as in the original is beside it.
    pub fn adapt_modern_view(&mut self) {
        if let Some(Modern { view, .. }) = &mut self.modern {
            view.set_width(view.right - self.view.left);
        }
    }
}
