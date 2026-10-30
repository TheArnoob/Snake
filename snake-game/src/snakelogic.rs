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

    fn new_head(&self) -> Option<(usize, usize)> {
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

    #[allow(dead_code)]
    pub fn direction(&self) -> Direction {
        self.direction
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
    fn generate_food(&self) -> (usize, usize) {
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
#[cfg(test)]
mod tests {
    use crate::Direction;

    use super::*;

    #[test]
    fn next_step_many_steps() {
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.growth_per_food = 2;
            logic.direction = Direction::Right;
            logic.position_snake = vec![(0, 0)].into();
            logic.position_food = (24, 24);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(1usize, 0usize)]);
            logic.position_snake = vec![(0, 0)].into();
            logic.position_food = (1, 0);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(1usize, 0usize)]);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(1, 0), (2, 0)]);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(1, 0), (2, 0), (3, 0)]);
            logic.position_food = (24, 24);
            logic.position_snake = [(1, 0), (2, 0), (3, 0)].into();
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.growth_per_food = 2;
            logic.direction = Direction::Right;
            logic.position_snake = [(1, 0), (2, 0), (3, 0)].into();
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(2, 0), (3, 0), (4, 0)])
        }
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.growth_per_food = 2;

            logic.direction = Direction::Left;
            logic.position_snake = vec![(24, 24)].into();
            logic.position_food = (23, 24);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(23, 24)]);
            logic.position_snake = vec![(24, 24)].into();
            logic.position_food = (0, 0);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(24, 24), (23, 24)]);

            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(24, 24), (23, 24), (22, 24)]);

            assert!(!logic.next_step().is_over());
            assert_eq!(logic.amount_of_growth, 0);
            assert_eq!(*logic.snake(), [(23, 24), (22, 24), (21, 24)]);
            assert!(!logic.next_step().is_over());

            assert_eq!(*logic.snake(), [(22, 24), (21, 24), (20, 24)])
        }
        {
            {
                let mut logic = SnakeLogic::new(25, 25).unwrap();
                logic.growth_per_food = 2;

                logic.direction = Direction::Down;
                logic.position_snake = vec![(0, 0)].into();
                assert!(!logic.next_step().is_over());
                assert_eq!(*logic.snake(), [(0, 1)]);
            }
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.position_food = (24, 24);
            logic.direction = Direction::Down;
            logic.position_snake = vec![(0, 0)].into();
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(0usize, 1usize)]);
            assert!(!logic.next_step().is_over());

            assert_eq!(*logic.snake(), [(0, 2)]);
            logic.position_food = (0, 3);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(0, 3)]);

            assert!(!logic.next_step().is_over());

            assert_eq!(*logic.snake(), [(0, 3), (0, 4)]);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(0, 3), (0, 4), (0, 5)])
        }

        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.growth_per_food = 2;

        logic.direction = Direction::Up;
        logic.position_snake = vec![(24, 24)].into();
        logic.position_food = (0, 0);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 23)]);
        logic.position_snake = vec![(24, 24)].into();
        logic.position_food = (0, 0);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 23)]);
        logic.position_food = (24, 22);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 22)]);
        logic.position_food = (0, 0);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 22), (24, 21)]);

        logic.position_food = (0, 0);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 22), (24, 21), (24, 20)]);
        logic.position_food = (0, 0);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 21), (24, 20), (24, 19)])
    }

    #[test]
    fn next_step_right() {
        {
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.growth_per_food = 1;
            logic.position_snake = vec![(2, 0), (1, 0), (0, 0), (0, 1)].into();
            logic.position_food = (1, 1);
            logic.direction = Direction::Right;
            assert_eq!(logic.next_step(), GameResult::NoOp);
            assert_eq!(logic.direction(), Direction::Right);
            let x: VecDeque<(usize, usize)> = vec![(1, 0), (0, 0), (0, 1), (1, 1)].into();
            assert_eq!(*logic.snake(), x);
        }
        {
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.position_snake = vec![(2, 3), (2, 2), (2, 1), (2, 0)].into();
            logic.growth_per_food = 1;

            assert_eq!(logic.height(), 10);
            assert_eq!(logic.width(), 10);
            assert_eq!(logic.direction(), Direction::None);
            logic.direction = Direction::Right;

            let next = logic.next_step();
            assert!(!next.is_over());
            assert_eq!(
                *logic.snake(),
                vec![(2usize, 2usize), (2, 1), (2, 0), (3, 0)]
            );
        }
        {
            // Initial snake state.
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.position_snake = vec![(2, 2), (2, 1), (2, 0), (3, 0)].into();
            logic.growth_per_food = 1;

            assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

            // Snake hits wall.
            logic.position_snake = vec![(1, 3), (1, 2), (1, 1), (10, 10)].into();
            logic.direction = Direction::Right;

            assert!(logic.next_step().is_over());

            // Chasing the tail: moving onto the cell the tail vacates this step is allowed.
            logic.position_snake = vec![(2, 3), (2, 2), (1, 2), (1, 3)].into();
            logic.direction = Direction::Right;

            assert!(!logic.next_step().is_over());
            assert_eq!(
                *logic.snake(),
                vec![(2usize, 2usize), (1, 2), (1, 3), (2, 3)]
            );

            // Normal.
            logic.position_snake = vec![(2, 0), (2, 1), (3, 1), (3, 0)].into();
            logic.direction = Direction::Right;
            assert!(!logic.next_step().is_over())
        }
    }

    #[test]
    fn next_step_up() {
        {
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.position_snake = vec![(0, 2), (1, 2), (2, 2), (2, 1)].into();
            logic.position_food = (2, 0);
            logic.growth_per_food = 1;

            logic.direction = Direction::Up;
            let next = logic.next_step();
            assert_eq!(logic.direction(), Direction::Up);
            assert!(!next.is_over());
            assert_eq!(*logic.snake(), vec![(1, 2), (2, 2), (2, 1), (2, 0)]);
        }
        {
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.position_snake = vec![(2, 3), (2, 2), (2, 1), (2, 0)].into();
            logic.growth_per_food = 1;

            assert_eq!(logic.height(), 10);
            assert_eq!(logic.width(), 10);
            assert_eq!(logic.direction(), Direction::None);
            logic.direction = Direction::Up;
            logic.position_snake = vec![(0, 0)].into();
            let next = logic.next_step();
            assert!(next.is_over());
        }
        {
            // Initial state.
            let mut logic = SnakeLogic::new(10, 10).unwrap();
            logic.position_snake = vec![(2, 2), (2, 1), (2, 0), (3, 0)].into();
            logic.growth_per_food = 1;

            assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
            // snake hits wall
            logic.position_snake = vec![(1, 3), (1, 2), (1, 1), (1, 0)].into();
            logic.direction = Direction::Up;

            assert!(logic.next_step().is_over());
            // snake hits self.
            logic.position_snake = vec![(2, 3), (2, 2), (1, 2), (1, 3)].into();
            logic.direction = Direction::Up;

            assert!(logic.next_step().is_over());
            // Normal
            logic.position_snake = vec![(0, 2), (1, 2), (2, 2), (2, 1)].into();
            logic.direction = Direction::Up;

            assert!(!logic.next_step().is_over());
        }
    }

    #[test]
    fn next_step_down() {
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.position_snake = vec![(2, 0), (1, 0), (0, 0), (0, 1)].into();
            logic.growth_per_food = 1;

            logic.direction = Direction::Down;
            logic.position_food = (4, 1);
            assert_eq!(logic.next_step(), GameResult::NoOp);
            assert_eq!(logic.direction(), Direction::Down);
            assert_eq!(*logic.snake(), [(1, 0), (0, 0), (0, 1), (0, 2)]);
            logic.position_food = (4, 4);
            logic.position_snake = [(0, 0), (0, 1), (0, 2), (0, 3)].into();
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(0, 1), (0, 2), (0, 3), (0, 4)])
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.growth_per_food = 1;

            logic.position_snake = vec![(2, 3), (2, 2), (2, 1), (2, 0)].into();

            assert_eq!(logic.height(), 5);
            assert_eq!(logic.width(), 5);
            assert_eq!(logic.direction(), Direction::None);
            logic.direction = Direction::Down;

            let next = logic.next_step();
            assert!(next.is_over());
        }
        {
            // Initial snake state.
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.growth_per_food = 1;

            logic.position_snake = vec![(2, 2), (2, 1), (2, 0), (3, 0)].into();
            assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

            // Snake hits wall.
            logic.position_snake = vec![(2, 5), (3, 5), (4, 5), (5, 5)].into();
            logic.direction = Direction::Down;

            assert!(logic.next_step().is_over());

            // Chasing the tail: moving onto the cell the tail vacates this step is allowed.
            logic.position_snake = vec![(1, 4), (2, 4), (2, 3), (1, 3)].into();
            logic.direction = Direction::Down;

            assert!(!logic.next_step().is_over());
            assert_eq!(
                *logic.snake(),
                vec![(2usize, 4usize), (2, 3), (1, 3), (1, 4)]
            );

            // Normal
            logic.position_snake = vec![(4, 0), (3, 0), (2, 0), (1, 0)].into();
            logic.direction = Direction::Down;

            assert!(!logic.next_step().is_over());
        }
    }

    #[test]
    fn next_step_left() {
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.growth_per_food = 1;

            logic.position_snake = vec![(3, 3), (3, 2), (3, 1), (2, 1)].into();
            logic.direction = Direction::Left;
            logic.position_food = (1, 1);
            assert_eq!(logic.next_step(), GameResult::NoOp);
            assert_eq!(logic.direction(), Direction::Left);
            let x: VecDeque<(usize, usize)> = vec![(3, 2), (3, 1), (2, 1), (1, 1)].into();
            assert_eq!(*logic.snake(), x);
            logic.position_food = (4, 3);
            logic.direction = Direction::Left;
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), vec![(3, 2), (3, 1), (2, 1), (1, 1), (0, 1)])
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.growth_per_food = 1;

            logic.position_snake = vec![(3, 0), (2, 0), (1, 0), (0, 0)].into();

            assert_eq!(logic.height(), 5);
            assert_eq!(logic.width(), 5);
            assert_eq!(logic.direction(), Direction::None);
            logic.direction = Direction::Left;

            let next = logic.next_step();
            assert!(next.is_over());
        }
        {
            // Initial snake state.
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.growth_per_food = 1;
            logic.position_snake = vec![(2, 2), (2, 1), (2, 0), (3, 0)].into();
            assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

            // Snake hits self.
            logic.position_snake = vec![(2, 5), (3, 5), (4, 5), (5, 5)].into();
            logic.direction = Direction::Left;

            assert!(logic.next_step().is_over());

            // Snake hits wall.
            logic.position_snake = vec![(0, 3), (0, 2), (0, 1), (0, 0)].into();
            logic.direction = Direction::Left;

            assert!(logic.next_step().is_over());

            // Normal
            logic.position_snake = vec![(4, 1), (3, 1), (2, 1), (1, 1)].into();
            logic.direction = Direction::Left;

            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), vec![(3, 1), (2, 1), (1, 1), (0, 1)])
        }
    }

    #[test]
    fn moving_into_tail() {
        // No pending growth: the tail vacates its cell this step, so chasing
        // your own tail is allowed.
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.position_snake = vec![(2, 3), (2, 2), (1, 2), (1, 3)].into();
        logic.direction = Direction::Right;

        assert_eq!(logic.amount_of_growth, 0);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), vec![(2usize, 2usize), (1, 2), (1, 3), (2, 3)]);

        // Pending growth: the tail stays put this step, so hitting it is game over.
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.position_snake = vec![(2, 3), (2, 2), (1, 2), (1, 3)].into();
        logic.amount_of_growth = 1;
        logic.direction = Direction::Right;

        assert!(logic.next_step().is_over());
    }

    #[test]
    fn filling_the_board_is_a_win() {
        // 5×5 board: the snake covers every cell except (0,0). The head at
        // (1,0) moves Left onto the food in (0,0) while growing, so after
        // this step the snake fills all 25 cells → Won.
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        let mut snake: VecDeque<(usize, usize)> = (0..25)
            .map(|i| (i % 5, i / 5))
            .filter(|c| *c != (0, 0) && *c != (1, 0))
            .collect();
        snake.push_back((1, 0)); // head is at the back of the deque
        logic.position_snake = snake;
        logic.position_food = (0, 0);
        logic.amount_of_growth = 1;
        logic.direction = Direction::Left;

        let result = logic.next_step();
        assert!(result.is_won());
        assert!(!result.is_over());
        assert_eq!(logic.snake().len(), 25);
    }

    #[test]
    fn food_test() {
        let logic = SnakeLogic::new(10, 10).unwrap();

        for _i in 0..50 {
            let food = logic.generate_food();
            assert!(
                !logic.snake().contains(&food),
                "Food {:?} was found in snake: {:?}",
                food,
                logic.snake(),
            );
            assert!(
                food.0 < logic.width(),
                "Food found at row {} but max should be: {}",
                food.0,
                logic.width()
            );
            assert!(
                food.1 < logic.height(),
                "Food found at column {} but max should be: {}",
                food.1,
                logic.height()
            )
        }
    }

    #[test]
    fn change_direction() {
        // Initializing the logic state.
        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.growth_per_food = 1;

        // Checking for initial stop.
        assert_eq!(logic.direction(), Direction::None);
        // Changing first direction
        logic.change_direction(Direction::Right);
        // Checking this is valid
        assert_eq!(logic.direction(), Direction::Right);
        // Checking for lock
        assert!(!logic.can_change_direction);
        // Changing in lock (should not work)
        logic.change_direction(Direction::Up);
        // Checking that lock had prevented change
        assert_eq!(logic.direction(), Direction::Right);
        // Using the GameResult (must_use) and freeing the lock
        logic.position_snake = [(0, 0)].into();
        assert!(!logic.next_step().is_over());
        // Checking that lock is removed
        assert!(logic.can_change_direction);
        // Doing an invalid move
        logic.change_direction(Direction::Left);
        // Checking you cannot go front then back
        assert_eq!(logic.direction(), Direction::Right);
        // Trying to stop moving
        logic.change_direction(Direction::None);
        // Checking you cannot stop moving
        assert_eq!(logic.direction(), Direction::Right)
    }

    #[test]
    fn new_head() {
        ///////////////////////////////////////////////////// Direction None
        {
            let logic = SnakeLogic::new(24, 24).unwrap();
            assert_eq!(logic.new_head(), (logic.snake().back()).copied());
        }
        ///////////////////////////////////////////////////////// Direction Up
        {
            let mut logic = SnakeLogic::new(24, 24).unwrap();
            assert_eq!(logic.new_head(), (logic.snake().back()).copied());
            logic.direction = Direction::Up;
            logic.position_snake = vec![(1, 1)].into();

            assert_eq!(
                logic.new_head().unwrap(),
                (
                    logic.snake().back().unwrap().0,
                    logic.snake().back().unwrap().1 - 1
                )
            );

            assert_eq!(logic.new_head().unwrap(), (1, 0));
        }
        //////////////////////////////////////////////////////////////////// Direction Right
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.direction = Direction::Right;
            logic.position_snake = vec![(1, 1)].into();

            assert_eq!(
                logic.new_head().unwrap(),
                (
                    logic.snake().back().unwrap().0 + 1,
                    logic.snake().back().unwrap().1
                )
            );

            assert_eq!(logic.new_head().unwrap(), (2, 1))
        }
        //////////////////////////////////////////////////////////////////////////// Direction Left
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.direction = Direction::Left;
            logic.position_snake = vec![(1, 1)].into();

            assert_eq!(
                logic.new_head().unwrap(),
                (
                    logic.snake().back().unwrap().0 - 1,
                    logic.snake().back().unwrap().1
                )
            );

            assert_eq!(logic.new_head().unwrap(), (0, 1))
        }
        ////////////////////////////////////////////////////////////////////////////////////////////////// Direction Down
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.direction = Direction::Down;
            logic.position_snake = vec![(1, 1)].into();

            assert_eq!(
                logic.new_head().unwrap(),
                (
                    logic.snake().back().unwrap().0,
                    logic.snake().back().unwrap().1 + 1
                )
            );

            assert_eq!(logic.new_head().unwrap(), (1, 2))
        }
    }
    #[test]
    fn game_status() {
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.direction = Direction::Right;
            logic.position_food = (4, 4);
            logic.position_snake = vec![(0usize, 0usize)].into();
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(logic.next_step().is_over());
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.direction = Direction::Left;
            logic.position_food = (1, 1);
            logic.position_snake = vec![(4usize, 4usize)].into();
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(logic.next_step().is_over());
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.direction = Direction::Down;
            logic.position_food = (4, 4);
            logic.position_snake = vec![(0usize, 0usize)].into();
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(logic.next_step().is_over());
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            logic.direction = Direction::Up;
            logic.position_food = (1, 1);
            logic.position_snake = vec![(4usize, 4usize)].into();
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(!logic.next_step().is_over());
            assert!(logic.next_step().is_over());
        }
        {
            let mut logic = SnakeLogic::new(5, 5).unwrap();
            assert_eq!(logic.direction(), Direction::None);
            logic.position_food = (1, 1);
            logic.position_snake = vec![(4usize, 4usize)].into();
            for _ in 0..1000 {
                assert!(!logic.next_step().is_over())
            }
        }
    }
}
