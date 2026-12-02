use std::collections::VecDeque;

use web_time::{Duration, Instant};

use crate::{
    Direction,
    game::{GameDifficulty, MAX_CATCH_UP_STEPS, SnakeGame},
    game_with_menu::{
        GameOrMenu, GameWithMenu, TEXT_BASE, TEXT_MENU, TEXT_SMALL, TEXT_TITLE, draw_snake_square,
    },
    internal::GameResult,
    menu::{Difficulty, MenuType, SaveLoadKind, SaveLoadSection, SelectedOption},
    save,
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
        logic.set_growth_per_food(2);
        logic.set_direction(Direction::Right);
        logic.set_position_snake(vec![(0, 0)]);
        logic.set_position_food((24, 24));
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(1usize, 0usize)]);
        logic.set_position_snake(vec![(0, 0)]);
        logic.set_position_food((1, 0));
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(1usize, 0usize)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(1, 0), (2, 0)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(1, 0), (2, 0), (3, 0)]);
        logic.set_position_food((24, 24));
        logic.set_position_snake([(1, 0), (2, 0), (3, 0)]);
        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.set_growth_per_food(2);
        logic.set_direction(Direction::Right);
        logic.set_position_snake([(1, 0), (2, 0), (3, 0)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(2, 0), (3, 0), (4, 0)])
    }
    {
        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.set_growth_per_food(2);

        logic.set_direction(Direction::Left);
        logic.set_position_snake(vec![(24, 24)]);
        logic.set_position_food((23, 24));
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(23, 24)]);
        logic.set_position_snake(vec![(24, 24)]);
        logic.set_position_food((0, 0));
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 24), (23, 24)]);

        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(24, 24), (23, 24), (22, 24)]);

        assert!(!logic.next_step().is_over());
        assert_eq!(logic.amount_of_growth(), 0);
        assert_eq!(*logic.snake(), [(23, 24), (22, 24), (21, 24)]);
        assert!(!logic.next_step().is_over());

        assert_eq!(*logic.snake(), [(22, 24), (21, 24), (20, 24)])
    }
    {
        {
            let mut logic = SnakeLogic::new(25, 25).unwrap();
            logic.set_growth_per_food(2);

            logic.set_direction(Direction::Down);
            logic.set_position_snake(vec![(0, 0)]);
            assert!(!logic.next_step().is_over());
            assert_eq!(*logic.snake(), [(0, 1)]);
        }
        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.set_position_food((24, 24));
        logic.set_direction(Direction::Down);
        logic.set_position_snake(vec![(0, 0)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(0usize, 1usize)]);
        assert!(!logic.next_step().is_over());

        assert_eq!(*logic.snake(), [(0, 2)]);
        logic.set_position_food((0, 3));
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(0, 3)]);

        assert!(!logic.next_step().is_over());

        assert_eq!(*logic.snake(), [(0, 3), (0, 4)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(0, 3), (0, 4), (0, 5)])
    }

    let mut logic = SnakeLogic::new(25, 25).unwrap();
    logic.set_growth_per_food(2);

    logic.set_direction(Direction::Up);
    logic.set_position_snake(vec![(24, 24)]);
    logic.set_position_food((0, 0));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 23)]);
    logic.set_position_snake(vec![(24, 24)]);
    logic.set_position_food((0, 0));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 23)]);
    logic.set_position_food((24, 22));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 22)]);
    logic.set_position_food((0, 0));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 22), (24, 21)]);

    logic.set_position_food((0, 0));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 22), (24, 21), (24, 20)]);
    logic.set_position_food((0, 0));

    assert!(!logic.next_step().is_over());
    assert_eq!(*logic.snake(), [(24, 21), (24, 20), (24, 19)])
}

#[test]
fn next_step_right() {
    {
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.set_growth_per_food(1);
        logic.set_position_snake(vec![(2, 0), (1, 0), (0, 0), (0, 1)]);
        logic.set_position_food((1, 1));
        logic.set_direction(Direction::Right);
        assert_eq!(logic.next_step(), GameResult::NoOp);
        assert_eq!(logic.direction(), Direction::Right);
        let x: VecDeque<(usize, usize)> = vec![(1, 0), (0, 0), (0, 1), (1, 1)].into();
        assert_eq!(*logic.snake(), x);
    }
    {
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.set_position_snake(vec![(2, 3), (2, 2), (2, 1), (2, 0)]);
        logic.set_growth_per_food(1);

        assert_eq!(logic.height(), 10);
        assert_eq!(logic.width(), 10);
        assert_eq!(logic.direction(), Direction::None);
        logic.set_direction(Direction::Right);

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
        logic.set_position_snake(vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
        logic.set_growth_per_food(1);

        assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

        // Snake hits wall.
        logic.set_position_snake(vec![(1, 3), (1, 2), (1, 1), (10, 10)]);
        logic.set_direction(Direction::Right);

        assert!(logic.next_step().is_over());

        // Chasing the tail: moving onto the cell the tail vacates this step is allowed.
        logic.set_position_snake(vec![(2, 3), (2, 2), (1, 2), (1, 3)]);
        logic.set_direction(Direction::Right);

        assert!(!logic.next_step().is_over());
        assert_eq!(
            *logic.snake(),
            vec![(2usize, 2usize), (1, 2), (1, 3), (2, 3)]
        );

        // Normal.
        logic.set_position_snake(vec![(2, 0), (2, 1), (3, 1), (3, 0)]);
        logic.set_direction(Direction::Right);
        assert!(!logic.next_step().is_over())
    }
}

#[test]
fn next_step_up() {
    {
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.set_position_snake(vec![(0, 2), (1, 2), (2, 2), (2, 1)]);
        logic.set_position_food((2, 0));
        logic.set_growth_per_food(1);

        logic.set_direction(Direction::Up);
        let next = logic.next_step();
        assert_eq!(logic.direction(), Direction::Up);
        assert!(!next.is_over());
        assert_eq!(*logic.snake(), vec![(1, 2), (2, 2), (2, 1), (2, 0)]);
    }
    {
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.set_position_snake(vec![(2, 3), (2, 2), (2, 1), (2, 0)]);
        logic.set_growth_per_food(1);

        assert_eq!(logic.height(), 10);
        assert_eq!(logic.width(), 10);
        assert_eq!(logic.direction(), Direction::None);
        logic.set_direction(Direction::Up);
        logic.set_position_snake(vec![(0, 0)]);
        let next = logic.next_step();
        assert!(next.is_over());
    }
    {
        // Initial state.
        let mut logic = SnakeLogic::new(10, 10).unwrap();
        logic.set_position_snake(vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
        logic.set_growth_per_food(1);

        assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
        // snake hits wall
        logic.set_position_snake(vec![(1, 3), (1, 2), (1, 1), (1, 0)]);
        logic.set_direction(Direction::Up);

        assert!(logic.next_step().is_over());
        // snake hits self.
        logic.set_position_snake(vec![(2, 3), (2, 2), (1, 2), (1, 3)]);
        logic.set_direction(Direction::Up);

        assert!(logic.next_step().is_over());
        // Normal
        logic.set_position_snake(vec![(0, 2), (1, 2), (2, 2), (2, 1)]);
        logic.set_direction(Direction::Up);

        assert!(!logic.next_step().is_over());
    }
}

#[test]
fn next_step_down() {
    {
        let mut logic = SnakeLogic::new(25, 25).unwrap();
        logic.set_position_snake(vec![(2, 0), (1, 0), (0, 0), (0, 1)]);
        logic.set_growth_per_food(1);

        logic.set_direction(Direction::Down);
        logic.set_position_food((4, 1));
        assert_eq!(logic.next_step(), GameResult::NoOp);
        assert_eq!(logic.direction(), Direction::Down);
        assert_eq!(*logic.snake(), [(1, 0), (0, 0), (0, 1), (0, 2)]);
        logic.set_position_food((4, 4));
        logic.set_position_snake([(0, 0), (0, 1), (0, 2), (0, 3)]);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), [(0, 1), (0, 2), (0, 3), (0, 4)])
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_growth_per_food(1);

        logic.set_position_snake(vec![(2, 3), (2, 2), (2, 1), (2, 0)]);

        assert_eq!(logic.height(), 5);
        assert_eq!(logic.width(), 5);
        assert_eq!(logic.direction(), Direction::None);
        logic.set_direction(Direction::Down);

        let next = logic.next_step();
        assert!(next.is_over());
    }
    {
        // Initial snake state.
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_growth_per_food(1);

        logic.set_position_snake(vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
        assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

        // Snake hits wall.
        logic.set_position_snake(vec![(2, 5), (3, 5), (4, 5), (5, 5)]);
        logic.set_direction(Direction::Down);

        assert!(logic.next_step().is_over());

        // Chasing the tail: moving onto the cell the tail vacates this step is allowed.
        logic.set_position_snake(vec![(1, 4), (2, 4), (2, 3), (1, 3)]);
        logic.set_direction(Direction::Down);

        assert!(!logic.next_step().is_over());
        assert_eq!(
            *logic.snake(),
            vec![(2usize, 4usize), (2, 3), (1, 3), (1, 4)]
        );

        // Normal
        logic.set_position_snake(vec![(4, 0), (3, 0), (2, 0), (1, 0)]);
        logic.set_direction(Direction::Down);

        assert!(!logic.next_step().is_over());
    }
}

#[test]
fn next_step_left() {
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_growth_per_food(1);

        logic.set_position_snake(vec![(3, 3), (3, 2), (3, 1), (2, 1)]);
        logic.set_direction(Direction::Left);
        logic.set_position_food((1, 1));
        assert_eq!(logic.next_step(), GameResult::NoOp);
        assert_eq!(logic.direction(), Direction::Left);
        let x: VecDeque<(usize, usize)> = vec![(3, 2), (3, 1), (2, 1), (1, 1)].into();
        assert_eq!(*logic.snake(), x);
        logic.set_position_food((4, 3));
        logic.set_direction(Direction::Left);
        assert!(!logic.next_step().is_over());
        assert_eq!(*logic.snake(), vec![(3, 2), (3, 1), (2, 1), (1, 1), (0, 1)])
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_growth_per_food(1);

        logic.set_position_snake(vec![(3, 0), (2, 0), (1, 0), (0, 0)]);

        assert_eq!(logic.height(), 5);
        assert_eq!(logic.width(), 5);
        assert_eq!(logic.direction(), Direction::None);
        logic.set_direction(Direction::Left);

        let next = logic.next_step();
        assert!(next.is_over());
    }
    {
        // Initial snake state.
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_growth_per_food(1);
        logic.set_position_snake(vec![(2, 2), (2, 1), (2, 0), (3, 0)]);
        assert_eq!(*logic.snake(), vec![(2, 2), (2, 1), (2, 0), (3, 0)]);

        // Snake hits self.
        logic.set_position_snake(vec![(2, 5), (3, 5), (4, 5), (5, 5)]);
        logic.set_direction(Direction::Left);

        assert!(logic.next_step().is_over());

        // Snake hits wall.
        logic.set_position_snake(vec![(0, 3), (0, 2), (0, 1), (0, 0)]);
        logic.set_direction(Direction::Left);

        assert!(logic.next_step().is_over());

        // Normal
        logic.set_position_snake(vec![(4, 1), (3, 1), (2, 1), (1, 1)]);
        logic.set_direction(Direction::Left);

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
    logic.set_position_snake(vec![(2, 3), (2, 2), (1, 2), (1, 3)]);
    logic.set_direction(Direction::Right);

    assert_eq!(logic.amount_of_growth(), 0);
    assert!(!logic.next_step().is_over());
    assert_eq!(
        *logic.snake(),
        vec![(2usize, 2usize), (1, 2), (1, 3), (2, 3)]
    );

    // Pending growth: the tail stays put this step, so hitting it is game over.
    let mut logic = SnakeLogic::new(10, 10).unwrap();
    logic.set_position_snake(vec![(2, 3), (2, 2), (1, 2), (1, 3)]);
    logic.set_amount_of_growth(1);
    logic.set_direction(Direction::Right);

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
    logic.set_position_snake(snake);
    logic.set_position_food((0, 0));
    logic.set_amount_of_growth(1);
    logic.set_direction(Direction::Left);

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
    logic.set_growth_per_food(1);

    // Checking for initial stop.
    assert_eq!(logic.direction(), Direction::None);
    // Changing first direction
    logic.change_direction(Direction::Right);
    // Checking this is valid
    assert_eq!(logic.direction(), Direction::Right);
    // Checking for lock
    assert!(!logic.can_change_direction());
    // Changing in lock (should not work)
    logic.change_direction(Direction::Up);
    // Checking that lock had prevented change
    assert_eq!(logic.direction(), Direction::Right);
    // Using the GameResult (must_use) and freeing the lock
    logic.set_position_snake([(0, 0)]);
    assert!(!logic.next_step().is_over());
    // Checking that lock is removed
    assert!(logic.can_change_direction());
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
        logic.set_direction(Direction::Up);
        logic.set_position_snake(vec![(1, 1)]);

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
        logic.set_direction(Direction::Right);
        logic.set_position_snake(vec![(1, 1)]);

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
        logic.set_direction(Direction::Left);
        logic.set_position_snake(vec![(1, 1)]);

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
        logic.set_direction(Direction::Down);
        logic.set_position_snake(vec![(1, 1)]);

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
        logic.set_direction(Direction::Right);
        logic.set_position_food((4, 4));
        logic.set_position_snake(vec![(0usize, 0usize)]);
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(logic.next_step().is_over());
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_direction(Direction::Left);
        logic.set_position_food((1, 1));
        logic.set_position_snake(vec![(4usize, 4usize)]);
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(logic.next_step().is_over());
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_direction(Direction::Down);
        logic.set_position_food((4, 4));
        logic.set_position_snake(vec![(0usize, 0usize)]);
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(logic.next_step().is_over());
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        logic.set_direction(Direction::Up);
        logic.set_position_food((1, 1));
        logic.set_position_snake(vec![(4usize, 4usize)]);
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(!logic.next_step().is_over());
        assert!(logic.next_step().is_over());
    }
    {
        let mut logic = SnakeLogic::new(5, 5).unwrap();
        assert_eq!(logic.direction(), Direction::None);
        logic.set_position_food((1, 1));
        logic.set_position_snake(vec![(4usize, 4usize)]);
        for _ in 0..1000 {
            assert!(!logic.next_step().is_over())
        }
    }
}

////////////////////////////////////////////////////////////// Dirty flag
#[test]
fn dirty_flag() {
    let mut gwm = GameWithMenu::default();
    assert!(!gwm.take_dirty());

    // Every input marks the state dirty; taking it clears it.
    gwm.down_pressed();
    assert!(gwm.take_dirty());
    assert!(!gwm.take_dirty());

    // A tick without an elapsed timestep does not dirty; stepping does.
    gwm.set_game_or_menu(GameOrMenu::InGame);
    let start = Instant::now();
    gwm.update(start);
    assert!(!gwm.take_dirty());
    let ts = gwm.game().timestep();
    gwm.update(start + ts * 2);
    assert!(gwm.take_dirty());
}

////////////////////////////////////////////////////////////// Slow-frame catch-up
#[test]
fn catch_up_steps() {
    // A slow frame (2.5 timesteps long) must move the snake two cells,
    // not just one.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.restore_for_test(vec![(5, 5), (6, 5)], (10, 10), Direction::Right, 0);
    let ts = gwm.game().timestep();
    let start = Instant::now();
    gwm.update(start + ts * 2 + ts / 2);
    assert_eq!(gwm.game().snake().back(), Some(&(8, 5)));
}

#[test]
fn catch_up_capped() {
    // A huge gap (suspended process) must not move the snake to its death:
    // steps are capped and the clock resyncs.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.restore_for_test(vec![(5, 5), (6, 5)], (10, 10), Direction::Right, 0);
    let ts = gwm.game().timestep();
    let start = Instant::now();
    gwm.update(start + ts * 1000);
    assert!(!gwm.game().is_over());
    assert!(gwm.game().snake().len() <= 2 + MAX_CATCH_UP_STEPS);
}

#[test]
fn catch_up_finish() {
    // Catch-up stepping stops as soon as the game finishes mid-catch-up:
    // the wall kills the snake on the third step, and later frames move
    // nothing further.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    // Two cells from the right wall on the default 25x25 board.
    gwm.restore_for_test(vec![(21, 0), (22, 0)], (10, 10), Direction::Right, 0);
    let ts = gwm.game().timestep();
    let start = Instant::now();
    gwm.update(start + ts * 3 + ts / 2); // steps 1-3, finishes on step 3
    assert!(gwm.game().is_over());
    assert_eq!(gwm.game().snake().back(), Some(&(24, 0)));
    // A finished game never steps again.
    gwm.update(start + ts * 10);
    assert_eq!(gwm.game().snake().back(), Some(&(24, 0)));
}

#[test]
fn double_pause() {
    // Pausing twice returns to a running game.
    let mut gwm = GameWithMenu::default();
    gwm.enter_pressed(); // start a game from the main menu
    assert!(!gwm.game().is_paused());
    gwm.space_pressed();
    assert!(gwm.game().is_paused());
    gwm.space_pressed();
    assert!(!gwm.game().is_paused());
}

////////////////////////////////////////////////////////////// Custom difficulty
#[test]
fn custom_game() {
    let mut game = SnakeGame::custom(7, 9, 2, Duration::from_millis(50)).unwrap();
    assert_eq!((game.width(), game.height()), (7, 9));
    assert_eq!(game.growth_per_food(), 2);
    assert_eq!(game.timestep(), Duration::from_millis(50));

    // Plays like a fixed game: restore a known state and step it.
    game.restore_state(
        vec![(5, 8)],
        (0, 0),
        Direction::Right,
        0,
        2,
        Duration::from_millis(50),
    );
    game.change_paused(); // restored games start paused
    game.update(Instant::now() + Duration::from_millis(60));
    assert_eq!(game.snake().back(), Some(&(6, 8)));
}

#[test]
fn custom_invalid() {
    // Sizes outside SnakeLogic's bounds, zero growth and zero timestep are
    // all rejected.
    assert!(SnakeGame::custom(0, 5, 2, Duration::from_millis(50)).is_none());
    assert!(SnakeGame::custom(5, 200, 2, Duration::from_millis(50)).is_none());
    assert!(SnakeGame::custom(5, 5, 0, Duration::from_millis(50)).is_none());
    assert!(SnakeGame::custom(5, 5, 2, Duration::ZERO).is_none());
}

#[test]
fn custom_save_roundtrip() {
    let dir = std::env::temp_dir().join(format!("snake-custom-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut game = SnakeGame::custom(9, 7, 3, Duration::from_millis(120)).unwrap();
    game.restore_state(
        vec![(2, 2), (3, 2)],
        (5, 5),
        Direction::Right,
        1,
        3,
        Duration::from_millis(120),
    );
    let mut gwm = GameWithMenu::default();
    gwm.set_game(game);
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(gwm.save("slot1").is_ok());

    // The custom board size, speed and growth survive the roundtrip.
    let mut loaded = GameWithMenu::default();
    loaded.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(loaded.load("slot1").is_ok());
    assert_eq!(loaded.game().difficulty(), GameDifficulty::Custom);
    assert_eq!((loaded.game().width(), loaded.game().height()), (9, 7));
    assert_eq!(loaded.game().growth_per_food(), 3);
    assert_eq!(loaded.game().timestep(), Duration::from_millis(120));
    assert_eq!(*loaded.game().snake(), *gwm.game().snake());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_settings() {
    let mut gwm = GameWithMenu::default();
    gwm.down_pressed(); // Settings
    gwm.enter_pressed(); // settings menu

    // Cycle the difficulty from Normal to Custom (6 steps to the right).
    for _ in 0..6 {
        gwm.right_pressed();
    }
    assert_eq!(gwm.menu().settings().difficulty(), Difficulty::Custom);

    // The custom rows appear and step their values with left/right.
    gwm.down_pressed(); // Width
    assert_eq!(gwm.menu().settings().selected_row(), 1);
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().width(), 30);
    gwm.down_pressed(); // Height
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().height(), 30);
    gwm.down_pressed(); // Speed
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().timestep_ms(), 110);
    gwm.down_pressed(); // Growth
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().growth_per_food(), 5);

    // Leaving Custom hides the custom rows and keeps the cursor valid.
    for _ in 0..4 {
        gwm.up_pressed(); // cursor back to the Difficulty row
    }
    gwm.left_pressed(); // Custom -> Simple
    assert_eq!(gwm.menu().settings().difficulty(), Difficulty::Simple);
    assert_eq!(gwm.menu().settings().selected_row(), 0);

    // Back to Custom and out via Back; a new game uses the custom values.
    gwm.right_pressed(); // Custom again
    for _ in 0..7 {
        gwm.down_pressed(); // cursor to Back (row 7)
    }
    gwm.enter_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::MainMenu);
    gwm.up_pressed(); // New Game
    gwm.enter_pressed();
    assert_eq!((gwm.game().width(), gwm.game().height()), (30, 30));
    assert_eq!(gwm.game().growth_per_food(), 5);
    assert_eq!(gwm.game().timestep(), Duration::from_millis(110));
}

#[test]
fn custom_preset_flow() {
    let dir = std::env::temp_dir().join(format!("snake-preset-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));

    // Settings -> Custom -> tweak the width -> Save custom row.
    gwm.down_pressed();
    gwm.enter_pressed(); // settings menu
    for _ in 0..6 {
        gwm.right_pressed(); // Custom
    }
    gwm.down_pressed(); // Width
    gwm.right_pressed(); // 25 -> 30
    for _ in 0..4 {
        gwm.down_pressed(); // row 5 = Save custom
    }
    gwm.enter_pressed(); // opens the preset save screen
    assert_eq!(gwm.menu().menu_type(), MenuType::SaveLoad);
    assert_eq!(gwm.menu().save_load().unwrap().kind(), SaveLoadKind::Custom);

    confirm_save_name(&mut gwm, "easy30");
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("easy30"));

    // Esc returns to the settings screen, not the main menu.
    gwm.escape_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::SettingsMenu);

    // A fresh instance loads the preset through the Load-custom screen.
    let mut fresh = GameWithMenu::default();
    fresh.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    fresh.down_pressed();
    fresh.enter_pressed(); // settings menu
    for _ in 0..6 {
        fresh.right_pressed(); // Custom
    }
    for _ in 0..6 {
        fresh.down_pressed(); // row 6 = Load custom
    }
    fresh.enter_pressed();
    assert_eq!(
        fresh.menu().save_load().unwrap().kind(),
        SaveLoadKind::Custom
    );
    assert_eq!(fresh.slot_names()[0].as_deref(), Some("easy30"));

    // Select slot 1, Load question, Yes.
    fresh.enter_pressed();
    fresh.right_pressed(); // actions column
    fresh.enter_pressed();
    fresh.down_pressed(); // Yes
    fresh.enter_pressed();
    // The loaded values land back on the settings screen.
    assert_eq!(fresh.menu().menu_type(), MenuType::SettingsMenu);
    assert_eq!(fresh.menu().settings().custom().width(), 30);
    assert_eq!(fresh.menu().settings().custom().height(), 25);
    assert_eq!(fresh.menu().settings().custom().timestep_ms(), 100);
    assert_eq!(fresh.menu().settings().custom().growth_per_food(), 4);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_preset_invalid_ignored() {
    // A stored but invalid preset (out-of-range values) reads as an empty
    // slot instead of loading.
    let mut storage = Box::new(MemoryStorage::default());
    storage
        .save(
            "custom1",
            br#"{"name":"bad","settings":{"width":1000,"height":1000}}"#,
        )
        .unwrap();
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(storage);

    gwm.down_pressed();
    gwm.enter_pressed(); // settings menu
    for _ in 0..6 {
        gwm.right_pressed(); // Custom
    }
    for _ in 0..6 {
        gwm.down_pressed(); // row 6 = Load custom
    }
    gwm.enter_pressed();
    assert_eq!(gwm.slot_names()[0], None);
    // Loading it anyway (cannot happen through the UI) leaves the defaults.
    assert_eq!(gwm.menu().settings().custom().width(), 25);
}

#[test]
fn custom_preset_rename_and_delete() {
    let dir = std::env::temp_dir().join(format!("snake-preset-rd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));

    // Save a preset named "one" through the Save-custom screen.
    gwm.down_pressed();
    gwm.enter_pressed(); // settings menu
    for _ in 0..6 {
        gwm.right_pressed(); // Custom
    }
    for _ in 0..5 {
        gwm.down_pressed(); // row 5 = Save custom
        gwm.enter_pressed(); // Changes every setting except for load.
    }
    confirm_save_name(&mut gwm, "one");
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("one"));

    // Rename it to "two" (the prompt is pre-filled with the old name).
    // Naming returns the cursor to the slots column, so cross to the
    // actions and step down to Rename first.
    gwm.right_pressed(); // actions column
    gwm.down_pressed(); // Rename is the second action
    gwm.enter_pressed();
    gwm.down_pressed(); // Yes
    gwm.enter_pressed();
    for _ in 0..3 {
        gwm.backspace_pressed(); // drop "one"
    }
    for c in "two".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed();
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("two"));

    // Delete it; the slot reads empty again. Naming returned the cursor to
    // the slots column; cross over and step down to Delete.
    gwm.right_pressed(); // actions column
    gwm.down_pressed();
    gwm.down_pressed(); // Delete is the third action
    gwm.enter_pressed();
    gwm.down_pressed(); // Yes
    gwm.enter_pressed();
    assert_eq!(gwm.slot_names()[0], None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_preset_duplicate_name_rejected() {
    let dir = std::env::temp_dir().join(format!("snake-preset-dup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));

    // Open the Save-custom screen and save slot 1 as "one".
    gwm.down_pressed();
    gwm.enter_pressed();
    for _ in 0..6 {
        gwm.right_pressed(); // Custom
    }
    for _ in 0..5 {
        gwm.down_pressed();
    }
    gwm.enter_pressed();
    confirm_save_name(&mut gwm, "one");

    // Slot 2 under the same name is rejected; slot 1 keeps its preset.
    gwm.down_pressed(); // slot 2
    confirm_save_name(&mut gwm, "one");
    assert_eq!(gwm.slot_names()[1], None);
    let msg = gwm.menu().save_load().unwrap().message().unwrap();
    assert!(msg.contains("already has a preset named one"));
    let _ = std::fs::remove_dir_all(&dir);
}

////////////////////////////////////////////////////////////// Menu option cycling
#[test]
fn all() {
    let mut option = SelectedOption::default();
    assert_eq!(option, SelectedOption::NewGame);
    option.next_selection();
    assert_eq!(option, SelectedOption::Settings);
    option.next_selection();
    assert_eq!(option, SelectedOption::LoadGame);
    option.next_selection();
    assert_eq!(option, SelectedOption::NewGame);
    option.previous_selection();
    assert_eq!(option, SelectedOption::LoadGame);
    option.previous_selection();
    assert_eq!(option, SelectedOption::Settings);
    option.previous_selection();
    assert_eq!(option, SelectedOption::NewGame);
}

////////////////////////////////////////////////////////////// GameWithMenu input routing
#[test]
fn up_test() {
    let mut game_with_menu = GameWithMenu::default();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InMainMenu);
    // Up from the first option wraps to the last one (LoadGame).
    game_with_menu.up_pressed();
    assert_eq!(
        game_with_menu.menu().selected_option(),
        SelectedOption::LoadGame as u8
    );

    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    game_with_menu.up_pressed();
    assert_eq!(game_with_menu.game().direction(), Direction::Up);
}

#[test]
fn right_test() {
    let mut game_with_menu = GameWithMenu::default();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InMainMenu);
    game_with_menu.right_pressed();
    assert_eq!(
        game_with_menu.menu().selected_option(),
        SelectedOption::NewGame as u8
    );

    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    game_with_menu.right_pressed();
    assert_eq!(game_with_menu.game().direction(), Direction::Right);
}
#[test]
fn left_test() {
    let mut game_with_menu = GameWithMenu::default();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InMainMenu);
    game_with_menu.left_pressed();
    assert_eq!(
        game_with_menu.menu().selected_option(),
        SelectedOption::NewGame as u8
    );

    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    game_with_menu.left_pressed();
    assert_eq!(game_with_menu.game().direction(), Direction::Left);
}
#[test]
fn down_test() {
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.down_pressed();

    assert_eq!(
        game_with_menu.menu().selected_option(),
        SelectedOption::Settings as u8
    );

    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    game_with_menu.down_pressed();
    assert_eq!(game_with_menu.game().direction(), Direction::Down);
}
#[test]
fn enter_or_space_test() {
    // In the main menu, both keys start a new game.
    let mut game_with_menu = GameWithMenu::default();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InMainMenu);
    game_with_menu.space_pressed();
    assert_eq!(
        game_with_menu.menu().selected_option(),
        SelectedOption::NewGame as u8
    );
    assert!(!game_with_menu.game().is_paused());
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InGame);

    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InGame);

    // In an ongoing game Space toggles pause; Enter on the pause screen
    // picks a save/load option instead of resuming.
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    game_with_menu.space_pressed();
    assert!(game_with_menu.game().is_paused());
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.menu().menu_type(), MenuType::SaveLoad);
    assert!(game_with_menu.game().is_paused());
}

#[test]
fn enter_on_difficulty() {
    // Enter/Space on the Difficulty row no longer changes it (left/right do).
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.down_pressed(); // select "Settings" in the main menu
    game_with_menu.enter_pressed(); // open the settings menu
    assert_eq!(game_with_menu.menu().menu_type(), MenuType::SettingsMenu);

    let before = game_with_menu.menu().settings().difficulty();
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.menu().settings().difficulty(), before);
    game_with_menu.space_pressed();
    assert_eq!(game_with_menu.menu().settings().difficulty(), before);
    // Still in the settings menu (Enter did not leave it).
    assert_eq!(game_with_menu.menu().menu_type(), MenuType::SettingsMenu);

    // Left/right still cycle the difficulty.
    game_with_menu.right_pressed();
    assert_ne!(game_with_menu.menu().settings().difficulty(), before);
}

#[test]
fn arrows_on_back() {
    // Left/right on the Back row do nothing (only Difficulty reacts).
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.down_pressed();
    game_with_menu.enter_pressed(); // settings menu, Difficulty row selected
    game_with_menu.down_pressed(); // move to Back
    assert_eq!(game_with_menu.menu().settings().selected_row(), 1);

    let before = game_with_menu.menu().settings().difficulty();
    game_with_menu.left_pressed();
    game_with_menu.right_pressed();
    assert_eq!(game_with_menu.menu().settings().difficulty(), before);
}

/// Drives a fresh in-game snake into a wall until it is game over.
fn drive_into_wall(game_with_menu: &mut GameWithMenu) {
    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    // Public API only: right-steer the snake and tick it until it dies.
    game_with_menu.right_pressed();
    let start = Instant::now();
    for i in 1..=30u64 {
        game_with_menu.update(start + Duration::from_millis(200 * i));
    }
}

#[test]
fn finish_keys() {
    // Space starts a new game and stays in-game.
    let mut game_with_menu = GameWithMenu::default();
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game().is_over());
    game_with_menu.space_pressed();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InGame);
    assert!(!game_with_menu.game().is_over());
    assert_eq!(game_with_menu.game().score(), 0);

    // Enter returns to the main menu instead.
    let mut game_with_menu = GameWithMenu::default();
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game().is_over());
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.game_or_menu(), GameOrMenu::InMainMenu);
}

////////////////////////////////////////////////////////////// Escape navigation
#[test]
fn escape_navigates() {
    let mut gwm = GameWithMenu::default();

    // Main menu: Escape opens the quit question, again closes it.
    gwm.escape_pressed();
    assert!(gwm.confirm_open());
    gwm.escape_pressed();
    assert!(!gwm.confirm_open());

    // Settings menu: back to the main menu.
    gwm.down_pressed();
    gwm.enter_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::SettingsMenu);
    gwm.escape_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::MainMenu);

    // Save/load screen from the main menu: back to the main menu.
    gwm.down_pressed(); // cursor: Load game
    gwm.enter_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::SaveLoad);
    gwm.escape_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::MainMenu);

    // A running game: Escape pauses; the pause screen asks before leaving
    // the run; Yes abandons it to the main menu.
    gwm.up_pressed(); // cursor wraps to New Game (was on Load game)
    gwm.up_pressed();
    gwm.enter_pressed(); // start a game
    gwm.escape_pressed();
    assert!(gwm.game().is_paused());
    gwm.escape_pressed();
    assert!(gwm.confirm_open()); // "exit this snake run?", default No
    gwm.up_pressed();
    gwm.enter_pressed(); // Yes
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InMainMenu);

    // A pause-origin save/load screen: back to the paused game.
    gwm.space_pressed(); // start a new game from the main menu
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen
    assert_eq!(gwm.menu().menu_type(), MenuType::SaveLoad);
    gwm.escape_pressed();
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InGame);
    assert!(gwm.game().is_paused());
}

#[test]
fn escape_quit_question() {
    let mut gwm = GameWithMenu::default();
    gwm.escape_pressed(); // open the quit question

    // The default answer is No: confirming does not quit.
    gwm.enter_pressed();
    assert!(!gwm.take_quit_requested());

    // Highlighting Yes and confirming quits; take clears the flag.
    gwm.escape_pressed();
    gwm.up_pressed();
    gwm.enter_pressed();
    assert!(gwm.take_quit_requested());
    assert!(!gwm.take_quit_requested());

    // Space confirms the question too.
    gwm.escape_pressed();
    gwm.up_pressed();
    gwm.space_pressed();
    assert!(gwm.take_quit_requested());
}

#[test]
fn back_to_pause() {
    // "Back" on a pause-origin save/load screen must return to the paused
    // game, not strand the user on the main menu.
    let mut gwm = armed_game();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen
    gwm.right_pressed(); // actions column
    for _ in 0..3 {
        gwm.down_pressed(); // cursor on Back
    }
    gwm.enter_pressed(); // Back
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InGame);
    assert!(gwm.game().is_paused());
}

////////////////////////////////////////////////////////////// Exit-run question
#[test]
fn exit_run_question() {
    let mut gwm = GameWithMenu::default();
    gwm.enter_pressed(); // start a game
    gwm.space_pressed(); // pause
    gwm.escape_pressed(); // asks before leaving the run
    assert!(gwm.confirm_open());

    // The default answer is No: the run continues (paused).
    gwm.enter_pressed();
    assert!(!gwm.confirm_open());
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InGame);
    assert!(gwm.game().is_paused());

    // Arrows cycle the answer; Yes abandons the run to the main menu.
    gwm.escape_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InMainMenu);

    // The question text is drawn on the pause screen.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.space_pressed(); // pause
    gwm.escape_pressed();
    let mut frame = RecordingFrame {
        width: 1220,
        height: 610,
        rects: Vec::new(),
        texts: Vec::new(),
    };
    gwm.draw(&mut frame);
    assert!(
        frame
            .texts
            .iter()
            .any(|(text, ..)| text == "Are you sure you want to exit this snake run?")
    );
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
    fn draw_text(&mut self, text: &str, _color_rgb: (u8, u8, u8), x: usize, y: usize, size: f32) {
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
fn prompt_drawn() {
    let mut game_with_menu = GameWithMenu::default();
    // Enter the save/load screen from the main menu (NewGame -> Load game).
    game_with_menu.down_pressed();
    game_with_menu.down_pressed();
    game_with_menu.enter_pressed();
    assert_eq!(game_with_menu.menu().menu_type(), MenuType::SaveLoad);

    // Open a name prompt and type into it: the buffer must be drawn.
    game_with_menu.open_name_prompt();
    game_with_menu.input_char('a');
    game_with_menu.input_char('b');

    let (width, height) = (1220usize, 610usize);
    let mut frame = RecordingFrame {
        width,
        height,
        rects: Vec::new(),
        texts: Vec::new(),
    };
    game_with_menu.draw(&mut frame);

    assert!(
        frame
            .texts
            .iter()
            .any(|(text, _, _, _)| text == "Name: ab_")
    );
}

#[test]
fn tiles_frame() {
    let (width, height) = (1220usize, 610usize); // not divisible by the board size
    let (board_w, board_h) = (25usize, 25usize);
    let mut frame = RecordingFrame {
        width,
        height,
        rects: Vec::new(),
        texts: Vec::new(),
    };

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
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.set_game_or_menu(GameOrMenu::InGame);
    // Bevy's fixed frame size: the old hardcoded (500, 700) was below it.
    let (width, height) = (1220usize, 610usize);
    let mut frame = RecordingFrame {
        width,
        height,
        rects: Vec::new(),
        texts: Vec::new(),
    };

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
    let mut game_with_menu = GameWithMenu::default();
    drive_into_wall(&mut game_with_menu);
    assert!(game_with_menu.game().is_over());

    // Bevy's fixed frame size.
    let (width, height) = (1220usize, 610usize);
    let mut frame = RecordingFrame {
        width,
        height,
        rects: Vec::new(),
        texts: Vec::new(),
    };
    game_with_menu.draw(&mut frame);

    // The banner is a big title line plus a small instruction line, both
    // inside the frame (the board would overshadow a small message).
    for (prefix, size) in [
        ("Game Over", f32::from(TEXT_TITLE)),
        (
            "Press space to start a new game, enter to return to the menu",
            f32::from(TEXT_SMALL),
        ),
    ] {
        let line = frame
            .texts
            .iter()
            .find(|(text, _, _, _)| text.starts_with(prefix))
            .unwrap_or_else(|| panic!("line {:?} was not drawn", prefix));
        assert_eq!(
            line.3, size,
            "line {:?} is not at the expected size",
            line.0
        );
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

#[test]
fn tiny_frame() {
    // Laying out any screen on a frame smaller than one text line must not
    // panic on usize underflow (iced passes the real window size).
    const W: usize = 1;
    const H: usize = 1;
    let mut gwm = GameWithMenu::default();

    let draw = |gwm: &GameWithMenu, stage: &str| {
        let mut frame = RecordingFrame {
            width: W,
            height: H,
            rects: Vec::new(),
            texts: Vec::new(),
        };
        gwm.draw(&mut frame);
        assert!(!frame.texts.is_empty(), "{} drew nothing", stage);
    };

    draw(&gwm, "main menu");
    gwm.escape_pressed(); // quit question open
    draw(&gwm, "quit question");
    gwm.escape_pressed(); // close it

    gwm.set_game_or_menu(GameOrMenu::InGame); // running game
    draw(&gwm, "game");
    gwm.space_pressed(); // pause screen
    draw(&gwm, "pause");
    gwm.escape_pressed(); // exit-run question
    draw(&gwm, "exit-run question");
    gwm.escape_pressed(); // close it
    gwm.space_pressed(); // resume
    drive_into_wall(&mut gwm); // game over
    draw(&gwm, "game over");

    gwm.enter_pressed(); // main menu
    gwm.down_pressed();
    gwm.down_pressed();
    gwm.enter_pressed(); // save/load screen (empty slots)
    draw(&gwm, "save/load");
    gwm.enter_pressed(); // select slot 1
    gwm.right_pressed(); // actions column
    gwm.enter_pressed(); // open the Save question
    draw(&gwm, "save question");
    gwm.open_name_prompt();
    draw(&gwm, "name prompt");
}

#[test]
fn menu_centered() {
    // The option list is balanced around the frame's vertical center.
    let game_with_menu = GameWithMenu::default();
    let height: usize = 610usize;
    let mut frame = RecordingFrame {
        width: 1220,
        height,
        rects: Vec::new(),
        texts: Vec::new(),
    };
    game_with_menu.draw(&mut frame);

    let ys: Vec<usize> = frame.texts.iter().map(|(_, _, y, _)| *y).collect();
    assert_eq!(ys.len(), 3, "expected the three main-menu options");
    let (first, last) = (ys[0], ys[ys.len() - 1]);
    assert!(
        first < height / 2 && last > height / 2,
        "list does not straddle the center: {ys:?}"
    );
    // The list's midpoint sits on the frame center (±1 px of integer division).
    let mid = (first as i32 + last as i32) / 2;
    assert!((mid - (height / 2) as i32).abs() <= 1);
}

////////////////////////////////////////////////////////////// Shared text sizes
#[test]
fn text_sizes() {
    // Every screen draws text only at the three shared sizes.
    fn drawn_sizes(gwm: &GameWithMenu) -> Vec<f32> {
        let mut frame = RecordingFrame {
            width: 1220,
            height: 610,
            rects: Vec::new(),
            texts: Vec::new(),
        };
        gwm.draw(&mut frame);
        let mut sizes: Vec<f32> = frame.texts.iter().map(|(.., size)| *size).collect();
        sizes.sort_by(f32::total_cmp);
        sizes.dedup();
        sizes
    }
    let allowed = [
        f32::from(TEXT_SMALL),
        f32::from(TEXT_BASE),
        f32::from(TEXT_MENU),
        f32::from(TEXT_TITLE),
    ];

    let mut gwm = GameWithMenu::default();

    // Main menu.
    let sizes = drawn_sizes(&gwm);
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|s| allowed.contains(s)));

    // Running game.
    gwm.set_game_or_menu(GameOrMenu::InGame);
    let sizes = drawn_sizes(&gwm);
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|s| allowed.contains(s)));

    // Pause screen.
    gwm.space_pressed();
    assert!(gwm.game().is_paused());
    let sizes = drawn_sizes(&gwm);
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|s| allowed.contains(s)));

    // Game-over screen (unpause first: update skips steps while paused).
    gwm.space_pressed();
    drive_into_wall(&mut gwm);
    assert!(gwm.game().is_over());
    let sizes = drawn_sizes(&gwm);
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|s| allowed.contains(s)));

    // Save/load screen, with an open question and an open name prompt.
    gwm.enter_pressed(); // back to the main menu
    gwm.enter_pressed(); // start a new game
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // save screen (cursor on slot 1)
    gwm.enter_pressed(); // select slot 1 (empty — allowed on the save screen)
    gwm.right_pressed();
    gwm.enter_pressed(); // open the Save question
    assert!(gwm.menu().save_load().unwrap().question().is_some());
    let sizes = drawn_sizes(&gwm);
    assert!(sizes.iter().all(|s| allowed.contains(s)));
    gwm.open_name_prompt();
    let sizes = drawn_sizes(&gwm);
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|s| allowed.contains(s)));
}

////////////////////////////////////////////////////////////// Save-name prompt input
#[test]
fn name_prompt_closed_by_default() {
    let mut game_with_menu = GameWithMenu::default();
    // No prompt open: typing, backspace and Esc are all no-ops.
    game_with_menu.input_char('a');
    game_with_menu.backspace_pressed();
    game_with_menu.escape_pressed();
    assert_eq!(game_with_menu.name_prompt_buffer(), None);
}

#[test]
fn name_prompt_filters_and_caps() {
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.open_name_prompt();
    for c in "a7_".chars() {
        game_with_menu.input_char(c);
    }
    // Off-alphabet characters are dropped.
    game_with_menu.input_char(' ');
    game_with_menu.input_char('\u{e9}');
    assert_eq!(game_with_menu.name_prompt_buffer(), Some("a7_"));

    // The 11-character cap is enforced in the input.
    for _ in 0..20 {
        game_with_menu.input_char('x');
    }
    let buffer = game_with_menu.name_prompt_buffer().unwrap();
    assert_eq!(buffer.len(), save::MAX_NAME_LENGTH);
}

#[test]
fn name_prompt_backspace_and_escape() {
    let mut game_with_menu = GameWithMenu::default();
    game_with_menu.open_name_prompt();
    for c in "abc".chars() {
        game_with_menu.input_char(c);
    }
    game_with_menu.backspace_pressed();
    assert_eq!(game_with_menu.name_prompt_buffer(), Some("ab"));

    // Esc cancels the prompt; further input is ignored again.
    game_with_menu.escape_pressed();
    assert_eq!(game_with_menu.name_prompt_buffer(), None);
    game_with_menu.input_char('z');
    assert_eq!(game_with_menu.name_prompt_buffer(), None);
}

////////////////////////////////////////////////////////////// WASD aliases
#[test]
fn wasd_steers_without_prompt() {
    // Without a prompt, w/a/s/d steer like the arrows (one turn per step:
    // the engine locks steering until the next step).
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.restore_for_test(vec![(5, 5), (6, 5)], (10, 10), Direction::Right, 0);

    gwm.input_char('w'); // up — the same-step 'd' is ignored, like arrows
    gwm.input_char('d');
    let ts = gwm.game().timestep();
    gwm.update(Instant::now() + ts);
    assert_eq!(gwm.game().snake().back(), Some(&(6, 4)));

    // After the step, steering unlocks: 'd' turns right again.
    gwm.input_char('d');
    gwm.update(Instant::now() + 2 * ts);
    assert_eq!(gwm.game().snake().back(), Some(&(7, 4)));
}

#[test]
fn wasd_types_with_prompt_open() {
    // With a name prompt open, w/a/s/d type into it and steering is
    // suspended.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.restore_for_test(vec![(5, 5), (6, 5)], (10, 10), Direction::Right, 0);
    gwm.open_name_prompt();

    gwm.input_char('w');
    gwm.input_char('a');
    assert_eq!(gwm.name_prompt_buffer(), Some("wa"));

    // The snake kept its direction while the prompt was typed into.
    let ts = gwm.game().timestep();
    gwm.update(Instant::now() + ts);
    assert_eq!(gwm.game().snake().back(), Some(&(7, 5)));
}

////////////////////////////////////////////////////////////// Save / load / delete
use crate::save::{FileStorage, MemoryStorage, SavedGame, Storage, StorageError};

/// A game mid-play with a known state: 2-cell snake heading Right on the
/// Normal board, food away from its path, two growth squares pending.
fn armed_game() -> GameWithMenu {
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    gwm.restore_for_test(vec![(5, 5), (6, 5)], (10, 10), Direction::Right, 2);
    gwm
}

#[test]
fn save_roundtrip() {
    // Two independent games share one backend through a temp directory.
    let dir = std::env::temp_dir().join(format!("snake-save-rt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut storage = FileStorage::with_dir(dir.clone());

    let mut game = armed_game();
    game.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(game.save("slot1").is_ok());

    // The stored bytes parse back to the exact snapshot.
    let saved = SavedGame::from_game(game.game(), "slot1".to_string());
    let raw = storage.load("slot1").unwrap();
    assert_eq!(
        SavedGame::from_json(&String::from_utf8_lossy(&raw)).unwrap(),
        saved
    );

    // And restoring it in a second game reproduces every gameplay field.
    let mut loaded = GameWithMenu::default();
    loaded.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(loaded.load("slot1").is_ok());
    assert_eq!(loaded.game_or_menu(), GameOrMenu::InGame);
    assert_eq!(*loaded.game().snake(), *game.game().snake());
    assert_eq!(loaded.game().food(), game.game().food());
    assert_eq!(loaded.game().direction(), game.game().direction());
    assert_eq!(loaded.game().growth_pending(), game.game().growth_pending());
    assert_eq!(loaded.game().difficulty(), game.game().difficulty());
    assert_eq!(
        (loaded.game().width(), loaded.game().height()),
        (game.game().width(), game.game().height())
    );
    assert_eq!(loaded.game().timestep(), game.game().timestep());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_save_in_menu() {
    // Main menu: there is no active game to save.
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    assert!(matches!(gwm.save("slot1"), Err(StorageError::Invalid(_))));

    // A finished game cannot be saved either.
    let mut over = armed_game();
    over.attach_storage(Box::new(MemoryStorage::default()));
    drive_into_wall(&mut over);
    assert!(over.game().is_over());
    assert!(matches!(over.save("slot1"), Err(StorageError::Invalid(_))));

    // Nothing was written in either case.
    assert!(matches!(gwm.load("slot1"), Err(StorageError::NotFound)));
}

#[test]
fn save_from_pause() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    // Start a game, pause it and open the save/load screen from the pause screen.
    gwm.enter_pressed();
    gwm.space_pressed();
    gwm.enter_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::SaveLoad);

    // Select slot 1, confirm Save, answer Yes, type a name and confirm it.
    gwm.enter_pressed();
    gwm.right_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();
    for c in "abc".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed();

    // The save lands under the slot's fixed key, named by the user.
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("abc"));
    assert!(gwm.stored_bytes("slot1").is_some());
    assert!(gwm.stored_bytes("abc").is_none());
}

/// A stray arrow press while a name prompt is open moves the save/load
/// cursor but must not redirect the pending save/rename: the target slot
/// is locked when naming starts (`return_to_selected_slot`) and read from
/// that lock at confirm time, not from the roaming cursor.
#[test]
fn stray_arrows_dont_redirect_naming() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    // Real flow into the save-name prompt for slot 1.
    gwm.enter_pressed();
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.enter_pressed();
    gwm.right_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();

    // One stray arrow press while naming: the cursor wanders off the slot,
    // the pending save must not follow it.
    gwm.down_pressed();
    for c in "ab".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed();

    // The save still landed in slot 1, not wherever the cursor strayed.
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("ab"));
    assert_eq!(gwm.slot_names()[1], None);
    assert!(gwm.stored_bytes("slot1").is_some());
}

/// Memory storage whose saves fail while the shared flag is set — drives
/// the storage-error path of the save-name prompt (message + retry).
struct FlakyStorage {
    inner: save::MemoryStorage,
    fail_save: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl save::Storage for FlakyStorage {
    fn save(&mut self, name: &str, data: &[u8]) -> Result<(), save::StorageError> {
        if self.fail_save.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(save::StorageError::Io(std::io::Error::other("disk full")));
        }
        self.inner.save(name, data)
    }

    fn load(&mut self, name: &str) -> Result<Vec<u8>, save::StorageError> {
        self.inner.load(name)
    }

    fn delete(&mut self, name: &str) -> Result<(), save::StorageError> {
        self.inner.delete(name)
    }
}

/// A storage failure while saving must surface as a message, keep the
/// prompt (and its pending action) open, and let the very next Enter land
/// the save once storage recovers — no retyping required.
#[test]
fn storage_error_keeps_prompt_for_retry() {
    let fail_save = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(FlakyStorage {
        inner: save::MemoryStorage::default(),
        fail_save: fail_save.clone(),
    }));
    // Real flow into the save-name prompt (same as save_from_pause).
    gwm.enter_pressed();
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.enter_pressed();
    gwm.right_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();
    for c in "abc".chars() {
        gwm.input_char(c);
    }

    // Storage fails: the error becomes the message, the prompt stays open
    // with the typed name, and the pending action survives for the retry.
    gwm.enter_pressed();
    assert_eq!(
        gwm.menu().save_load().unwrap().message(),
        Some("I/O error: disk full")
    );
    assert_eq!(gwm.name_prompt_buffer(), Some("abc"));

    // Storage recovers; the next Enter retries the same save — no retyping.
    fail_save.store(false, std::sync::atomic::Ordering::Relaxed);
    gwm.enter_pressed();
    assert_eq!(
        gwm.menu().save_load().unwrap().message(),
        None,
        "the retry cleared the error"
    );
    assert_eq!(gwm.name_prompt_buffer(), None, "the prompt closed");
    assert_eq!(gwm.slot_names()[0].as_deref(), Some("abc"));
    assert!(gwm.stored_bytes("slot1").is_some());
}

/// From an open save screen with the target slot under the cursor (no prompt
/// or question open): make sure it is selected, confirm Save -> Yes, type
/// `name`, confirm.
fn confirm_save_name(gwm: &mut GameWithMenu, name: &str) {
    // Enter selects the slot under the cursor — unless it is already
    // selected, in which case Enter would deselect it (toggle).
    let needs_select = gwm.menu().save_load().is_some_and(|sl| {
        sl.section() == SaveLoadSection::Slots && sl.selected_slot() != Some(sl.cursor())
    });
    if needs_select {
        gwm.enter_pressed(); // Select the slot under the cursor.
    }
    gwm.right_pressed(); // Actions column (the switch keeps the cursor index).
    // Walk back up to "Save" if the cursor landed on a later action.
    loop {
        let on_later_action = gwm
            .menu()
            .save_load()
            .is_some_and(|sl| sl.section() == SaveLoadSection::Actions && sl.cursor() != 0);
        if !on_later_action {
            break;
        }
        gwm.up_pressed();
    }
    gwm.enter_pressed(); // Open the Save question.
    gwm.down_pressed(); // Highlight Yes.
    gwm.enter_pressed(); // Confirm: the name prompt opens empty.
    for c in name.chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed(); // Confirm the name.
}

#[test]
fn duplicate_name_rejected() {
    let mut gwm = armed_game();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    // Slot 1 already holds a save named "slot1".
    assert!(gwm.save("slot1").is_ok());

    // Move the snake so the live state differs from slot 1's.
    let ts = gwm.game().timestep();
    gwm.update(web_time::Instant::now() + ts * 2);

    // Open the save screen and put the cursor on slot 2.
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();

    // Saving under a name another slot already uses is rejected...
    confirm_save_name(&mut gwm, "slot1");
    assert_eq!(gwm.slot_names()[1], None);
    assert!(gwm.stored_bytes("slot2").is_none());
    let msg = gwm.menu().save_load().unwrap().message().unwrap();
    assert!(msg.contains("slot1"));

    // ...but a different case is a different name and goes through.
    gwm.escape_pressed(); // Cancel the stuck prompt (cursor stays on slot 2).
    confirm_save_name(&mut gwm, "Slot1");
    assert_eq!(gwm.slot_names()[1].as_deref(), Some("Slot1"));
}

#[test]
fn identical_state_rejected() {
    let mut gwm = armed_game();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    // Slot 1 holds the current game state under its own name.
    assert!(gwm.save("slot1").is_ok());

    // Saving that very same live state into slot 2 is rejected, even though
    // the name differs.
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    confirm_save_name(&mut gwm, "two");

    assert_eq!(gwm.slot_names()[1], None);
    assert!(gwm.stored_bytes("slot2").is_none());
    let msg = gwm.menu().save_load().unwrap().message().unwrap();
    assert!(msg.contains("state"));
}

#[test]
fn rename_duplicate_name_rejected() {
    let mut gwm = armed_game();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    assert!(gwm.save("slot1").is_ok()); // slot 1 named "slot1"

    // Move the snake and save a different state into slot 2.
    let ts = gwm.game().timestep();
    gwm.update(web_time::Instant::now() + ts * 2);
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.down_pressed(); // cursor on slot 2
    confirm_save_name(&mut gwm, "two");
    assert_eq!(gwm.slot_names()[1].as_deref(), Some("two"));

    // Renaming slot 2 to slot 1's name is rejected...
    gwm.right_pressed(); // actions column: cursor 1 = Rename
    gwm.enter_pressed(); // open the Rename question
    gwm.down_pressed(); // highlight Yes
    gwm.enter_pressed(); // prompt opens pre-filled with "two"
    for _ in 0..3 {
        gwm.backspace_pressed();
    }
    for c in "slot1".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed(); // confirm -> rejected
    assert_eq!(gwm.slot_names()[1].as_deref(), Some("two")); // unchanged
    let raw = gwm.stored_bytes("slot2").unwrap();
    assert_eq!(
        SavedGame::from_json(&String::from_utf8_lossy(&raw))
            .unwrap()
            .name,
        "two"
    );
    let msg = gwm.menu().save_load().unwrap().message().unwrap();
    assert!(msg.contains("slot1"));

    // ...but renaming to a free name goes through.
    gwm.escape_pressed(); // cancel the stuck prompt (cursor back on slot 2)
    gwm.right_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();
    for _ in 0..3 {
        gwm.backspace_pressed();
    }
    for c in "three".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed();
    assert_eq!(gwm.slot_names()[1].as_deref(), Some("three"));
}

/// A rejected save/rename keeps the prompt open so the name can be
/// corrected — and the corrected name must actually go through when Enter
/// is pressed again (the pending action has to survive the failed attempt).
#[test]
fn stuck_prompt_retry_confirms() {
    let mut gwm = armed_game();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    assert!(gwm.save("slot1").is_ok()); // slot 1 named "slot1"

    // Save a different state into slot 2 (named "two").
    let ts = gwm.game().timestep();
    gwm.update(web_time::Instant::now() + ts * 2);
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    confirm_save_name(&mut gwm, "two");

    // Rename slot 2 to slot 1's name: rejected, the prompt stays open.
    gwm.right_pressed();
    gwm.enter_pressed(); // Rename question
    gwm.down_pressed(); // Yes
    gwm.enter_pressed(); // prompt opens pre-filled "two"
    for _ in 0..3 {
        gwm.backspace_pressed();
    }
    for c in "slot1".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed(); // rejected: duplicate name
    assert_eq!(gwm.name_prompt_buffer(), Some("slot1"));

    // Correct the name and confirm again — this must go through.
    for _ in 0..5 {
        gwm.backspace_pressed();
    }
    for c in "three".chars() {
        gwm.input_char(c);
    }
    gwm.enter_pressed();
    assert_eq!(gwm.name_prompt_buffer(), None);
    assert_eq!(gwm.slot_names()[1].as_deref(), Some("three"));
    let raw = gwm.stored_bytes("slot2").unwrap();
    assert_eq!(
        SavedGame::from_json(&String::from_utf8_lossy(&raw))
            .unwrap()
            .name,
        "three"
    );
}

#[test]
fn deselect_slot() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game from the main menu
    assert!(gwm.save("slot1").is_ok());

    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen (cursor on slot 1)

    gwm.enter_pressed(); // select slot 1
    assert_eq!(gwm.menu().save_load().unwrap().selected_slot(), Some(0));

    // Enter again on the already selected slot deselects it.
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.selected_slot(), None);
    assert!(sl.message().is_none());

    // Actions guard against a missing selection after deselection.
    gwm.right_pressed(); // actions column: cursor on "Save"
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.message(), Some("Select a slot first"));

    // Selecting another slot still works.
    gwm.left_pressed(); // back to the slots column
    gwm.down_pressed(); // cursor to slot 2
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.selected_slot(), Some(1));
    assert!(sl.message().is_none());
}

#[test]
fn question_arrow_actions() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game from the main menu
    assert!(gwm.save("slot1").is_ok());

    // Pause, open the save screen and select the filled slot.
    gwm.space_pressed();
    gwm.enter_pressed();
    gwm.enter_pressed(); // select the slot under the cursor (slot 1)
    gwm.right_pressed(); // actions column: cursor on "Save"
    gwm.enter_pressed(); // open the Save question

    let sl = gwm.menu().save_load().unwrap();
    assert!(sl.question().is_some());
    assert_eq!(sl.section(), SaveLoadSection::Actions);
    assert_eq!(sl.cursor(), 0);
    assert!(!sl.answer_yes());

    // Left/right must not move the cursor while a question is open...
    gwm.left_pressed();
    gwm.right_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.section(), SaveLoadSection::Actions);
    assert_eq!(sl.cursor(), 0);

    // ...but every arrow cycles the highlighted answer.
    gwm.right_pressed();
    assert!(gwm.menu().save_load().unwrap().answer_yes());
    gwm.left_pressed();
    assert!(!gwm.menu().save_load().unwrap().answer_yes());
    gwm.down_pressed();
    assert!(gwm.menu().save_load().unwrap().answer_yes());
    gwm.up_pressed();
    assert!(!gwm.menu().save_load().unwrap().answer_yes());
}

#[test]
fn preview_hidden_while_question_open() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game from the main menu
    assert!(gwm.save("slot1").is_ok());

    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen (cursor on filled slot 1)
    assert!(gwm.preview().is_some());

    gwm.enter_pressed(); // select the slot under the cursor
    gwm.right_pressed(); // actions column: cursor on "Save"
    assert!(gwm.preview().is_some());

    gwm.enter_pressed(); // open the Save question
    let sl = gwm.menu().save_load().unwrap();
    assert!(sl.question().is_some());
    // The preview is hidden while a question is displayed.
    assert!(gwm.preview().is_none());

    // Answering No closes the question and brings the preview back.
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert!(sl.question().is_none());
    assert!(gwm.preview().is_some());
}

#[test]
fn load_from_menu() {
    // The two games share one backend through a temp directory.
    let dir = std::env::temp_dir().join(format!("snake-save-lfm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut game = armed_game();
    game.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(game.save("slot1").is_ok());

    // Loading is allowed from the main menu: it resumes the saved game.
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InMainMenu);
    assert!(gwm.load("slot1").is_ok());
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InGame);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn json_edge_cases() {
    // Hand-crafted JSON that does not match the schema is a Parse error
    // (never a panic), and out-of-range values are caught by validate.
    let gwm = armed_game();
    let good = SavedGame::from_game(gwm.game(), "edge".to_string())
        .to_json()
        .unwrap();
    let base = || serde_json::from_str::<serde_json::Value>(&good).unwrap();

    // Missing field.
    let mut v = base();
    v.as_object_mut().unwrap().remove("snake");
    assert!(matches!(
        SavedGame::from_json(&v.to_string()),
        Err(StorageError::Parse(_))
    ));

    // Wrong type (string where a number belongs).
    let mut v = base();
    v["width"] = "25".into();
    assert!(matches!(
        SavedGame::from_json(&v.to_string()),
        Err(StorageError::Parse(_))
    ));

    // Negative snake coordinate (usize cannot hold it).
    let mut v = base();
    v["snake"] = serde_json::json!([[-1, 0]]);
    assert!(matches!(
        SavedGame::from_json(&v.to_string()),
        Err(StorageError::Parse(_))
    ));

    // A timestep that overflows u32.
    let mut v = base();
    v["timestep_ms"] = serde_json::json!(5_000_000_000u64);
    assert!(matches!(
        SavedGame::from_json(&v.to_string()),
        Err(StorageError::Parse(_))
    ));

    // A huge but parseable board size parses, then fails validation (the
    // board no longer matches the difficulty).
    let mut v = base();
    v["width"] = serde_json::json!(u64::MAX);
    let saved = SavedGame::from_json(&v.to_string()).unwrap();
    assert!(matches!(saved.validate(), Err(StorageError::Invalid(_))));
}

#[test]
fn none_direction() {
    // A multi-cell snake with direction None (only possible in a
    // hand-edited save) would duplicate its head cell on the next step;
    // validation must reject it.
    let gwm = armed_game();
    let mut saved = SavedGame::from_game(gwm.game(), "none_dir".to_string());
    saved.direction = Direction::None;
    assert!(matches!(saved.validate(), Err(StorageError::Invalid(_))));
}

#[test]
fn none_direction_growth_pending() {
    // Same family, one case over: a single-cell snake with direction None
    // is the legitimate starting state, but only with zero pending growth.
    // The None step re-pushes the head, and pending growth keeps the tail,
    // so the head cell would be duplicated; validation must reject it.
    let gwm = armed_game();
    let mut saved = SavedGame::from_game(gwm.game(), "none_growth".to_string());
    saved.snake = vec![(5, 5)];
    saved.direction = Direction::None;
    saved.growth_pending = 3;
    assert!(matches!(saved.validate(), Err(StorageError::Invalid(_))));
}

#[test]
fn delete_save() {
    let mut game: GameWithMenu = armed_game();
    game.attach_storage(Box::new(MemoryStorage::default()));
    assert!(game.save("slot1").is_ok());
    assert!(matches!(game.delete_save("slot1"), Ok(())));
    // Deleting again reports NotFound.
    assert!(matches!(
        game.delete_save("slot1"),
        Err(StorageError::NotFound)
    ));
}

#[test]
fn corrupt_load() {
    let mut gwm = armed_game();
    let mut storage = MemoryStorage::default();
    storage.save("bad", b"not json").unwrap();
    gwm.attach_storage(Box::new(storage));
    assert!(matches!(gwm.load("bad"), Err(StorageError::Parse(_))));
}

#[test]
fn invalid_load() {
    let mut gwm = armed_game();
    let mut storage = MemoryStorage::default();

    // Food inside the snake.
    let mut bad = SavedGame::from_game(gwm.game(), "badfood".to_string());
    bad.food = *bad.snake.last().unwrap();
    storage
        .save("badfood", bad.to_json().unwrap().as_bytes())
        .unwrap();

    // Unsupported version.
    let mut old = SavedGame::from_game(gwm.game(), "old_version".to_string());
    old.version = 99;
    storage
        .save("old", old.to_json().unwrap().as_bytes())
        .unwrap();

    // Board size that does not match the difficulty.
    let mut wrong = SavedGame::from_game(gwm.game(), "wrong_size".to_string());
    wrong.width = 99;
    storage
        .save("wrong_size", wrong.to_json().unwrap().as_bytes())
        .unwrap();

    // Zero timestep.
    let mut fast = SavedGame::from_game(gwm.game(), "fast".to_string());
    fast.timestep_ms = 0;
    storage
        .save("fast", fast.to_json().unwrap().as_bytes())
        .unwrap();

    // Empty name.
    let mut empty_name = SavedGame::from_game(gwm.game(), String::new());
    empty_name.timestep_ms = 0;
    storage
        .save("", empty_name.to_json().unwrap().as_bytes())
        .unwrap();

    gwm.attach_storage(Box::new(storage));
    assert!(matches!(gwm.load("badfood"), Err(StorageError::Invalid(_))));
    assert!(matches!(gwm.load("old"), Err(StorageError::Invalid(_))));
    assert!(matches!(
        gwm.load("wrong_size"),
        Err(StorageError::Invalid(_))
    ));
    assert!(matches!(gwm.load("fast"), Err(StorageError::Invalid(_))));
    // Empty and reserved names are rejected before any backend is touched.
    assert!(matches!(gwm.load(""), Err(StorageError::Invalid(_))));
    assert!(matches!(gwm.load("<Empty>"), Err(StorageError::Invalid(_))));
}

#[test]
fn file_roundtrip() {
    let dir = std::env::temp_dir().join(format!("snake-save-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut storage = FileStorage::with_dir(dir.clone());

    let mut game = armed_game();
    game.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(game.save("slot1").is_ok());

    let mut loaded = GameWithMenu::default();
    loaded.attach_storage(Box::new(FileStorage::with_dir(dir.clone())));
    assert!(loaded.load("slot1").is_ok());
    assert_eq!(*loaded.game().snake(), *game.game().snake());
    assert_eq!(loaded.game().food(), game.game().food());

    assert!(matches!(storage.delete("slot1"), Ok(())));
    assert!(matches!(
        storage.delete("slot1"),
        Err(StorageError::NotFound)
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bad_name() {
    // Names must not be able to escape the save directory.
    let mut storage = FileStorage::with_dir(std::env::temp_dir());
    assert!(matches!(
        storage.save("../evil", b"x"),
        Err(StorageError::Invalid(_))
    ));
    assert!(matches!(storage.load("a/b"), Err(StorageError::Invalid(_))));
}

#[test]
fn load_unpause() {
    // The user's exact flow: play, pause, load a save from the pause screen,
    // then resume with space.
    let mut gwm = GameWithMenu::default();
    gwm.set_game_or_menu(GameOrMenu::InGame);
    // Head is at the back of the deque: it moves right into an empty cell.
    gwm.restore_for_test(vec![(4, 5), (5, 5)], (10, 10), Direction::Right, 0);
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    assert!(gwm.save("slot1").is_ok());

    // Pause, pick "Load game" on the pause screen and open it.
    gwm.space_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();
    assert_eq!(gwm.menu().menu_type(), MenuType::SaveLoad);

    // Select slot 1, confirm Load, answer Yes.
    gwm.enter_pressed();
    gwm.right_pressed();
    gwm.enter_pressed();
    gwm.down_pressed();
    gwm.enter_pressed();

    // Back in the (paused) game: space must resume it and the snake must move.
    assert_eq!(gwm.game_or_menu(), GameOrMenu::InGame);
    assert!(gwm.game().is_paused());
    gwm.space_pressed();
    assert!(!gwm.game().is_paused());
    let ts = gwm.game().timestep();
    gwm.update(web_time::Instant::now() + ts * 2);
    // Two timesteps elapsed: two steps of catch-up.
    assert_eq!(gwm.game().snake().back(), Some(&(7, 5)));
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: crafted saves
#[test]
fn crafted_saves_rejected() {
    // Hand-edited saves describing impossible states: an overlapping snake,
    // an off-board snake cell and off-board food are all rejected.
    let gwm = armed_game();

    let mut overlap = SavedGame::from_game(gwm.game(), "overlap".to_string());
    overlap.snake[0] = *overlap.snake.last().unwrap();
    assert!(matches!(overlap.validate(), Err(StorageError::Invalid(_))));

    let mut off_board = SavedGame::from_game(gwm.game(), "off_board".to_string());
    off_board.snake[0] = (25, 25); // just past the 25x25 board's corner
    assert!(matches!(
        off_board.validate(),
        Err(StorageError::Invalid(_))
    ));

    let mut off_food = SavedGame::from_game(gwm.game(), "off_food".to_string());
    off_food.food = (5, 25);
    assert!(matches!(off_food.validate(), Err(StorageError::Invalid(_))));
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: v1 -> v2 migration
#[test]
fn v1_migrates_and_rejects() {
    // v1 saves predate the name field: from_json migrates them forward
    // (empty name, current version), and the empty name then fails
    // validation, so the load reports invalid instead of loading anonymously.
    let gwm = armed_game();
    let json = SavedGame::from_game(gwm.game(), "old".to_string())
        .to_json()
        .unwrap();
    let mut value = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    let object = value.as_object_mut().unwrap();
    object.insert("version".into(), 1.into());
    object.remove("name");
    let v1 = serde_json::to_string(&value).unwrap();

    let migrated = SavedGame::from_json(&v1).unwrap();
    assert_eq!(migrated.version, save::SAVE_VERSION);
    assert_eq!(migrated.name, "");
    assert!(matches!(migrated.validate(), Err(StorageError::Invalid(_))));

    // And through the full load path the v1 save is rejected.
    let mut gwm = GameWithMenu::default();
    let mut storage = MemoryStorage::default();
    storage.save("slot1", v1.as_bytes()).unwrap();
    gwm.attach_storage(Box::new(storage));
    assert!(matches!(gwm.load("slot1"), Err(StorageError::Invalid(_))));
    // The invalid save also reads as an empty slot.
    assert_eq!(gwm.slot_names()[0], None);
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: settings wrap ends
#[test]
fn custom_value_wrap_ends() {
    // Stepping below the minimum wraps to the maximum and vice versa,
    // for every custom row's range and step.
    let mut gwm = GameWithMenu::default();
    gwm.down_pressed();
    gwm.enter_pressed(); // settings menu
    for _ in 0..6 {
        gwm.right_pressed(); // difficulty to Custom
    }

    // Width 25 -> four left steps of 5 land on the minimum 5, one more
    // wraps to the maximum 150, one right wraps back to 5.
    gwm.down_pressed(); // Width row
    for _ in 0..4 {
        gwm.left_pressed();
    }
    assert_eq!(gwm.menu().settings().custom().width(), 5);
    gwm.left_pressed();
    assert_eq!(gwm.menu().settings().custom().width(), 150);
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().width(), 5);

    // Height behaves the same on its own row.
    gwm.down_pressed(); // Height row
    for _ in 0..4 {
        gwm.left_pressed();
    }
    assert_eq!(gwm.menu().settings().custom().height(), 5);
    gwm.left_pressed();
    assert_eq!(gwm.menu().settings().custom().height(), 150);
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().height(), 5);

    // Speed 100 -> nine left steps of 10 land on the minimum 10, one more
    // wraps to the maximum 1000, one right wraps back to 10.
    gwm.down_pressed(); // Speed row
    for _ in 0..9 {
        gwm.left_pressed();
    }
    assert_eq!(gwm.menu().settings().custom().timestep_ms(), 10);
    gwm.left_pressed();
    assert_eq!(gwm.menu().settings().custom().timestep_ms(), 1000);
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().timestep_ms(), 10);

    // Growth 4 -> three left steps of 1 land on the minimum 1, one more
    // wraps to the maximum 10, one right wraps back to 1.
    gwm.down_pressed(); // Growth row
    for _ in 0..3 {
        gwm.left_pressed();
    }
    assert_eq!(gwm.menu().settings().custom().growth_per_food(), 1);
    gwm.left_pressed();
    assert_eq!(gwm.menu().settings().custom().growth_per_food(), 10);
    gwm.right_pressed();
    assert_eq!(gwm.menu().settings().custom().growth_per_food(), 1);
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: rename guard + cursor clamp
#[test]
fn rename_empty_slot_guarded() {
    // Rename on an empty slot shows the guard message and opens nothing.
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen (cursor on slot 1)

    gwm.enter_pressed(); // select slot 1 (empty)
    gwm.right_pressed(); // actions column
    gwm.down_pressed(); // cursor on Rename
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.message(), Some("No such save to rename"));
    assert_eq!(sl.question(), None);
    assert_eq!(gwm.name_prompt_buffer(), None);
}

#[test]
fn load_empty_slot_not_selectable() {
    // On the load screen an empty slot cannot even be selected: there is
    // nothing to load, so the guard fires immediately instead of after the
    // question is answered Yes.
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.down_pressed(); // cursor onto Load game
    gwm.down_pressed();
    gwm.enter_pressed(); // open the load screen (cursor on slot 1)

    gwm.enter_pressed(); // try to select the empty slot 1
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.selected_slot(), None);
    assert_eq!(
        sl.message(),
        Some("No such save to delete, load, or rename")
    );
    assert_eq!(sl.question(), None);
}

#[test]
fn delete_empty_slot_guarded() {
    // On the save screen an empty slot is only good for saving into:
    // Delete shows the guard and opens no question (rename is already
    // guarded as "No such save to rename").
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen (cursor on slot 1)

    gwm.enter_pressed(); // select slot 1 (empty — allowed for saving)
    gwm.right_pressed(); // actions column
    gwm.down_pressed(); // cursor on Rename
    gwm.down_pressed(); // cursor on Delete
    gwm.enter_pressed();
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.message(), Some("No such save to delete"));
    assert_eq!(sl.question(), None);
}

#[test]
fn column_switch_clamps_cursor() {
    // Moving from Back (actions cursor 3) to the slots column clamps the
    // cursor onto the last slot (2), never past it.
    let mut gwm = GameWithMenu::default();
    gwm.enter_pressed(); // start a game
    gwm.space_pressed(); // pause
    gwm.enter_pressed(); // open the save screen

    gwm.right_pressed(); // actions column
    for _ in 0..3 {
        gwm.down_pressed(); // cursor onto Back
    }
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.section(), SaveLoadSection::Actions);
    assert_eq!(sl.cursor(), 3);

    gwm.left_pressed(); // back to the slots column
    let sl = gwm.menu().save_load().unwrap();
    assert_eq!(sl.section(), SaveLoadSection::Slots);
    assert_eq!(sl.cursor(), 2);
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: difficulty cycle wrap
#[test]
fn difficulty_cycle_wraps() {
    // Right past the last difficulty wraps to the first, left past the
    // first wraps to the last.
    let mut difficulty = Difficulty::Custom;
    difficulty.next_difficulty();
    assert_eq!(difficulty, Difficulty::VeryEasy);
    difficulty.previous_difficulty();
    assert_eq!(difficulty, Difficulty::Custom);

    difficulty.previous_difficulty();
    assert_eq!(difficulty, Difficulty::Simple);
    difficulty.next_difficulty();
    assert_eq!(difficulty, Difficulty::Custom);

    // And the settings menu's Difficulty row wraps the same way.
    let mut gwm = GameWithMenu::default();
    gwm.down_pressed();
    gwm.enter_pressed(); // settings menu, cursor on the Difficulty row
    for _ in 0..9 {
        gwm.right_pressed(); // a full cycle ends where it started (Normal)
    }
    assert_eq!(gwm.menu().settings().difficulty(), Difficulty::Normal);
}

////////////////////////////////////////////////////////////// Bug-hunt round 5: near-full-board food generation
#[test]
fn food_generation_near_full_board() {
    // With one cell free, stepping onto the food must regenerate it on the
    // only reachable free cell (and not loop forever); the snake does not
    // win until it actually covers the last cell.
    let mut game = SnakeGame::custom(5, 5, 1, Duration::from_millis(100)).unwrap();
    // Every cell except (4, 2), (0, 0) and the head (3, 2): 22 cells, then
    // the head pushed last.
    let mut snake: Vec<(usize, usize)> = Vec::new();
    for y in 0..5 {
        for x in 0..5 {
            if (x, y) != (4, 2) && (x, y) != (0, 0) && (x, y) != (3, 2) {
                snake.push((x, y));
            }
        }
    }
    snake.push((3, 2));
    game.restore_state(
        snake.clone(),
        (4, 2),
        Direction::Right,
        0,
        1,
        Duration::from_millis(100),
    );
    game.change_paused(); // restored games start paused

    // Step onto the food: the tail vacates its cell, so two cells are free
    // before the regen and the food must land on one of them, never on the
    // snake (this also proves the generator terminated).
    game.update(Instant::now() + Duration::from_millis(150));
    assert!(!game.is_over());
    assert!(!game.is_won());
    assert_eq!(game.snake().len(), 23);
    let food = game.food();
    assert!(food.0 < 5 && food.1 < 5);
    assert!(!game.snake().contains(&food));
    // The head moved onto the old food cell.
    assert_eq!(game.snake().back(), Some(&(4, 2)));
}
