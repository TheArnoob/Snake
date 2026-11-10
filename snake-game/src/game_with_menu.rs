use crate::{
    Direction,
    game::{GameDifficulty, SnakeGame},
    menu::{Difficulty, Menu, MenuAction, MenuType, SelectedSetting},
    traits::DrawableOn,
};

#[derive(Debug, Default)]
pub struct GameWithMenu {
    pub(crate) game: SnakeGame,
    pub(crate) menu: Menu,
    pub(crate) game_or_menu: GameOrMenu,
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
    pub fn space_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.game.is_over() || self.game.is_won() {
                    // Space starts a new game at the selected difficulty.
                    self.game = SnakeGame::new(self.menu_difficulty());
                } else {
                    self.game.set_paused(!self.game.is_paused())
                }
            }
            GameOrMenu::InMainMenu => self.handle_menu_action(),
        }
    }

    pub fn enter_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.game.is_over() || self.game.is_won() {
                    // Enter returns to the main menu.
                    self.game_or_menu = GameOrMenu::InMainMenu;
                } else {
                    self.game.set_paused(!self.game.is_paused())
                }
            }
            GameOrMenu::InMainMenu => self.handle_menu_action(),
        }
    }

    fn handle_menu_action(&mut self) {
        match self.menu.enter_or_space_pressed() {
            MenuAction::NoOp => (),
            MenuAction::NewGame => {
                self.game = SnakeGame::new(self.menu_difficulty());
                self.game_or_menu = GameOrMenu::InGame;
            }
        };
    }

    fn menu_difficulty(&self) -> GameDifficulty {
        match self.menu.settings().difficulty() {
            Difficulty::Easy => GameDifficulty::Easy,
            Difficulty::Normal => GameDifficulty::Normal,
            Difficulty::Hard => GameDifficulty::Hard,
            Difficulty::Extreme => GameDifficulty::Extreme,
            Difficulty::Insane => GameDifficulty::Insane,
            Difficulty::VeryEasy => GameDifficulty::VeryEasy,
            Difficulty::ExtremelyEasy => GameDifficulty::ExtremelyEasy,
            Difficulty::Simple => GameDifficulty::Simple,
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
                    // Two lines at a small size so the message fits on screen.
                    frame.draw_text(
                        "Game Over. Press space to start a new game",
                        (255, 0, 0),
                        frame.width() / 2,
                        frame.height() / 2 - 15,
                        10f32,
                    );
                    frame.draw_text(
                        &format!(
                            "and enter to return to the menu. Your score: {:?}",
                            self.game.score()
                        ),
                        (255, 0, 0),
                        frame.width() / 2,
                        frame.height() / 2,
                        10f32,
                    );
                } else if self.game.is_won() {
                    // Two lines at a small size so the message fits on screen.
                    frame.draw_text(
                        "You win! Press space to start a new game",
                        (0, 255, 0),
                        frame.width() / 2,
                        frame.height() / 2 - 15,
                        10f32,
                    );
                    frame.draw_text(
                        &format!(
                            "and enter to return to the menu. Your score: {:?}",
                            self.game.score()
                        ),
                        (0, 255, 0),
                        frame.width() / 2,
                        frame.height() / 2,
                        10f32,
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
