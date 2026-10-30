use crate::{
    Direction,
    game::{GameDifficulty, SnakeGame},
    menu::{Difficulty, Menu, MenuAction, MenuType, SelectedSetting},
    traits::DrawableOn,
};

#[derive(Debug, Default)]
pub struct GameWithMenu {
    game: SnakeGame,
    menu: Menu,
    game_or_menu: GameOrMenu,
}
impl GameWithMenu {
    #[cfg(test)]
    pub fn new(difficulty: GameDifficulty) -> Self {
        GameWithMenu {
            game: SnakeGame::new(difficulty),
            menu: Menu::new(),
            game_or_menu: GameOrMenu::InMainMenu,
        }
    }

    pub fn update(&mut self, now: web_time::Instant) {
        match self.game_or_menu {
            GameOrMenu::InGame => {
                self.game.update(now);
            }
            GameOrMenu::InMainMenu => {
                self.menu.update(now);
            }
        }
    }

    pub fn up_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => self.game.change_direction(Direction::Up),
            GameOrMenu::InMainMenu => self.menu.select_previous_option(),
        }
    }

    pub fn left_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => self.game.change_direction(Direction::Left),
            GameOrMenu::InMainMenu => match self.menu.menu_type() {
                MenuType::MainMenu => (),
                MenuType::SettingsMenu => match self.menu.menu_type() {
                    MenuType::MainMenu => (),
                    MenuType::SettingsMenu => match self.menu.selected_setting() {
                        SelectedSetting::Difficulty => self.menu.previous_difficulty(),
                        SelectedSetting::Back => (),
                    },
                },
            },
        }
    }
    pub fn down_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => self.game.change_direction(Direction::Down),
            GameOrMenu::InMainMenu => self.menu.select_next_option(),
        }
    }

    pub fn right_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => self.game.change_direction(Direction::Right),
            GameOrMenu::InMainMenu => match self.menu.menu_type() {
                MenuType::MainMenu => (),
                MenuType::SettingsMenu => match self.menu.selected_setting() {
                    SelectedSetting::Difficulty => self.menu.next_difficulty(),
                    SelectedSetting::Back => (),
                },
            },
        }
    }
    pub fn enter_or_space_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => {
                let difficulty = match self.menu.settings().difficulty() {
                    Difficulty::Easy => GameDifficulty::Easy,
                    Difficulty::Normal => GameDifficulty::Normal,
                    Difficulty::Hard => GameDifficulty::Hard,
                    Difficulty::Extreme => GameDifficulty::Extreme,
                    Difficulty::Insane => GameDifficulty::Insane,
                    Difficulty::VeryEasy => GameDifficulty::VeryEasy,
                };

                if self.game.is_over() || self.game.is_won() {
                    self.game_or_menu = GameOrMenu::InMainMenu;
                    self.game = SnakeGame::new(difficulty)
                } else {
                    self.game.set_paused(!self.game.is_paused())
                }
            }
            GameOrMenu::InMainMenu => {
                match self.menu.enter_or_space_pressed() {
                    MenuAction::NoOp => (),
                    MenuAction::NewGame => {
                        let difficulty = match self.menu.settings().difficulty() {
                            Difficulty::Easy => GameDifficulty::Easy,
                            Difficulty::Normal => GameDifficulty::Normal,
                            Difficulty::Hard => GameDifficulty::Hard,
                            Difficulty::Extreme => GameDifficulty::Extreme,
                            Difficulty::Insane => GameDifficulty::Insane,
                            Difficulty::VeryEasy => GameDifficulty::VeryEasy,
                        };
                        self.game = SnakeGame::new(difficulty);
                        self.game_or_menu = GameOrMenu::InGame;
                    }
                };
            }
        }
    }

    pub fn draw<T: DrawableOn>(&self, frame: &mut T) {
        let game_width = self.game.width();
        let game_height = self.game.height();

        let selected_color = (255, 255, 0);
        let unselected_color = (255, 255, 255);

        let text_size: u8 = 50;
        let text_gap: u8 = text_size + 15;

        match self.game_or_menu {
            GameOrMenu::InGame => {
                for (snake_x, snake_y) in self.game.snake() {
                    draw_snake_square(
                        frame,
                        (0, 255, 0),
                        (*snake_x, *snake_y),
                        (game_width, game_height),
                    );
                }

                if self.game.is_paused() {
                    frame.draw_text(
                        "Paused",
                        (255, 255, 255),
                        frame.width() / 2,
                        frame.height() / 2,
                        25.,
                    );
                }
                draw_snake_square(
                    frame,
                    (255, 0, 0),
                    self.game.food(),
                    (game_width, game_height),
                );

                // Relative to the frame so it stays on screen in both
                // frontends (bevy's frame is a fixed 1220×620).
                frame.draw_text(
                    &format!("Your score: {:?}", self.game.score()),
                    (255, 255, 255),
                    frame.width() / 2,
                    text_size as usize,
                    25f32,
                );

                if self.game.is_over() {
                    frame.draw_text(
                        &format!(
                            "Game Over. Press space to start a new game. Your score: {:?}",
                            self.game.score()
                        ),
                        (255, 0, 0),
                        frame.width() / 2,
                        frame.height() / 2,
                        25f32,
                    );
                } else if self.game.is_won() {
                    frame.draw_text(
                        &format!(
                            "You win! Press space to start a new game. Your score: {:?}",
                            self.game.score()
                        ),
                        (0, 255, 0),
                        frame.width() / 2,
                        frame.height() / 2,
                        25f32,
                    );
                }
            }
            GameOrMenu::InMainMenu => {
                for (i, currrent_selected_option) in
                    self.menu.all_possibilities().iter().enumerate()
                {
                    let color_rgb = if i == self.menu.selected_option() as usize {
                        selected_color
                    } else {
                        unselected_color
                    };

                    frame.draw_text(
                        currrent_selected_option,
                        color_rgb,
                        frame.width() / 2,
                        frame.height() / 2 + ((i as u8) * text_gap) as usize,
                        text_size as f32,
                    );
                }
            }
        }
    }
}
/// This function does a transformation from the logic to the graphics and draws the square.
/// Can draw a square in any color or size
pub fn draw_snake_square<T: DrawableOn>(
    frame: &mut T,
    color: (u8, u8, u8),
    (square_x, square_y): (usize, usize),
    (game_square_width, game_square_height): (usize, usize),
) {
    // Tile the frame exactly with floor arithmetic: column x spans
    // [x * W / N, (x + 1) * W / N] pixels, so the last column/row absorbs
    // the remainder of integer division and no gap remains on the right or
    // bottom edge.
    let x0 = square_x * frame.width() / game_square_width;
    let x1 = (square_x + 1) * frame.width() / game_square_width;
    let y0 = square_y * frame.height() / game_square_height;
    let y1 = (square_y + 1) * frame.height() / game_square_height;

    frame.fill_rectangle((x1 - x0, y1 - y0), color, (x0, y0));
}

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub enum GameOrMenu {
    InGame,
    #[default]
    InMainMenu,
}

#[cfg(test)]
mod tests {
    use crate::{
        Direction,
        game::GameDifficulty,
        game_with_menu::{draw_snake_square, GameOrMenu, GameWithMenu},
        menu::SelectedOption,
        traits::DrawableOn,
    };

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
        assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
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
        let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
        assert_eq!(game_with_menu.game_or_menu, GameOrMenu::InMainMenu);
        game_with_menu.enter_or_space_pressed();
        assert_eq!(
            game_with_menu.menu.selected_option(),
            SelectedOption::NewGame as u8
        );
        assert_eq!(game_with_menu.game.is_paused(), false);

        game_with_menu.game_or_menu = GameOrMenu::InGame;
        game_with_menu.enter_or_space_pressed();

        assert_eq!(game_with_menu.game.is_paused(), true);
    }

    // A frame that records every rectangle it is asked to fill.
    struct RecordingFrame {
        width: usize,
        height: usize,
        rects: Vec<((usize, usize), (usize, usize))>,
        texts: Vec<(String, usize, usize)>,
    }

    impl DrawableOn for RecordingFrame {
        fn draw_text(
            &mut self,
            text: &str,
            _color_rgb: (u8, u8, u8),
            x: usize,
            y: usize,
            _size: f32,
        ) {
            self.texts.push((text.to_string(), x, y));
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
    fn draw_snake_square_tiles_the_frame_exactly() {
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
    fn score_text_is_drawn_within_the_frame() {
        let mut game_with_menu = GameWithMenu::new(GameDifficulty::Normal);
        game_with_menu.game_or_menu = GameOrMenu::InGame;
        // Bevy's fixed frame size: the old hardcoded (500, 700) was below it.
        let (width, height) = (1220usize, 620usize);
        let mut frame = RecordingFrame { width, height, rects: Vec::new(), texts: Vec::new() };

        game_with_menu.draw(&mut frame);

        let score = frame
            .texts
            .iter()
            .find(|(text, _, _)| text.starts_with("Your score"))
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
}
