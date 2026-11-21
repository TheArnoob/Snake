use crate::{
    Direction,
    game::{GameDifficulty, SnakeGame},
    menu::{Difficulty, Menu, MenuAction, MenuType, SelectedSetting},
    save::{SavedGame, Storage, StorageError},
    traits::DrawableOn,
};

#[derive(Default)]
pub struct GameWithMenu {
    game: SnakeGame,
    menu: Menu,
    game_or_menu: GameOrMenu,
    /// Save/load backend attached by the frontend at startup. None until
    /// `attach_storage` is called (iced never attaches one).
    storage: Option<Box<dyn Storage + Send + Sync>>,
    /// Buffer of an open save-name prompt; None when no prompt is open.
    name_prompt: Option<String>,
}

impl GameWithMenu {
    #[cfg(test)]
    pub fn new(difficulty: GameDifficulty) -> Self {
        GameWithMenu {
            game: SnakeGame::new(difficulty),
            menu: Menu::new(),
            game_or_menu: GameOrMenu::InMainMenu,
            storage: None,
            name_prompt: None,
        }
    }

    /// The live game (read-only; tests use the `#[cfg(test)]` seams below).
    pub fn game(&self) -> &SnakeGame {
        &self.game
    }

    /// The menu state.
    pub fn menu(&self) -> &Menu {
        &self.menu
    }

    /// Whether the screen shows the game or the main menu.
    pub fn game_or_menu(&self) -> GameOrMenu {
        self.game_or_menu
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
            // Only the settings menu reacts to left/right.
            GameOrMenu::InMainMenu if self.menu.menu_type() == MenuType::SettingsMenu => {
                match self.menu.selected_setting() {
                    SelectedSetting::Difficulty => self.menu.previous_difficulty(),
                    SelectedSetting::Back => (),
                }
            }
            _ => (),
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
            // Only the settings menu reacts to left/right.
            GameOrMenu::InMainMenu if self.menu.menu_type() == MenuType::SettingsMenu => {
                match self.menu.selected_setting() {
                    SelectedSetting::Difficulty => self.menu.next_difficulty(),
                    SelectedSetting::Back => (),
                }
            }
            _ => (),
        }
    }
    pub fn space_pressed(&mut self) {
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.game.is_over() || self.game.is_won() {
                    // Space starts a new game at the selected difficulty.
                    self.game = SnakeGame::new(self.menu_difficulty());
                } else {
                    self.game.change_paused()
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
                    self.game.change_paused()
                }
            }
            GameOrMenu::InMainMenu => self.handle_menu_action(),
        }
    }

    /// Maximum length of a user-typed save name.
    pub const MAX_NAME_LENGTH: usize = 11;

    // ------------------------------------------------------------------
    // Save-name prompt input. The save/load screens open the prompt; until
    // they exist it stays closed, so frontends can route Escape and typed
    // characters unconditionally (everything is a no-op while closed).
    // ------------------------------------------------------------------

    /// Attaches the save/load backend once at startup.
    pub fn attach_storage(&mut self, storage: Box<dyn Storage + Send + Sync>) {
        self.storage = Some(storage);
    }

    /// Esc cancels an open name prompt; no-op when none is open (bevy has
    /// no other use for Escape).
    /// TODO: This is nonsense and has to go. Should be in the UI.
    pub fn escape_pressed(&mut self) {
        if self.name_prompt.is_some() {
            self.name_prompt = None;
        }
    }

    /// Feeds a typed character into the open save-name prompt. Ignored when
    /// no prompt is open; anything outside the name alphabet (ASCII letters,
    /// digits, underscore) or beyond [`Self::MAX_NAME_LENGTH`] characters is
    /// dropped.
    pub fn input_char(&mut self, c: char) {
        if let Some(buffer) = &mut self.name_prompt
            && buffer.len() < Self::MAX_NAME_LENGTH
            && (c.is_ascii_alphanumeric() || c == '_')
        {
            buffer.push(c);
        }
    }

    /// Removes the last character of the open save-name prompt.
    pub fn backspace_pressed(&mut self) {
        if let Some(buffer) = &mut self.name_prompt {
            buffer.pop();
        }
    }

    // ------------------------------------------------------------------
    // Saving. Only an active, unfinished game can be saved: from the main
    // menu there is no game in progress to persist. Loading and deleting
    // work from any screen.
    // ------------------------------------------------------------------

    /// Saves the current game under `name`. Fails with
    /// [`StorageError::Invalid`] when called from the main menu or after the
    /// game has ended (won or lost).
    pub fn save(&mut self, storage: &mut dyn Storage, name: &str) -> Result<(), StorageError> {
        if !matches!(self.game_or_menu, GameOrMenu::InGame)
            || self.game.is_over()
            || self.game.is_won()
        {
            return Err(StorageError::Invalid("no active game to save".into()));
        }
        let saved = SavedGame::from_game(&self.game);
        // Never persist a state that would fail validation on load.
        saved.validate()?;
        storage.save(name, saved.to_json()?.as_bytes())
    }

    /// Loads the save called `name` and resumes it as an active game.
    pub fn load(&mut self, storage: &mut dyn Storage, name: &str) -> Result<(), StorageError> {
        let bytes = storage.load(name)?;
        let saved = SavedGame::from_json(&String::from_utf8_lossy(&bytes))?;
        // Reject impossible states before touching the live game.
        saved.validate()?;
        self.game = SnakeGame::new(saved.difficulty);
        self.game.restore_state(
            saved.snake,
            saved.food,
            saved.direction,
            saved.growth_pending,
            saved.growth_per_food,
            web_time::Duration::from_millis(saved.timestep_ms.into()),
        );
        self.game_or_menu = GameOrMenu::InGame;
        Ok(())
    }

    /// Deletes the save called `name`. Allowed from any screen.
    pub fn delete_save(
        &mut self,
        storage: &mut dyn Storage,
        name: &str,
    ) -> Result<(), StorageError> {
        storage.delete(name)
    }

    fn handle_menu_action(&mut self) {
        match self.menu.enter_or_space_pressed() {
            MenuAction::NoOp => (),
            MenuAction::NewGame => {
                self.game = SnakeGame::new(self.menu_difficulty());
                self.game_or_menu = GameOrMenu::InGame;
            }
        }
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
                    &format!("Your score: {}", self.game.score()),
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
                            "and enter to return to the menu. Your score: {}",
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
                            "and enter to return to the menu. Your score: {}",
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
                for (i, current_selected_option) in self.menu.all_possibilities().iter().enumerate()
                {
                    let color_rgb = if i == self.menu.selected_option() as usize {
                        selected_color
                    } else {
                        unselected_color
                    };

                    frame.draw_text(
                        current_selected_option,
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
// Test-only seams: the tests live in a separate module and cannot touch the
// private fields directly. These methods exist only in test builds.
#[cfg(test)]
impl GameWithMenu {
    /// Sets the screen directly (bypassing menu navigation).
    pub fn set_game_or_menu(&mut self, game_or_menu: GameOrMenu) {
        self.game_or_menu = game_or_menu;
    }

    /// Restores the live game to a known mid-play state, keeping its current
    /// growth-per-food and timestep.
    pub fn restore_for_test(
        &mut self,
        snake: Vec<(usize, usize)>,
        food: (usize, usize),
        direction: Direction,
        growth_pending: usize,
    ) {
        let gpf = self.game.growth_per_food();
        let ts = self.game.timestep();
        self.game
            .restore_state(snake, food, direction, growth_pending, gpf, ts);
        // Restored games start paused by design; tests tick them directly.
        self.game.change_paused();
    }

    /// Opens an empty save-name prompt (the save/load screens will do this
    /// for real).
    pub fn open_name_prompt(&mut self) {
        self.name_prompt = Some(String::new());
    }

    /// The current name-prompt buffer, if a prompt is open.
    pub fn name_prompt_buffer(&self) -> Option<&str> {
        self.name_prompt.as_deref()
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
