#[derive(Debug, PartialEq, Default, Clone)]
#[must_use]
/// This enum tells whether the game is over or not
pub enum GameResult {
    #[default]
    NoOp,
    GameOver,
    Won,
}

impl GameResult {
    /// Gives a [`bool`] .
    /// If the game is over, it gives [`true`].
    /// If the game is not over, it gives [`false`].
    pub fn is_over(&self) -> bool {
        *self == GameResult::GameOver
    }

    /// Gives a [`bool`].
    /// If the player won (the snake filled the whole board), it gives [`true`].
    /// Otherwise it gives [`false`].
    pub fn is_won(&self) -> bool {
        *self == GameResult::Won
    }

    /// Gives a [`bool`].
    /// If the game has ended (won or lost), it gives [`true`].
    /// Otherwise it gives [`false`].
    pub fn is_finished(&self) -> bool {
        return matches!(self, GameResult::GameOver | GameResult::Won);
    }
}
