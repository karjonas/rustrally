//! The cars, and what it costs to buy, improve and repair them.

pub const CAR_TYPES: usize = 6; // the ones to buy

/// What can be better than it is at first, each up to its own level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Engine,
    Tire,
    Armour,
}

pub const PARTS: [Part; 3] = [Part::Engine, Part::Tire, Part::Armour];

pub struct Model {
    pub name: &'static str,
    pub file: &'static str, // how the names of its pictures start
    pub cost: i32,
    pub repair_cost: i32,        // of a tenth of the car
    pub speeds: &'static [i32],  // in miles per hour, for each engine
    prices: [&'static [i32]; 3], // of the levels from 1 on
}

impl Model {
    /// There is one for each level that this car can have.
    pub fn prices(&self, part: Part) -> &'static [i32] {
        self.prices[part as usize]
    }
}

const DELIVERATOR_PRICES: [&[i32]; 3] = [&[7550, 11750, 15800, 22450], &[6000, 8500, 9750, 12500], &[5525, 7250, 12525, 15505]];

/// The last one belongs to the Adversary.
pub static MODELS: [Model; CAR_TYPES + 1] = [
    Model {
        name: "Vagabond",
        file: "KUPLA",
        cost: 500,
        repair_cost: 45,
        speeds: &[55, 60],
        prices: [&[1000], &[500, 1000], &[200]],
    },
    Model {
        name: "Dervish",
        file: "PICKUP",
        cost: 2500,
        repair_cost: 125,
        speeds: &[65, 70, 75],
        prices: [&[1250, 2500], &[1000, 2000], &[200, 600]],
    },
    Model {
        name: "Sentinel",
        file: "SEDAN",
        cost: 6500,
        repair_cost: 375,
        speeds: &[80, 85, 90],
        prices: [&[2500, 3750], &[2500, 3000, 4000], &[1000, 1200]],
    },
    Model {
        name: "Shrieker",
        file: "CAMARO",
        cost: 11500,
        repair_cost: 575,
        speeds: &[95, 100, 105, 110],
        prices: [&[2500, 3750, 5000], &[2500, 3000, 4000], &[2025, 3925, 5950]],
    },
    Model {
        name: "Wraith",
        file: "PORCHE",
        cost: 25000,
        repair_cost: 825,
        speeds: &[115, 120, 125, 130],
        prices: [&[5000, 7500, 10000], &[4000, 5500, 6000, 7500], &[3200, 4550, 6950]],
    },
    Model {
        name: "Deliverator",
        file: "LOTUS",
        cost: 45000,
        repair_cost: 1625,
        speeds: &[140, 145, 150, 155, 160],
        prices: DELIVERATOR_PRICES,
    },
    Model {
        name: "AdversaryCar",
        file: "SPECIAL",
        cost: 45000,
        repair_cost: 1625,
        speeds: &[140, 145, 150, 155, 160],
        prices: DELIVERATOR_PRICES,
    },
];
