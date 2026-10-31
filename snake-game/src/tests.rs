use std::collections::VecDeque;

use web_time::{Duration, Instant};

use crate::{
    Direction,
    game::GameDifficulty,
    game_with_menu::{draw_snake_square, GameOrMenu, GameWithMenu},
    internal::GameResult,
    menu::SelectedOption,
    snakelogic::SnakeLogic,
    traits::DrawableOn,
};

////////////////////////////////////////////////////////////// GameResult helpers
#[test]
fn game_result() {
    assert!(!GameResult::NoOp.is_over());
    assert!(!GameResult::NoOp.is_won());
    assert!(!GameResult::NoOp.is_finished());

    assert!(GameResult::GameOver.is_over());
    assert!(!GameResult::GameOver.is_won());
    assert!(GameResult::GameOver.is_finished());

    assert!(!GameResult::Won.is_over());
    assert!(GameResult::Won.is_won());
    assert!(GameResult::Won.is_finished());
}

////////////////////////////////////////////////////////////// Snake movement (next_step)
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

////////////////////////////////////////////////////////////// Tail-chase rule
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

////////////////////////////////////////////////////////////// Win condition
#[test]
fn filling_wins() {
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

////////////////////////////////////////////////////////////// Food generation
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

////////////////////////////////////////////////////////////// Direction change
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

////////////////////////////////////////////////////////////// New head computation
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

////////////////////////////////////////////////////////////// Game status (walls)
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

////////////////////////////////////////////////////////////// Menu option cycling
#[test]
fn all() {
    let mut option = SelectedOption::default();
    assert_eq!(option, SelectedOption::NewGame);
    option.next_selection();
    assert_eq!(option, SelectedOption::Settings);
    option.next_selection();
    assert_eq!(option, SelectedOption::NewGame);
    option.next_selection();
    assert_eq!(option, SelectedOption::Settings);
    option.previous_selection();
    assert_eq!(option, SelectedOption::NewGame);
    option.previous_selection();
    assert_eq!(option, SelectedOption::Settings);
    option.previous_selection();
    assert_eq!(option, SelectedOption::NewGame);
    option.previous_selection();
    assert_eq!(option, SelectedOption::Settings);
}

////////////////////////////////////////////////////////////// GameWithMenu input routing
#[test]
fn up_test() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
    game_with_menu.up_pressed();
    assert_eq!(
        game_with_menu.menu.selected_option(),
        SelectedOption::Settings as u8
    );

    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.up_pressed();
    assert_eq!(game_with_menu.game.direction(), Direction::Up);
}

#[test]
fn right_test() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
    game_with_menu.right_pressed();
    assert_eq!(
        game_with_menu.menu.selected_option(),
        SelectedOption::NewGame as u8
    );

    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.right_pressed();
    assert_eq!(game_with_menu.game.direction(), Direction::Right);
}
#[test]
fn left_test() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
    game_with_menu.left_pressed();
    assert_eq!(
        game_with_menu.menu.selected_option(),
        SelectedOption::NewGame as u8
    );

    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.left_pressed();
    assert_eq!(game_with_menu.game.direction(), Direction::Left);
}
#[test]
fn down_test() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    game_with_menu.down_pressed();

    assert_eq!(
        game_with_menu.menu.selected_option(),
        SelectedOption::Settings as u8
    );

    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.down_pressed();
    assert_eq!(game_with_menu.game.direction(), Direction::Down);
}
#[test]
fn enter_or_space_test() {
    // In the main menu, both keys start a new game.
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
    game_with_menu.space_pressed();
    assert_eq!(
        game_with_menu.menu.selected_option(),
        SelectedOption::NewGame as u8
    );
    assert_eq!(game_with_menu.game.is_paused(), false);
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InGame);

    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InGame);

    // In an ongoing game both keys toggle pause.
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.space_pressed();
    assert_eq!(game_with_menu.game.is_paused(), true);
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.game.is_paused(), false);
}

/// Drives a fresh in-game snake into a wall until it is game over.
fn drive_into_wall(game_with_menu: &mut GameWithMenu) {
    game_with_menu.game_or_menu = GameOrMenu::InGame;
    game_with_menu.game.change_direction(Direction::Right);
    let start = Instant::now();
    for i in 1..=30u64 {
        game_with_menu.game.update(start + Duration::from_millis(200 * i));
    }
}

#[test]
fn finish_keys() {
    // Space starts a new game and stays in-game.
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game.is_over());
    game_with_menu.space_pressed();
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InGame);
    assert!(!game_with_menu.game.is_over());
    assert_eq!(game_with_menu.game.score(), 0);

    // Enter returns to the main menu instead.
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game.is_over());
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
}

////////////////////////////////////////////////////////////// Drawing helpers and frame tiling
/// A frame that records every text it is asked to draw.
struct RecordingFrame {
    width: usize,
    height: usize,
    rects: Vec<((usize, usize), (usize, usize))>,
    texts: Vec<(String, usize, usize, f32)>,
}

impl DrawableOn for RecordingFrame {
    fn draw_text(
        &mut self,
        text: &str,
        _color_rgb: (u8, u8, u8),
        x: usize,
        y: usize,
        size: f32,
    ) {
        self.texts.push((text.to_string(), x, y, size));
    }

    fn height(&self) -> usize {
        self.height
    }

    fn width(&self) -> usize {
        self.width
    }

    fn fill_rectangle(
        &mut self,
        size: (usize, usize),
        _color_rgb: (u8, u8, u8),
        top_left: (usize, usize),
    ) {
        self.rects.push((top_left, size));
    }
}

#[test]
fn tiles_frame() {
    let (width, height) = (1220usize, 620usize); // not divisible by the board size
    let (board_w, board_h) = (25usize, 25usize);
    let mut frame = RecordingFrame { width, height, rects: Vec::new(), texts: Vec::new() };

    for y in 0..board_h {
        for x in 0..board_w {
            draw_snake_square(&mut frame, (0, 255, 0), (x, y), (board_w, board_h));
        }
    }

    // Every pixel of the frame must be covered exactly once: no gaps on
    // any edge, no overlaps.
    let mut covered = vec![false; width * height];
    for &((tx, ty), (w, h)) in &frame.rects {
        for py in ty..ty + h {
            for px in tx..tx + w {
                assert!(!covered[py * width + px], "pixel ({px}, {py}) drawn twice");
                covered[py * width + px] = true;
            }
        }
    }
    assert!(covered.iter().all(|&c| c), "some pixels were never drawn");
}

#[test]
fn score_in_frame() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    game_with_menu.game_or_menu = GameOrMenu::InGame;
    // Bevy's fixed frame size: the old hardcoded (500, 700) was below it.
    let (width, height) = (1220usize, 620usize);
    let mut frame = RecordingFrame { width, height, rects: Vec::new(), texts: Vec::new() };

    game_with_menu.draw(&mut frame);

    let score = frame
        .texts
        .iter()
        .find(|(text, _, _, _)| text.starts_with("Your score"))
        .expect("score text was not drawn");
    assert!(
        score.1 < width && score.2 < height,
        "score at ({}, {}) is outside the {}x{} frame",
        score.1,
        score.2,
        width,
        height
    );
}

#[test]
fn over_msg_fits() {
    let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game.is_over());

    // Bevy's fixed frame size.
    let (width, height) = (1220usize, 620usize);
    let mut frame = RecordingFrame { width, height, rects: Vec::new(), texts: Vec::new() };
    game_with_menu.draw(&mut frame);

    // The message is split into two lines, both at size 10 and inside the frame.
    for prefix in [
        "Game Over. Press space to start a new game",
        "and enter to return to the menu. Your score:",
    ] {
        let line = frame
            .texts
            .iter()
            .find(|(text, _, _, _)| text.starts_with(prefix))
            .unwrap_or_else(|| panic!("line {:?} was not drawn", prefix));
        assert_eq!(line.3, 10.0, "line {:?} is not size 10", line.0);
        assert!(
            line.1 < width && line.2 < height,
            "line at ({}, {}) is outside the {}x{} frame",
            line.1,
            line.2,
            width,
            height
        );
    }
}
