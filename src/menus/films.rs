//! The turning pictures of the shop.

use super::Menus;
use super::pictures::{FILM_HEIGHT, FILM_WIDTH, Sheet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Film {
    Car,
    Engine,
    Tire,
    Armour,
    Repair,
    Leave,
}

/// Which picture each of them shows.
#[derive(Default)]
pub struct Films {
    shown: [usize; 6],
    is_armour_going_back: bool,
}

impl Films {
    /// Not the one of the repairs, as in the original.
    pub fn reset(&mut self) {
        let repair = self.shown[Film::Repair as usize];
        *self = Films::default();
        self.shown[Film::Repair as usize] = repair;
    }

    /// All turn around, but the armour swings from its first to its last picture and back.
    fn turn(&mut self, film: Film, pictures: usize) {
        let (shown, last) = (&mut self.shown[film as usize], pictures - 1);
        *shown = (*shown).min(last); // the film before could be longer
        if film != Film::Armour {
            *shown = if *shown < last { *shown + 1 } else { 0 };
            return;
        }
        if *shown == 0 || *shown == last {
            self.is_armour_going_back = *shown > 0;
        }
        *shown = if self.is_armour_going_back { *shown - 1 } else { *shown + 1 };
    }
}

impl Menus {
    /// `number` is the type of the car, or the level of the part.
    fn sheet_of(&self, film: Film, number: usize) -> &'static Sheet {
        let [engines, tires, armour] = &self.pictures.part_films;
        match film {
            Film::Car => &self.pictures.car_films[number],
            Film::Engine => &engines[number],
            Film::Tire => &tires[number],
            Film::Armour => &armour[number],
            Film::Repair => &self.pictures.repair_film,
            Film::Leave => &self.pictures.leave_film,
        }
    }

    pub(super) fn draw_film(&mut self, film: Film, number: usize, x: i32, y: i32) {
        let sheet = self.sheet_of(film, number);
        let picture = sheet.at(self.films.shown[film as usize].min(sheet.count() - 1));
        self.screen.draw_solid(picture, x, y);
    }

    pub(super) fn turn_film(&mut self, film: Film, number: usize) {
        self.films.turn(film, self.sheet_of(film, number).count());
    }

    pub(super) fn show_next_picture(&mut self, film: Film, number: usize, x: i32, y: i32) {
        self.draw_film(film, number, x, y);
        self.show_area(x, y, FILM_WIDTH as i32, FILM_HEIGHT as i32);
        self.turn_film(film, number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_armour_swings() {
        let mut films = Films::default();
        let mut shown = |film| {
            films.turn(film, 3);
            films.shown[film as usize]
        };
        assert_eq!([(); 6].map(|_| shown(Film::Armour)), [1, 2, 1, 0, 1, 2]);
        assert_eq!([(); 4].map(|_| shown(Film::Tire)), [1, 2, 0, 1]);
        films.turn(Film::Armour, 2);
        assert_eq!(films.shown[Film::Armour as usize], 0);
    }
}
