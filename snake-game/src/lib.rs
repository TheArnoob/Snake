mod game;
pub mod game_with_menu;
mod internal;
mod menu;
pub mod save;
mod snakelogic;
pub mod traits;

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Copy, PartialEq, Serialize, Deserialize)]
/// This enum gives the direction.
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    /// This is when you aren't moving
    None,
}
