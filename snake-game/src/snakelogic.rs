use std::collections::VecDeque;

use rand::Rng;

use crate::{Direction, internal::GameResult};

const DEFAULT_GROWTH: usize = 4;

#[derive(Debug, PartialEq, Clone)]
/// The overall Snake Game State.
pub struct SnakeLogic {
    /// **This is a vector showing all the squares where the snake is.**
    position_snake: VecDeque<(usize, usize)>,
    position_food: (usize, usize),
    direction: Direction,
    height: usize,
    width: usize,
    /// The amount of growth squares missing to be covered before you move normally.
    amount_of_growth: usize,
    growth_per_food: usize,
    /// **A boolean that indicates whether you can change direction or not.
    /// After you change direction, it is false. Default is true**
    can_change_direction: bool,
}

impl SnakeLogic {
    pub const MIN_WIDTH: usize = 5;
    pub const MIN_HEIGHT: usize = 5;
    pub const MAX_WIDTH: usize = 150;
    pub const MAX_HEIGHT: usize = 150;
    /// **This function creates a new instance with the given height and width.
    /// It will return [`None`] if the width or height are out of a specific boundary (MIN or MAX height or width).**
    pub fn new(width: usize, height: usize) -> Option<Self> {
        if width < Self::MIN_WIDTH
            || height < Self::MIN_HEIGHT
            || width > Self::MAX_WIDTH
            || height > Self::MAX_HEIGHT
        {
            return None;
        }
        let position_snake = vec![Self::generate_initial_snake(width, height)].into();
        let position_food = Self::generate_food_inner(width, height, &position_snake);
        Some(SnakeLogic {
            position_snake,
            direction: Direction::None,
            position_food,
            height,
            width,
            amount_of_growth: 0,
            growth_per_food: DEFAULT_GROWTH,
            can_change_direction: true,
        })
    }
    /// **This function changes [`self`] s direction.
    /// It won't change the direction if you let it change to the opposite direction or if you let it change to the same direction it already has.**
    pub fn change_direction(&mut self, direction: Direction) {
        if !self.can_change_direction {
            return;
        }

        match self.direction {
            Direction::Up => match direction {
                Direction::Up => return,
                Direction::Down => return,
                Direction::Left => self.direction = Direction::Left,

                Direction::Right => self.direction = Direction::Right,

                Direction::None => return,
            },
            Direction::Down => match direction {
                Direction::Up => return,
                Direction::Down => return,
                Direction::Left => self.direction = Direction::Left,

                Direction::Right => self.direction = Direction::Right,

                Direction::None => return,
            },
            Direction::Left => match direction {
                Direction::Up => self.direction = Direction::Up,

                Direction::Down => self.direction = Direction::Down,

                Direction::Left => return,
                Direction::Right => return,
                Direction::None => return,
            },
            Direction::Right => match direction {
                Direction::Up => self.direction = Direction::Up,

                Direction::Down => self.direction = Direction::Down,

                Direction::Left => return,
                Direction::Right => return,
                Direction::None => return,
            },
            Direction::None => match direction {
                Direction::Up => self.direction = Direction::Up,

                Direction::Down => self.direction = Direction::Down,

                Direction::Left => self.direction = Direction::Left,

                Direction::Right => self.direction = Direction::Right,

                Direction::None => return,
            },
        }
        self.can_change_direction = false;
    }

    /// The cell the head would move into on the next step, or `None` when
    /// that cell is off the board.
    pub fn new_head(&self) -> Option<(usize, usize)> {
        let head = *self.position_snake.back().unwrap();
        let new_head = match self.direction {
            Direction::Up => (head.0, head.1.checked_sub(1)?),
            Direction::Down => (head.0, head.1 + 1),
            Direction::Left => (head.0.checked_sub(1)?, head.1),
            Direction::Right => (head.0 + 1, head.1),
            Direction::None => head,
        };

        if new_head.0 >= self.width() || new_head.1 >= self.height() {
            return None;
        }

        Some(new_head)
    }

    fn abstract_next_step(&mut self) -> GameResult {
        let new_head = match self.new_head() {
            Some(h) => h,
            None => return GameResult::GameOver,
        };
        if self.snake().contains(&new_head) && self.direction != Direction::None {
            // Chasing your own tail is allowed: moving onto the cell the tail
            // currently occupies is fine as long as the tail vacates that cell
            // this step (no pending growth). While growing, the tail stays put,
            // so hitting it is still game over.
            let tail_vacates = self.amount_of_growth == 0;
            if !(self.position_snake.front() == Some(&new_head) && tail_vacates) {
                return GameResult::GameOver;
            }
        }
        self.position_snake.push_back(new_head);
        if self.amount_of_growth == 0 {
            self.position_snake.pop_front();
        } else {
            self.amount_of_growth -= 1;
        }

        // Win condition: the snake now covers every cell of the board.
        // Checked before generating new food because there is no free cell
        // left for it (`generate_food_inner` would loop forever).
        if self.position_snake.len() >= self.width * self.height {
            return GameResult::Won;
        }

        if new_head == self.food() {
            self.amount_of_growth += self.growth_per_food;
            self.position_food = self.generate_food();
        }
        GameResult::NoOp
    }
    /// **This function moves the snake by the number of steps in the args based on the direction of** [`self`] **and returns whether the game is over or not.
    /// It also alters** [`self`] **s snake position and may alter food position.**
    pub fn next_step(&mut self) -> GameResult {
        self.can_change_direction = true;
        self.abstract_next_step()
    }

    /// Restores a previously saved state (see `save::SavedGame`). The caller
    /// is responsible for validating the state against this board first.
    pub fn restore(
        &mut self,
        snake: Vec<(usize, usize)>,
        food: (usize, usize),
        direction: Direction,
        growth_pending: usize,
        growth_per_food: usize,
    ) {
        self.position_snake = snake.into();
        self.position_food = food;
        self.direction = direction;
        self.amount_of_growth = growth_pending;
        self.growth_per_food = growth_per_food;
        // A restored game may be steered immediately.
        self.can_change_direction = true;
    }

    pub fn snake(&self) -> &VecDeque<(usize, usize)> {
        &self.position_snake
    }
    pub fn food(&self) -> (usize, usize) {
        self.position_food
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Growth squares still to be applied after the next move.
    pub fn amount_of_growth(&self) -> usize {
        self.amount_of_growth
    }

    /// Sets the squares added per food eaten (the Custom difficulty uses
    /// this for its user-chosen growth).
    pub fn set_growth_per_food(&mut self, growth_per_food: usize) {
        self.growth_per_food = growth_per_food;
    }

    /// Squares added per food eaten.
    pub fn growth_per_food(&self) -> usize {
        self.growth_per_food
    }

    fn random_square(width: usize, height: usize) -> (usize, usize) {
        let square_x = rand::rng().random_range(0..width);
        let square_y = rand::rng().random_range(0..height);
        (square_x, square_y)
    }

    /// **This generates the snake in a random place.**
    fn generate_initial_snake(width: usize, height: usize) -> (usize, usize) {
        Self::random_square(width, height)
    }

    /// **This generates the food in a random place.**
    pub fn generate_food(&self) -> (usize, usize) {
        Self::generate_food_inner(self.width, self.height, self.snake())
    }

    /// **This generates the food in a random place.**
    fn generate_food_inner(
        width: usize,
        height: usize,
        snake: &VecDeque<(usize, usize)>,
    ) -> (usize, usize) {
        loop {
            let (food_x, food_y) = Self::random_square(width, height);
            if snake.contains(&(food_x, food_y)) {
                continue;
            } else {
                return (food_x, food_y);
            }
        }
    }
}

// Test-only seams: the tests live in a separate module and cannot touch the
// private fields directly. These methods exist only in test builds.
#[cfg(test)]
impl SnakeLogic {
    /// Whether a direction change is allowed before the next step.
    pub fn can_change_direction(&self) -> bool {
        self.can_change_direction
    }

    pub fn set_position_snake(&mut self, snake: impl IntoIterator<Item = (usize, usize)>) {
        self.position_snake = snake.into_iter().collect();
    }

    pub fn set_position_food(&mut self, food: (usize, usize)) {
        self.position_food = food;
    }

    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }

    pub fn set_amount_of_growth(&mut self, growth: usize) {
        self.amount_of_growth = growth;
    }
}
