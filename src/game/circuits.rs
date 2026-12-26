//! The second half are the same circuits, driven the other way around.

pub const CIRCUITS: usize = 18;
pub const ONE_WAY_CIRCUITS: usize = CIRCUITS / 2;

pub const NAMES: [&str; CIRCUITS] = [
    "Suburbia",
    "Downtown",
    "Utopia",
    "Rock Zone",
    "Snake Alley",
    "Oasis",
    "Velodrome",
    "Holocaust",
    "Bogota",
    "West End",
    "Newark",
    "Complex",
    "Hell Mountain",
    "Desert Run",
    "Palm Side",
    "Eidolon",
    "Toxic Dump",
    "Borneo",
];

/// Each half from easy to hard.
pub const ORDER: [usize; CIRCUITS] = [0, 7, 5, 3, 4, 2, 8, 1, 6, 9, 16, 14, 12, 13, 11, 17, 10, 15];
