//! What the player buys in the shop and the black market.

use super::cars::{CAR_TYPES, MODELS, Part};
use super::drivers::{NO_LOAN, WRECKED};
use super::{Game, Goods, MOST_MINES};

const REPAIR_STEP: i32 = 10; // in percent

//--- Repairs ----------------------------------------------------------------

impl Game {
    /// With weapons in the game, repairs cost half as much.
    fn repair_price(&self, price: i32) -> i32 {
        if self.uses_weapons { price / 2 } else { price }
    }

    /// Of a tenth of the car.
    pub fn price_of_repair(&self) -> i32 {
        self.repair_price(self.player().model().repair_cost)
    }

    fn price_of_damage(&self, damage: i32) -> i32 {
        self.repair_price(damage * (self.player().model().repair_cost / REPAIR_STEP))
    }

    pub fn next_repair(&self) -> i32 {
        self.player().damage.min(REPAIR_STEP)
    }

    pub fn price_of_next_repair(&self) -> i32 {
        let damage = self.player().damage;
        if damage >= REPAIR_STEP { self.price_of_repair() } else { self.price_of_damage(damage) }
    }

    pub fn repair(&mut self) {
        let price = self.price_of_next_repair();
        let player = self.player_mut();
        player.damage = (player.damage - REPAIR_STEP).max(0);
        player.money -= price;
        player.car_money_cost += price;
    }
}

//--- Parts and cars ---------------------------------------------------------

impl Game {
    /// `None` if the car cannot have more.
    pub fn price_of_part(&self, part: Part) -> Option<i32> {
        let player = self.player();
        player.model().prices(part).get(player.level(part)).copied()
    }

    pub fn buy_part(&mut self, part: Part) {
        if let Some(price) = self.price_of_part(part) {
            let player = self.player_mut();
            player.money -= price;
            player.car_money_cost += price;
            player.improve(part);
        }
    }

    /// A quarter of what was paid for the car, less the repairs it needs.
    pub fn refund(&self) -> i32 {
        let player = self.player();
        let quarter = (player.car_money_cost as f64 * 0.25).ceil() as i32;
        (quarter - self.price_of_damage(player.damage)).max(0)
    }

    pub fn change_car(&mut self, car: usize, refund: i32) {
        let cost = MODELS[car].cost;
        let player = self.player_mut();
        player.car_type = car as i32;
        player.money += refund - cost;
        player.car_money_cost = cost;
        (player.damage, player.engine, player.tire, player.armour) = (0, 0, 0, 0);
    }
}

//--- The black market -------------------------------------------------------

const LOANS: [i32; 5] = [12000, 9000, 6000, 3000, 1500]; // by `loan_type`
const DEBTS: [i32; 5] = [18000, 13500, 9000, 4500, 2250]; // when the time is over
const RACES_OF_LOAN: i32 = 3;

impl Game {
    pub fn price_of_goods(&self, goods: Goods) -> i32 {
        const PRICES: [[i32; 4]; CAR_TYPES] = [
            [150, 200, 275, 250],
            [200, 225, 350, 325],
            [450, 500, 675, 550],
            [500, 550, 625, 570],
            [1250, 1750, 2250, 2125],
            [2525, 2750, 3275, 2625],
        ];
        PRICES[self.player().car()][goods as usize]
    }

    pub fn buy_goods(&mut self, goods: Goods) {
        let price = self.price_of_goods(goods);
        self.is_in_stock[goods as usize] = false;
        let player = self.player_mut();
        player.money -= price;
        match goods {
            Goods::Mines => player.mines = MOST_MINES,
            Goods::Spikes => player.spikes = 1,
            Goods::Rocket => player.rocket = 1,
            Goods::Sabotage => player.sabotage = 1,
        }
    }

    pub fn has_loan(&self) -> bool {
        self.player().loan_races != -1
    }

    /// A better car gets a larger loan. The first one only sees the offer for the second one.
    pub fn loan_for_car(&self) -> usize {
        CAR_TYPES - 1 - self.player().car().max(1)
    }

    pub fn borrow(&mut self) {
        let loan = self.loan_for_car();
        let player = self.player_mut();
        player.loan_races = 1;
        player.loan_type = loan as i32;
        player.money += LOANS[loan];
    }

    /// A sixth of the loan is added for every race.
    pub fn loan_due(&self) -> i32 {
        let player = self.player();
        let loan = LOANS[player.loan_type.max(0) as usize];
        loan + (player.loan_races - 1) * (loan / 2 / RACES_OF_LOAN)
    }

    pub fn pay_back(&mut self) {
        self.player_mut().money -= self.loan_due();
        self.forget_loan();
    }

    pub fn forget_loan(&mut self) {
        let player = self.player_mut();
        player.loan_races = -1;
        player.loan_type = NO_LOAN;
    }

    /// The loan shark comes for the money. Returns whether the player had it.
    pub fn settle_loan(&mut self) -> bool {
        let player = self.player_mut();
        let debt = if player.loan_type == NO_LOAN { 0 } else { DEBTS[player.loan_type as usize] };
        let can_pay = player.money >= debt;
        if can_pay {
            player.money -= debt;
        } else {
            self.lose_engine_or_money();
        }
        can_pay
    }
}

//--- Paying for mistakes ----------------------------------------------------

impl Game {
    /// Who cannot pay loses a part of the engine, or half of the money if there is none.
    fn lose_engine_or_money(&mut self) {
        let player = self.player_mut();
        if player.engine > 0 {
            player.engine -= 1;
        } else {
            player.money /= 2;
        }
    }

    pub fn pay_fine(&mut self, fine: i32) {
        if self.player().money < fine {
            self.lose_engine_or_money();
        } else {
            self.player_mut().money -= fine;
        }
    }

    pub fn has_wreck(&self) -> bool {
        self.player().damage == WRECKED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut game = Game::default();
        game.start(&mut || 5);
        game
    }

    #[test]
    fn a_new_car_costs_less_with_the_old_one() {
        let mut game = game();
        assert_eq!((game.player().money, game.refund()), (495, 125));
        game.player_mut().money = 3000;
        game.buy_part(Part::Engine);
        assert_eq!((game.player().money, game.refund(), game.price_of_part(Part::Engine)), (2000, 375, None));
        game.player_mut().damage = 25;
        assert_eq!(game.refund(), 375 - 25 * 4 / 2);
        game.change_car(1, 325);
        assert_eq!((game.player().money, game.player().damage, game.player().engine), (2000 + 325 - 2500, 0, 0));
    }

    #[test]
    fn small_damage_costs_less() {
        let mut game = game();
        game.uses_weapons = false;
        game.player_mut().damage = 14;
        assert_eq!((game.next_repair(), game.price_of_next_repair()), (10, 45));
        game.repair();
        assert_eq!((game.next_repair(), game.price_of_next_repair()), (4, 16));
        game.repair();
        assert_eq!((game.player().damage, game.player().money), (0, 495 - 45 - 16));
    }

    #[test]
    fn a_loan_grows_with_every_race() {
        let mut game = game();
        game.player_mut().car_type = 5;
        game.borrow();
        assert_eq!((game.player().money, game.loan_due()), (12495, 12000));
        game.player_mut().loan_races = 3;
        assert_eq!(game.loan_due(), 16000);
        game.player_mut().loan_races = 4;
        game.player_mut().engine = 1;
        assert!(!game.settle_loan());
        assert_eq!((game.player().money, game.player().engine), (12495, 0));
        assert!(!game.settle_loan());
        assert_eq!(game.player().money, 6247);
    }
}
