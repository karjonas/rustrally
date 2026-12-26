//! The panel at the right of the shop: the player's car, its parts, the money and the rank.

use super::Menus;
use super::colours::COLOURS_OF_CAR;
use super::text::Font;
use crate::game::cars::{PARTS, Part};
use crate::game::drivers::WRECKED;

const X: i32 = 544;
const MIDDLE: i32 = X + 48;

impl Menus {
    fn draw_part(&mut self, part: Part, y: i32) {
        const NO_PART: usize = 4;
        let player = self.game.player();
        let (level, places) = (player.level(part), player.model().prices(part).len());
        for place in 0..places.max(level) {
            let picture = self.pictures.player_panel_parts.at(if place < level { place } else { NO_PART });
            self.screen.draw_solid(picture, X + 3 + 23 * place as i32, y);
        }
    }

    fn draw_damage(&mut self) {
        const WIDTH: i32 = 44;
        const COLOUR: u8 = 63;
        let damage = self.game.player().damage;
        let width = (damage.clamp(0, WRECKED) * WIDTH + WRECKED - 1) / WRECKED;
        self.screen.fill(X + 4, 306, width, 5, COLOUR);
        self.screen.write_left_of(Font::SmallBright, &damage.to_string(), 623, 302);
    }

    /// Also shows the colour of the car, unless the menus are black: then it comes with the fade like the rest, and
    /// does not flash before it, as it did in the original.
    pub(super) fn draw_player_panel(&mut self) {
        const MOST_MONEY: i32 = 9_999_999;
        let player = self.game.player_mut();
        player.money = player.money.min(MOST_MONEY);
        let player = *player;
        if self.computer.window.colours[COLOURS_OF_CAR].iter().any(|colour| *colour != [0; 3]) {
            self.show_colour_of_car(player.colour as usize);
        }
        let screen = &mut self.screen;
        screen.draw_solid(self.pictures.player_panel.at(0), X, 125);
        screen.draw_solid(self.pictures.player_panel_cars.at(player.car()), X, 141);
        screen.write_centred_in(Font::Medium, &player.name(), X, 96, 126);
        screen.write_centred_in(Font::SmallBright, &format!("${}", player.money), X, 96, 205);
        let speed = player.model().speeds[player.level(Part::Engine)];
        screen.write(Font::Medium, &format!("{speed:3}"), MIDDLE + 16, 319);
        screen.write(Font::Medium, &format!("{:>3}", format!("#{}", player.rank)), MIDDLE + 16, 334);
        self.draw_damage();
        for (part, y) in PARTS.into_iter().zip([233, 257, 281]) {
            self.draw_part(part, y);
        }
    }
}
