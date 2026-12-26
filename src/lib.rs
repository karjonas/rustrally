//! Death Rally, moved from C to Rust.
//!
//! Classic mode comes first: the game has to play like the original, number by number. The sums are
//! done in `f64` and stored in `f32` where the original does so, and the recordings of `examples/replay.rs`
//! check the result.

/// Of this program, for its window and its log.
pub const NAME: &str = "Rust Rally";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Empty if nobody knows it.
pub const COMMIT: &str = env!("RUSTRALLY_COMMIT");

mod animations;
pub mod archive;
pub mod computer;
pub mod diagnostics;
pub mod drawing;
pub mod files;
pub mod game;
pub mod haf;
pub mod install;
pub mod logo;
pub mod lzw;
pub mod menus;
pub mod numbers;
pub mod race;
pub mod race_loop;
pub mod random;
pub mod snapshot;
pub mod sound;
pub mod system;
pub mod texts;
