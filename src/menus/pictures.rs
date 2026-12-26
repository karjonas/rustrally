//! The pictures of the menus, with one byte for each point. They are loaded once, at the start.

use crate::files::{Files, table};
use crate::lzw::unpack_film;

pub const ARCHIVE: &str = "MENU.BPA";
pub const FILM_WIDTH: usize = 96;
pub const FILM_HEIGHT: usize = 64;

/// One picture of a `Sheet`.
#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub points: &'a [u8],
    pub width: usize,
}

impl Picture<'_> {
    /// Only these lines of it.
    pub fn lines(self, first: usize, count: usize) -> Self {
        Picture { points: &self.points[self.width * first..self.width * (first + count)], width: self.width }
    }
}

/// Pictures of the same size, one after the other.
#[derive(Default)]
pub struct Sheet {
    points: Vec<u8>,
    width: usize,
    height: usize,
}

impl Sheet {
    pub fn new(points: Vec<u8>, width: usize, height: usize) -> Sheet {
        Sheet { points, width, height }
    }

    pub fn at(&self, number: usize) -> Picture<'_> {
        let size = self.width * self.height;
        Picture { points: &self.points[size * number..size * (number + 1)], width: self.width }
    }

    pub fn count(&self) -> usize {
        self.points.len() / (self.width * self.height)
    }
}

pub type Colour = [u8; 3]; // red, green and blue, each from 0 to 63

pub struct Pictures {
    pub background: Sheet,
    pub corners: Sheet,
    pub active_corners: Sheet,
    pub frame_corners: Sheet,
    pub wipe: Sheet, // which points are seen at each stage of it
    pub news_line: Sheet,
    pub cursor: Sheet,

    pub big_selected: Sheet, // fonts
    pub big: Sheet,
    pub big_inactive: Sheet,
    pub small_bright: Sheet,
    pub small: Sheet,
    pub small_coloured: Sheet,
    pub medium: Sheet,
    pub price: Sheet,

    pub palette: [Colour; 256],
    pub player_colours: [Colour; 256],
    pub car_colours: [Colour; 256],
    pub background_colours: [Colour; 512], // it goes through them slowly

    pub faces: Vec<Sheet>,
    pub adversary_face: Sheet,

    // The results of a race
    pub rank_box: [Sheet; 2], // the second ones are those of the player
    pub name_box: [Sheet; 2],
    pub points_box: [Sheet; 2],
    pub results_border: Sheet,
    pub results_panel: Sheet,
    pub place_box: Sheet,
    pub cars_of_places: Sheet, // in the colours of the four places, for each car
    pub race_titles: [Sheet; 3],
    pub points_of_races: [Sheet; 3],

    // The hall of fame
    pub hall_of_fame_title: Sheet,
    pub records_title: Sheet,
    pub records_bar: Sheet,
    pub circuit_maps: Sheet,
    pub circuit_arrows: Sheet,

    // The license and the settings
    pub license: Sheet,
    pub license_photo: Sheet,
    pub face_arrows: Sheet,
    pub colour_bar: Sheet,
    pub colour_knob: Sheet,
    pub volume_slider: Sheet,
    pub volume_knob: Sheet,

    // The shop and the black market
    pub shop_title: Sheet,
    pub black_market_title: Sheet,
    pub counter_places: Sheet, // the empty ones, from left to right
    pub empty_car_place: Sheet,
    pub car_names: Sheet,
    pub car_arrows: Sheet,
    pub fully_equipped: Sheet,
    pub goods: Sheet,
    pub player_panel: Sheet,
    pub player_panel_cars: Sheet,
    pub player_panel_parts: Sheet,
    pub loan_shark: Sheet,
    pub drug_dealer: Sheet,
    pub sponsor: Sheet,
    pub hitman: Sheet,
    pub reaper: Sheet,
    pub car_films: Vec<Sheet>,
    pub part_films: [Vec<Sheet>; 3], // engines, tires and armour
    pub repair_film: Sheet,
    pub leave_film: Sheet,

    // Before a race
    pub race_selection_title: Sheet,
    pub sign_up_line: Sheet,
    pub preview_title: Sheet,
    pub preview_drivers: Sheet,
    pub challenge_title: Sheet,
    pub adversary: Sheet,
    pub escape_box: Sheet,
}

fn colours<const N: usize>(files: &mut dyn Files, file: &str) -> [Colour; N] {
    table(files.read(ARCHIVE, file).as_chunks().0)
}

impl Pictures {
    pub fn load(files: &mut dyn Files) -> Pictures {
        let palette = colours(files, "menu.pal");
        let player_colours = colours(files, "copper.pal");
        let car_colours = colours(files, "carcol.pal");
        let background_colours = colours(files, "bgcop.pal");
        let mut film = |file: &str| {
            let packed = files.read(ARCHIVE, &format!("{file}.bpk"));
            Sheet::new(unpack_film(&packed, FILM_WIDTH * FILM_HEIGHT), FILM_WIDTH, FILM_HEIGHT)
        };
        let car_films = ["kupla", "pickup", "sedan", "camaro", "porsche", "lotus"].map(&mut film).into();
        let part_films = ["engi", "tire", "armor"].map(|part| (1..=4).map(|level| film(&format!("{part}{level}"))).collect());
        let [repair_film, leave_film] = ["repaani", "contani"].map(&mut film);
        let mut sheet = |file: &str, width: usize, height: usize, count: usize| {
            Sheet::new(files.picture(ARCHIVE, &format!("{file}.bpk"), width * height * count), width, height)
        };
        Pictures {
            background: sheet("menubg5", 640, 480, 1),
            corners: sheet("corn3b", 32, 20, 4),
            active_corners: sheet("corn3a", 32, 20, 4),
            frame_corners: sheet("choo2", 24, 24, 4),
            wipe: sheet("15x150", 15, 15, 10),
            news_line: sheet("chatlin1", 640, 10, 1),
            cursor: sheet("cursor", 20, 20, 50),

            big_selected: sheet("f-big3a", 32, 32, 96),
            big: sheet("f-big3b", 32, 32, 96),
            big_inactive: sheet("f-big3d", 32, 32, 96),
            small_bright: sheet("f-sma3a", 16, 16, 96),
            small: sheet("f-sma3b", 16, 16, 96),
            small_coloured: sheet("f-sma3c", 16, 16, 96),
            medium: sheet("f-med1a", 9, 12, 62),
            price: sheet("f-sma3f", 16, 13, 11),

            palette,
            player_colours,
            car_colours,
            background_colours,

            faces: (1..=20).map(|number| sheet(&format!("face{number:02}"), 64, 64, 1)).collect(),
            adversary_face: sheet("facexx", 64, 64, 1),

            rank_box: ["rankinf1", "p-rank"].map(|file| sheet(file, 31, 18, 1)),
            name_box: ["rankinf2", "p-name"].map(|file| sheet(file, 101, 18, 1)),
            points_box: ["rankinf3", "p-pist"].map(|file| sheet(file, 53, 18, 1)),
            results_border: sheet("rank1c", 54, 386, 1),
            results_panel: sheet("resupok1", 272, 386, 1),
            place_box: sheet("placing", 202, 74, 1),
            cars_of_places: sheet("carres", 100, 52, 24),
            race_titles: ["race-eas", "race-med", "race-har"].map(|file| sheet(file, 272, 20, 1)),
            points_of_races: ["pts-easy", "pts-med", "pts-hard"].map(|file| sheet(file, 42, 18, 1)),

            hall_of_fame_title: sheet("fametxt", 640, 54, 1),
            records_title: sheet("recotxt", 640, 16, 1),
            records_bar: sheet("recobar", 640, 68, 1),
            circuit_maps: sheet("trsnap2m", 128, 112, 20),
            circuit_arrows: sheet("trarr1", 16, 84, 4),

            license: sheet("licence3", 530, 249, 1),
            license_photo: sheet("facesel1", 68, 102, 1),
            face_arrows: sheet("facearr1", 68, 16, 4),
            colour_bar: sheet("slidcop2", 294, 16, 1),
            colour_knob: sheet("slidcur3", 10, 24, 1),
            volume_slider: sheet("slidmus2", 172, 24, 1),
            volume_knob: sheet("volcur2", 10, 24, 1),

            shop_title: sheet("shoptxt1", 640, 16, 1),
            black_market_title: sheet("blacktx1", 640, 16, 1),
            counter_places: sheet("bases4", 96, 96, 5),
            empty_car_place: sheet("carbas2", 96, 96, 1),
            car_names: sheet("carname", 96, 16, 6),
            car_arrows: sheet("arrows1d", 16, 64, 4),
            fully_equipped: sheet("maxi1f", FILM_WIDTH, FILM_HEIGHT, 12),
            goods: sheet("market1e", 96, 96, 12),
            player_panel: sheet("statbas7", 96, 224, 1),
            player_panel_cars: sheet("scenecar", 96, 64, 6),
            player_panel_parts: sheet("statpop4", 20, 10, 6),
            loan_shark: sheet("dealer2b", 96, 96, 1),
            drug_dealer: sheet("drugdeal", 104, 128, 1),
            sponsor: sheet("spons1b", 104, 128, 1),
            hitman: sheet("event_2", 104, 128, 1),
            reaper: sheet("reaper_x", 104, 128, 1),
            car_films,
            part_films,
            repair_film,
            leave_film,

            race_selection_title: sheet("entertx2", 640, 32, 1),
            sign_up_line: sheet("signline", 136, 2, 1),
            preview_title: sheet("prep4", 640, 54, 1),
            preview_drivers: sheet("prepw1", 225, 274, 1),
            challenge_title: sheet("badtit", 440, 16, 1),
            adversary: sheet("badsnap", 256, 228, 1),
            escape_box: sheet("escbox", 115, 104, 1),
        }
    }
}
