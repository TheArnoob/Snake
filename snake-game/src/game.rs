use crate::Direction;
use crate::internal::GameResult;
use crate::snakelogic::SnakeLogic;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use web_time::{Duration, Instant};

#[derive(Debug)]
pub struct SnakeGame {
    snake_logic: SnakeLogic,
    difficulty: GameDifficulty,
    now: Instant,
    paused: bool,
    last_logic_update: Instant,
    last_game_result: GameResult,
    timestep: Duration,
}

/// The longest catch-up (in steps) after a slow frame or freeze; larger
/// gaps resync the clock instead.
pub const MAX_CATCH_UP_STEPS: usize = 10;

impl Default for SnakeGame {
    fn default() -> Self {
        // A default game is a Normal-difficulty game
        Self::new(GameDifficulty::Normal)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum GameDifficulty {
    Hard,
    Normal,
    Easy,
    Extreme,
    Insane,
    VeryEasy,
    Simple,
    ExtremelyEasy,
    /// User-set board size, speed and growth (see `SnakeGame::custom`); its
    /// values live on the game instance, not on this enum.
    Custom,
}

impl GameDifficulty {
    pub const TIMESTEP_NORMAL: Duration = Duration::from_millis(100);
    pub const TIMESTEP_EASY: Duration = Duration::from_millis(200);
    pub const TIMESTEP_HARD: Duration = Duration::from_millis(50);
    pub const TIMESTEP_EXTREME: Duration = Duration::from_millis(40);
    pub const TIMESTEP_INSANE: Duration = Duration::from_millis(30);
    pub const TIMESTEP_VERYEASY: Duration = Duration::from_millis(400);
    pub const TIMESTEP_EXTREMELYEASY: Duration = Duration::from_millis(500);
    pub const TIMESTEP_SIMPLE: Duration = Duration::from_millis(150);

    pub fn timestep(&self) -> Duration {
        match self {
            GameDifficulty::Hard => Self::TIMESTEP_HARD,
            GameDifficulty::Normal => Self::TIMESTEP_NORMAL,
            GameDifficulty::Easy => Self::TIMESTEP_EASY,
            GameDifficulty::Extreme => Self::TIMESTEP_EXTREME,
            GameDifficulty::Insane => Self::TIMESTEP_INSANE,
            GameDifficulty::VeryEasy => Self::TIMESTEP_VERYEASY,
            GameDifficulty::Simple => Self::TIMESTEP_SIMPLE,
            GameDifficulty::ExtremelyEasy => Self::TIMESTEP_EXTREMELYEASY,
            // A custom game's speed is per-instance (see `SnakeGame::custom`);
            // this fallback is only used if `new` is called with Custom.
            GameDifficulty::Custom => Self::TIMESTEP_NORMAL,
        }
    }

    pub fn game_size(&self) -> (usize, usize) {
        match self {
            GameDifficulty::Hard => (35, 35),
            GameDifficulty::Normal => (25, 25),
            GameDifficulty::Easy => (15, 15),
            GameDifficulty::Extreme => (45, 45),
            GameDifficulty::Insane => (55, 55),
            GameDifficulty::VeryEasy => (8, 8),
            GameDifficulty::ExtremelyEasy => (5, 5),
            GameDifficulty::Simple => (20, 20),
            // A custom game's size is per-instance (see `SnakeGame::custom`);
            // this fallback is only used if `new` is called with Custom.
            GameDifficulty::Custom => Self::Normal.game_size(),
        }
    }
}

impl SnakeGame {
    pub fn new(difficulty: GameDifficulty) -> SnakeGame {
        let (width, height) = difficulty.game_size();
        let snake_logic = SnakeLogic::new(width, height).expect("Cannot fail");
        let now = Instant::now();

        SnakeGame {
            snake_logic,
            difficulty,
            now,
            paused: false,
            last_logic_update: Instant::now(),
            last_game_result: GameResult::NoOp,
            timestep: difficulty.timestep(),
        }
    }

    /// Creates a custom-difficulty game with user-chosen board size, speed
    /// and growth. Returns None for a size outside SnakeLogic's bounds, zero
    /// growth, or a zero timestep.
    pub fn custom(
        width: usize,
        height: usize,
        growth_per_food: usize,
        timestep: Duration,
    ) -> Option<SnakeGame> {
        if growth_per_food == 0 || timestep.is_zero() {
            return None;
        }
        let mut snake_logic = SnakeLogic::new(width, height)?;
        snake_logic.set_growth_per_food(growth_per_food);
        Some(SnakeGame {
            snake_logic,
            difficulty: GameDifficulty::Custom,
            now: Instant::now(),
            paused: false,
            last_logic_update: Instant::now(),
            last_game_result: GameResult::NoOp,
            timestep,
        })
    }

    pub fn difficulty(&self) -> GameDifficulty {
        self.difficulty
    }

    /// Growth squares still to be applied after the next move.
    pub fn growth_pending(&self) -> usize {
        self.snake_logic.amount_of_growth()
    }

    /// Squares added per food eaten.
    pub fn growth_per_food(&self) -> usize {
        self.snake_logic.growth_per_food()
    }

    /// Milliseconds between logic steps at the current speed.
    pub fn timestep(&self) -> Duration {
        self.timestep
    }

    pub fn height(&self) -> usize {
        self.snake_logic.height()
    }

    pub fn width(&self) -> usize {
        self.snake_logic.width()
    }

    pub fn food(&self) -> (usize, usize) {
        self.snake_logic.food()
    }

    pub fn snake(&self) -> &VecDeque<(usize, usize)> {
        self.snake_logic.snake()
    }

    pub fn direction(&self) -> Direction {
        self.snake_logic.direction()
    }

    /// Restores a previously saved state (see `save::SavedGame`). The game
    /// must have been created at the same difficulty as the save.
    pub fn restore_state(
        &mut self,
        snake: Vec<(usize, usize)>,
        food: (usize, usize),
        direction: Direction,
        growth_pending: usize,
        growth_per_food: usize,
        timestep: Duration,
    ) {
        self.snake_logic
            .restore(snake, food, direction, growth_pending, growth_per_food);
        self.timestep = timestep;
        // A restored game is playable again and starts paused.
        self.last_game_result = GameResult::NoOp;
        self.paused = true;
        let now = Instant::now();
        self.now = now;
        self.last_logic_update = now;
    }

    pub fn change_direction(&mut self, direction: Direction) {
        self.snake_logic.change_direction(direction)
    }

    pub fn change_paused(&mut self) {
        self.paused = !self.paused;
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// The number of foods eaten, derived from the snake's length:
    /// it starts at 1 and grows by `growth_per_food` per food.
    pub fn score(&self) -> usize {
        (self.snake().len() - 1) / self.snake_logic.growth_per_food()
    }

    pub fn is_over(&self) -> bool {
        self.last_game_result.is_over()
    }

    pub fn is_won(&self) -> bool {
        self.last_game_result.is_won()
    }

    /// Advances the game clock and steps the snake once per elapsed
    /// timestep. Returns whether any step ran (the caller marks the frame
    /// dirty for redraw; a paused game only moves the clock).
    pub fn update(&mut self, now: web_time::Instant) -> bool {
        if self.last_game_result.is_finished() {
            return false;
        }
        self.now = now;
        // Step once per timestep, catching up on slow frames so the snake
        // always moves at the difficulty's speed. A paused game only moves
        // the clock. The clock keeps a fixed grid (+= timestep) instead of
        // jumping to `now`, so the step rate does not drift with frames.
        let mut steps = 0;
        let mut stepped = false;
        while now - self.last_logic_update > self.timestep && steps < MAX_CATCH_UP_STEPS {
            self.last_logic_update += self.timestep;
            if !self.is_paused() {
                self.last_game_result = self.snake_logic.next_step();
                stepped = true;
                if self.last_game_result.is_finished() {
                    break;
                }
            }
            steps += 1;
        }
        // Still far behind after the cap (e.g. the process was suspended):
        // skip the rest of the gap instead of accumulating it, so a long
        // freeze cannot make the snake jump to its death.
        if now - self.last_logic_update > self.timestep {
            self.last_logic_update = now;
        }
        stepped
    }
}
