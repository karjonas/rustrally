//! What a modern window can show of a race: more of the track than the original at both sides. The race
//! does not know of it, and the picture of the original is always drawn too. The status bar, the signs
//! and the messages come from that one. The scenery above the car of the player is partly seen through.

use super::View;
use super::effects::draw_mushroom_wave;
use super::frame::{Frame, VIEW_HEIGHT, VIEW_WIDTH, WINDOW_SIZE};
use super::signs;
use super::status_bar::{BAR_WIDTH, SMALL_PANEL_HEIGHT, StatusBar};
use crate::race::car::{CENTRE, SIZE};
use std::sync::Arc;

const CLASSIC_WIDTH: usize = VIEW_WIDTH as usize;
const HEIGHT: usize = VIEW_HEIGHT as usize;

/// The same as `Drawing::frame` and `Drawing::view`, but wider.
pub struct Modern {
    pub frame: Frame,
    pub view: View,
    signs: Vec<u8>, // the picture of the original with all of them
    sides: Vec<Side>,
    pub under: Option<Frame>, // without the scenery, while some of it is seen through
    see_through: Vec<u8>,     // how much of `under` is seen at each point, from 0 to 255
}

/// To which border of the window a point of the original belongs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Side {
    #[default]
    None, // it is the track
    Left,
    Right,
}

impl Modern {
    /// In points of the original, which has `VIEW_WIDTH`.
    pub fn new(width: i32) -> Modern {
        Modern {
            frame: Frame::modern(width),
            view: View::new(width),
            signs: vec![0; WINDOW_SIZE],
            sides: vec![Side::None; WINDOW_SIZE],
            under: None,
            see_through: vec![0; width as usize * HEIGHT],
        }
    }

    /// After the scenery, which was not there in `under`: if it covers the car of the player, it is gone in a circle
    /// around the car, and towards its edge fewer and fewer points of it are, in a pattern. The more of the car is
    /// covered from a tenth on, the larger the circle, and all of it from 40%. What is drawn later goes on `under` too.
    pub fn look_under(&mut self, under: Frame, car: &[u8], (x, y): (i32, i32)) {
        const INNER: f32 = 14.0; // the radius of what is gone
        const OUTER: f32 = 28.0; // and of what has points that are gone
        const PATTERN: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        let (points, covered) = self.frame.covered(&under, car, SIZE, SIZE, x - CENTRE, y - CENTRE);
        let strength = ((covered as f32 / points.max(1) as f32 - 0.1) / 0.3).clamp(0.0, 1.0);
        self.see_through.fill(0);
        self.under = (strength > 0.0).then_some(under);
        if self.under.is_none() {
            return;
        }
        let (inner, outer) = (INNER * strength, OUTER * strength);
        let width = self.frame.width();
        let reach = outer.ceil() as i32;
        for row in (y - reach).max(0)..(y + reach + 1).min(VIEW_HEIGHT) {
            for column in (x - reach).max(0)..(x + reach + 1).min(width) {
                let distance = ((column - x) as f32).hypot((row - y) as f32);
                let share = ((outer - distance) / (outer - inner)).clamp(0.0, 1.0);
                let step = PATTERN[(row % 4) as usize][(column % 4) as usize];
                if share > (step as f32 + 0.5) / 16.0 {
                    self.see_through[(row * width + column) as usize] = 255;
                }
            }
        }
    }

    /// `before` is the picture of the original without them.
    pub fn keep_signs(&mut self, before: &[u8], frame: &Frame, left: i32, bar: &StatusBar, signs: [Option<i32>; 2]) {
        frame.copy_to(&mut self.signs);
        for (i, side) in self.sides.iter_mut().enumerate() {
            let (x, y) = ((i % CLASSIC_WIDTH) as i32, (i / CLASSIC_WIDTH) as i32);
            let is_in_panel = left < BAR_WIDTH && x < BAR_WIDTH && y < SMALL_PANEL_HEIGHT;
            let is_panel = || bar.pictures.small_panel[(BAR_WIDTH * y + x) as usize] != 0 || before[i] != self.signs[i];
            *side = if x < left || (is_in_panel && is_panel()) {
                Side::Left
            } else if y < signs::HEIGHT && signs.into_iter().flatten().any(|first| x >= first) {
                Side::Right
            } else {
                Side::None
            };
        }
    }

    /// The angle is that of the waves if there is a mushroom, before this picture.
    pub fn finished(&self, mushroom_angle: Option<i32>) -> ModernPicture {
        let width = self.frame.width();
        let mut points = vec![0; width as usize * HEIGHT];
        self.frame.copy_to(&mut points);
        if let Some(mut angle) = mushroom_angle {
            draw_mushroom_wave(&mut points, &self.frame, &self.view, &mut angle);
        }
        // Nothing is seen through the wave of a mushroom, which moves all of the picture.
        let layer = self.under.as_ref().filter(|_| mushroom_angle.is_none()).map(|under| {
            let mut below = vec![0; width as usize * HEIGHT];
            under.copy_to(&mut below);
            below.iter().zip(&self.see_through).flat_map(|(point, seen)| [*point, *seen]).collect()
        });
        let (signs, sides) = (self.signs.clone(), self.sides.clone());
        let scene = ModernScene { width: width as usize, points, signs, sides, layer };
        ModernPicture { scene: Arc::new(scene), message: None }
    }

    /// With the signs.
    pub fn flat(&self) -> Frame {
        let (points, _) = self.finished(None).compose(&self.signs);
        let mut frame = Frame::modern(self.frame.width());
        frame.copy(&points, self.frame.width(), VIEW_HEIGHT, 0, 0);
        frame
    }
}

//--- For the window ---------------------------------------------------------

struct ModernScene {
    width: usize,
    points: Vec<u8>,
    signs: Vec<u8>,
    sides: Vec<Side>,
    layer: Option<Vec<u8>>, // see `layer` in desktop/palette.wgsl
}

/// What the window shows instead of its own points.
#[derive(Clone)]
pub struct ModernPicture {
    scene: Arc<ModernScene>,
    pub message: Option<Arc<Vec<bool>>>, // which points of the window belong to it
}

impl ModernPicture {
    /// Without signs.
    pub fn plain(points: Vec<u8>, width: i32) -> ModernPicture {
        let (signs, sides) = (vec![0; WINDOW_SIZE], vec![Side::None; WINDOW_SIZE]);
        let scene = ModernScene { width: width as usize, points, signs, sides, layer: None };
        ModernPicture { scene: Arc::new(scene), message: None }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.scene.width, HEIGHT)
    }

    /// With everything that is in front of it, and what is below the scenery, of which nothing is seen there.
    /// `window` is the picture of the original.
    pub fn compose(&self, window: &[u8]) -> (Vec<u8>, Option<Vec<u8>>) {
        let ModernScene { width, points, signs, sides, layer } = &*self.scene;
        let (mut points, mut layer) = (points.clone(), layer.clone());
        let mut put = |place: usize, colour: u8| {
            points[place] = colour;
            if let Some(layer) = &mut layer {
                layer[2 * place + 1] = 0;
            }
        };
        let right = width - CLASSIC_WIDTH;
        for i in 0..WINDOW_SIZE {
            let place = i / CLASSIC_WIDTH * width + i % CLASSIC_WIDTH;
            match sides[i] {
                Side::None => (),
                Side::Left => put(place, signs[i]),
                Side::Right => put(place + right, signs[i]),
            }
        }
        if let Some(message) = &self.message {
            for i in (0..WINDOW_SIZE).filter(|i| message[*i]) {
                put(i / CLASSIC_WIDTH * width + i % CLASSIC_WIDTH + right / 2, window[i]);
            }
        }
        (points, layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scenery_above_the_car_is_seen_through_around_it() {
        let car = vec![5; (SIZE * SIZE) as usize];
        let mut modern = Modern::new(400);
        modern.frame.draw(&car, SIZE, SIZE, 200 - CENTRE, 100 - CENTRE);
        let under = modern.frame.clone();
        modern.look_under(under.clone(), &car, (200, 100)); // nothing covers it
        assert!(modern.under.is_none() && modern.finished(None).compose(&[0; WINDOW_SIZE]).1.is_none());

        modern.frame.copy(&[9; 400 * 60], 400, 60, 0, 70); // a bridge over it
        modern.look_under(under, &car, (200, 100));
        let (points, layer) = modern.finished(None).compose(&[0; WINDOW_SIZE]);
        let layer = layer.unwrap();
        let at = |x: usize, y: usize| (points[400 * y + x], layer[2 * (400 * y + x)], layer[2 * (400 * y + x) + 1]);
        assert_eq!(at(200, 100), (9, 5, 255)); // only the car
        let ring: Vec<u8> = (200 + 15..200 + 28).flat_map(|x| (95..105).map(move |y| (x, y))).map(|(x, y)| at(x, y).2).collect();
        let gone = ring.iter().filter(|seen| **seen == 255).count();
        assert!(ring.iter().all(|seen| [0, 255].contains(seen)) && gone > 20 && gone < ring.len() - 20, "{gone}");
        assert_eq!(at(200 + 29, 100).2, 0);
        assert_eq!(at(100, 100), (9, 0, 0));
        assert!(modern.finished(Some(0)).compose(&[0; WINDOW_SIZE]).1.is_none()); // not with the wave of a mushroom
    }
}
