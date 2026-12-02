use crate::{
    Direction,
    game::{GameDifficulty, SnakeGame},
    menu::{
        CustomPreset, Difficulty, Menu, MenuAction, MenuType, SLOT_COUNT, SaveLoadKind,
        SaveLoadOrigin, SaveLoadQuestion, SaveLoadSection,
    },
    save::{MAX_NAME_LENGTH, SavedGame, Storage, StorageError},
    traits::DrawableOn,
};

/// Standard text size shared by every screen (options, labels, score,
/// questions, messages).
pub const TEXT_BASE: u8 = 35;
/// Small text size (hints and the game-over/win lines).
pub const TEXT_SMALL: u8 = 25;
/// Main-menu and pause-screen option text size (larger than the dense
/// save/load screen's base).
pub const TEXT_MENU: u8 = 50;
/// Screen-title text size (double the base).
pub const TEXT_TITLE: u8 = 65;
/// Extra vertical space between consecutive lines, added to a text size.
const TEXT_GAP_EXTRA: usize = 10;

/// An open confirmation question (Yes/No, default No).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Confirm {
    /// Main menu: quit the program.
    Quit,
    /// Pause screen: abandon the run and return to the main menu.
    ExitRun,
}

/// Highlight color of the selected entry.
const SELECTED_COLOR: (u8, u8, u8) = (255, 255, 0);
/// Color of unselected entries.
const UNSELECTED_COLOR: (u8, u8, u8) = (255, 255, 255);

/// Game-over / win banners: blue stands out against the board (the food
/// is red, the snake green/yellow) without reusing their meaning.
const BANNER_COLOR: (u8, u8, u8) = (0, 0, 255);

#[derive(Default)]
pub struct GameWithMenu {
    game: SnakeGame,
    menu: Menu,
    game_or_menu: GameOrMenu,
    /// Save/load backend attached by the frontend at startup. None until
    /// `attach_storage` is called; without it every slot reads as empty.
    storage: Option<Box<dyn Storage + Send + Sync>>,
    /// Buffer of an open save-name prompt; None when no prompt is open.
    name_prompt: Option<String>,
    /// Which naming flow an open name prompt belongs to (Save or Rename).
    naming_action: Option<SaveLoadQuestion>,
    /// Display names of the fixed slots (None = empty), refreshed when the
    /// save/load screen opens and after any mutation.
    slot_names: [Option<String>; SLOT_COUNT],
    /// Parsed state of the slot under the cursor, for the preview; None while
    /// no preview is shown.
    preview: Option<SavedGame>,
    /// Same as `preview` for the custom-preset screens (text preview).
    custom_preview: Option<CustomPreset>,
    /// The open confirmation question: None = closed, else which question
    /// and whether Yes is highlighted (No is the default answer).
    confirm: Option<(Confirm, bool)>,
    /// Set when the user confirms the quit question; the frontend polls it
    /// (via `take_quit_requested`) to close the window / exit.
    quit_requested: bool,
    /// Set by every input method and every logic step; frontends redraw
    /// only when this is taken (see `take_dirty`).
    dirty: bool,
}

impl GameWithMenu {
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

    /// The display names of the fixed slots (None = empty).
    /// The current name-prompt buffer, if a prompt is open (public so the
    /// bevy repeat guard can scope its text-repeat exemption to prompts).
    pub fn name_prompt_buffer(&self) -> Option<&str> {
        self.name_prompt.as_deref()
    }

    pub fn slot_names(&self) -> &[Option<String>] {
        &self.slot_names
    }

    /// The parsed save under the cursor, while a preview is shown.
    pub fn preview(&self) -> Option<&SavedGame> {
        self.preview.as_ref()
    }

    pub fn update(&mut self, now: web_time::Instant) {
        // Only the live game ticks; menus are purely event-driven.
        if self.game_or_menu == GameOrMenu::InGame {
            self.dirty |= self.game.update(now);
        }
    }

    /// Takes (reads and clears) the dirty flag: set by every input method
    /// and every logic step, so a canvas-based frontend can redraw only
    /// when the picture changed. Bevy redraws every frame and ignores it.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Whether the in-game pause screen (with its save/load options) is shown.
    fn on_pause_screen(&self) -> bool {
        matches!(self.game_or_menu, GameOrMenu::InGame) && self.game.is_paused()
    }

    pub fn up_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.confirm.is_some() {
                    // Cycle an open question's answer instead.
                    self.confirm_arrow();
                } else if self.on_pause_screen() {
                    // The pause screen's options, not steering.
                    self.menu.pause_select_previous();
                } else {
                    self.game.change_direction(Direction::Up);
                }
            }
            GameOrMenu::InMainMenu => {
                if !self.confirm_arrow() {
                    self.menu.select_previous_option();
                    // Keep the slot preview in sync with the cursor.
                    self.update_preview();
                }
            }
        }
    }

    pub fn left_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            // The pause screen has a single column; an open question still
            // cycles its answer.
            GameOrMenu::InGame if !self.on_pause_screen() => {
                self.game.change_direction(Direction::Left);
            }
            GameOrMenu::InGame => {
                self.confirm_arrow();
            }
            // The menu decides which screens react to left/right.
            GameOrMenu::InMainMenu => {
                if !self.confirm_arrow() {
                    self.menu.left_pressed();
                    // Keep the slot preview in sync with the cursor.
                    self.update_preview();
                }
            }
        }
    }
    pub fn down_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.confirm.is_some() {
                    // Cycle an open question's answer instead.
                    self.confirm_arrow();
                } else if self.on_pause_screen() {
                    // The pause screen's options, not steering.
                    self.menu.pause_select_next();
                } else {
                    self.game.change_direction(Direction::Down);
                }
            }
            GameOrMenu::InMainMenu => {
                if !self.confirm_arrow() {
                    self.menu.select_next_option();
                    // Keep the slot preview in sync with the cursor.
                    self.update_preview();
                }
            }
        }
    }

    pub fn right_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            // The pause screen has a single column; an open question still
            // cycles its answer.
            GameOrMenu::InGame if !self.on_pause_screen() => {
                self.game.change_direction(Direction::Right);
            }
            GameOrMenu::InGame => {
                self.confirm_arrow();
            }
            // The menu decides which screens react to left/right.
            GameOrMenu::InMainMenu => {
                if !self.confirm_arrow() {
                    self.menu.right_pressed();
                    // Keep the slot preview in sync with the cursor.
                    self.update_preview();
                }
            }
        }
    }

    /// Arrows with an open confirmation question: they cycle its answer
    /// instead of moving the cursor. Reports whether it consumed the key.
    fn confirm_arrow(&mut self) -> bool {
        if let Some((_, yes)) = &mut self.confirm {
            *yes = !*yes;
            true
        } else {
            false
        }
    }

    pub fn space_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.confirm.is_some() {
                    self.answer_confirm();
                } else if self.game.is_over() || self.game.is_won() {
                    // Space starts a new game at the selected difficulty.
                    self.game = self.start_game();
                } else {
                    // Also resumes from the pause screen (its options use Enter).
                    self.game.change_paused()
                }
            }
            GameOrMenu::InMainMenu => {
                if self.name_prompt.is_some() {
                    return; // Space is not part of naming.
                }
                if self.confirm.is_some() {
                    // Space confirms the quit question like Enter.
                    self.answer_confirm();
                } else {
                    self.handle_menu_action();
                }
            }
        }
    }

    pub fn enter_pressed(&mut self) {
        self.dirty = true;
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.confirm.is_some() {
                    self.answer_confirm();
                } else if self.game.is_over() || self.game.is_won() {
                    // Enter returns to the main menu.
                    self.game_or_menu = GameOrMenu::InMainMenu;
                } else if self.on_pause_screen() {
                    // Enter picks a pause-screen option (Save/Load game).
                    let action = self.menu.pause_enter();
                    self.apply_menu_action(action);
                } else {
                    self.game.change_paused()
                }
            }
            GameOrMenu::InMainMenu => {
                if self.name_prompt.is_some() {
                    // Enter confirms the open name prompt.
                    self.confirm_name();
                } else if self.confirm.is_some() {
                    self.answer_confirm();
                } else {
                    self.handle_menu_action();
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Save-name prompt input. The save/load screens open the prompt; until
    // one is open everything below is a no-op, so frontends can route Escape
    // and typed characters unconditionally.
    // ------------------------------------------------------------------

    /// Attaches the save/load backend once at startup.
    pub fn attach_storage(&mut self, storage: Box<dyn Storage + Send + Sync>) {
        self.storage = Some(storage);
    }

    /// Escape goes back one step toward the main menu: it first cancels an
    /// open name prompt or save/load question, then closes screens
    /// (save/load, settings, pause, game-over) until the main menu, where it
    /// opens the quit question. Always consumes the key, so frontends never
    /// quit on Escape directly — quitting happens only through the confirmed
    /// quit question (see `take_quit_requested`).
    pub fn escape_pressed(&mut self) {
        self.dirty = true;
        if self.name_prompt.take().is_some() {
            // A cancelled prompt must not leave a stale pending action behind.
            self.naming_action = None;
            // The prompt is gone again, so the preview can come back.
            self.update_preview();
            return;
        }
        if self.menu.escape_pressed() {
            // The question is gone again, so the preview can come back.
            self.update_preview();
            return;
        }
        if self.confirm.take().is_some() {
            return; // Esc closes an open confirmation question (it stays No).
        }
        match self.game_or_menu {
            GameOrMenu::InGame => {
                if self.game.is_over() || self.game.is_won() {
                    // A finished run has nothing left to lose.
                    self.game_or_menu = GameOrMenu::InMainMenu;
                } else if self.on_pause_screen() {
                    // Leaving the pause screen ends the run: ask first.
                    self.confirm = Some((Confirm::ExitRun, false));
                } else {
                    // Back from a running game is the pause screen.
                    self.game.change_paused();
                }
            }
            GameOrMenu::InMainMenu => match self.menu.menu_type() {
                MenuType::SaveLoad => {
                    let origin = self
                        .menu
                        .save_load()
                        .map_or(SaveLoadOrigin::MainMenu, |sl| sl.origin());
                    self.menu.close_save_load();
                    // Back returns to the screen the save/load screen came
                    // from (its type was restored by close_save_load).
                    self.game_or_menu = match origin {
                        SaveLoadOrigin::Pause => GameOrMenu::InGame,
                        SaveLoadOrigin::MainMenu | SaveLoadOrigin::Settings => {
                            GameOrMenu::InMainMenu
                        }
                    };
                }
                MenuType::SettingsMenu => self.menu.set_menu_type(MenuType::MainMenu),
                // On the main menu itself, Escape asks before quitting.
                MenuType::MainMenu => self.confirm = Some((Confirm::Quit, false)),
            },
        }
    }

    /// Confirms the open question: Yes executes it (quit the program / leave
    /// the run), No just closes it.
    fn answer_confirm(&mut self) {
        if let Some((kind, yes)) = self.confirm.take() {
            match kind {
                Confirm::Quit if yes => self.quit_requested = true,
                Confirm::ExitRun if yes => self.game_or_menu = GameOrMenu::InMainMenu,
                _ => (),
            }
        }
    }

    /// Takes (reads and clears) whether the user confirmed quitting. The
    /// frontends close their window / exit when this returns true.
    pub fn take_quit_requested(&mut self) -> bool {
        std::mem::take(&mut self.quit_requested)
    }

    /// Routes a typed character. With a name prompt open it types into the
    /// prompt (off-alphabet characters and the length cap are dropped, and
    /// steering is suspended while typing). Without a prompt, w/a/s/d are
    /// arrow-key aliases for steering and menu navigation — both frontends
    /// route every key through here, so this is where WASD lives. Any other
    /// character is ignored.
    pub fn input_char(&mut self, c: char) {
        self.dirty = true;
        if let Some(buffer) = &mut self.name_prompt {
            if buffer.len() < MAX_NAME_LENGTH && (c.is_ascii_alphanumeric() || c == '_') {
                buffer.push(c);
            }
            return;
        }
        match c.to_ascii_lowercase() {
            'w' => self.up_pressed(),
            's' => self.down_pressed(),
            'a' => self.left_pressed(),
            'd' => self.right_pressed(),
            _ => (),
        }
    }

    /// Removes the last character of the open save-name prompt.
    pub fn backspace_pressed(&mut self) {
        self.dirty = true;
        if let Some(buffer) = &mut self.name_prompt {
            buffer.pop();
        }
    }

    // ------------------------------------------------------------------
    // Saving. Only an active, unfinished game can be saved: from the main
    // menu there is no game in progress to persist. Loading and deleting
    // work from any screen. All I/O goes through the attached storage.
    // ------------------------------------------------------------------

    /// The fixed storage key of slot `index` (0-based).
    pub fn slot_key(index: usize) -> String {
        format!("slot{}", index + 1)
    }

    /// The fixed storage key of a custom-preset slot (0-based), parallel to
    /// the game saves' `slotN` keys.
    fn custom_slot_key(index: usize) -> String {
        format!("custom{}", index + 1)
    }

    /// The storage key of slot `index` for the screen's payload kind.
    fn slot_key_for(kind: SaveLoadKind, index: usize) -> String {
        match kind {
            SaveLoadKind::Game => Self::slot_key(index),
            SaveLoadKind::Custom => Self::custom_slot_key(index),
        }
    }

    /// The payload kind of the open save/load screen (Game when closed).
    fn screen_kind(&self) -> SaveLoadKind {
        self.menu
            .save_load()
            .map_or(SaveLoadKind::Game, |sl| sl.kind())
    }

    /// The attached save/load backend. Frontends attach one at startup and
    /// keep it until the program closes, so it is `'static`.
    fn storage_mut(&mut self) -> Result<&mut (dyn Storage + Send + Sync + 'static), StorageError> {
        self.storage
            .as_deref_mut()
            .ok_or_else(|| StorageError::Invalid("no storage attached".into()))
    }

    /// Whether a saveable game is live: playing or paused, including while
    /// parked on the save/load screen opened from the pause screen (where
    /// `game_or_menu` is InMainMenu only so that screen can be drawn).
    fn active_game(&self) -> bool {
        let on_screen = matches!(self.game_or_menu, GameOrMenu::InGame)
            || self
                .menu
                .save_load()
                .is_some_and(|sl| sl.origin() == SaveLoadOrigin::Pause);
        on_screen && !self.game.is_over() && !self.game.is_won()
    }

    /// Saves the current game under `name` (used as both display name and
    /// storage key). Fails with [`StorageError::Invalid`] when there is no
    /// active game to save. The UI flow goes through `save_selected_slot`.
    pub fn save(&mut self, name: &str) -> Result<(), StorageError> {
        if !self.active_game() {
            return Err(StorageError::Invalid("No active game to save".into()));
        }
        let saved = SavedGame::from_game(&self.game, name.to_string());
        // Never persist a state that would fail validation on load.
        saved.validate()?;
        self.storage_mut()?.save(name, saved.to_json()?.as_bytes())
    }

    /// Saves the current game into the slot confirmed on the save/load
    /// screen: fixed key `slotN`, user-chosen display name in the payload.
    fn save_selected_slot(&mut self, display_name: &str) -> Result<(), StorageError> {
        let Some(slot) = self.selected_slot() else {
            return Err(StorageError::Invalid("No slot selected".into()));
        };
        if !self.active_game() {
            return Err(StorageError::Invalid("No active game to save".into()));
        }
        let saved = SavedGame::from_game(&self.game, display_name.to_string());
        // Never persist a state that would fail validation on load.
        saved.validate()?;
        // No other slot may hold this name or an identical game state.
        self.other_slot_conflict(slot as usize, &saved)?;
        self.storage_mut()?
            .save(&Self::slot_key(slot as usize), saved.to_json()?.as_bytes())
    }

    /// Rejects a write that would duplicate another slot's name (case-
    /// sensitive) or game state. The target slot is exempt: overwriting the
    /// slot being written to is allowed.
    fn other_slot_conflict(
        &mut self,
        target: usize,
        saved: &SavedGame,
    ) -> Result<(), StorageError> {
        if self.slot_name_reserved(SaveLoadKind::Game, target, &saved.name)? {
            return Err(Self::name_conflict_err(
                SaveLoadKind::Game,
                target,
                &saved.name,
            ));
        }
        let storage = self.storage_mut()?;
        for i in 0..SLOT_COUNT {
            if i == target {
                continue;
            }
            let Ok(bytes) = storage.load(&Self::slot_key(i)) else {
                continue;
            };
            let Ok(other) = SavedGame::from_json(&String::from_utf8_lossy(&bytes)) else {
                continue;
            };
            if other.validate().is_err() {
                continue; // Unreadable or invalid slots cannot conflict.
            }
            if Self::same_state(&other, saved) {
                return Err(StorageError::Invalid(format!(
                    "slot {} already holds this exact game state",
                    i + 1
                )));
            }
        }
        Ok(())
    }

    /// Whether any slot other than `target` already holds a valid payload
    /// named `name` (case-sensitive). Shared by game saves and custom
    /// presets, which differ only in payload type and slot keys.
    fn slot_name_reserved(
        &mut self,
        kind: SaveLoadKind,
        target: usize,
        name: &str,
    ) -> Result<bool, StorageError> {
        let storage = self.storage_mut()?;
        for i in 0..SLOT_COUNT {
            if i == target {
                continue;
            }
            let Ok(bytes) = storage.load(&Self::slot_key_for(kind, i)) else {
                continue;
            };
            let held_name = match kind {
                SaveLoadKind::Game => SavedGame::from_json(&String::from_utf8_lossy(&bytes))
                    .ok()
                    .filter(|saved| saved.validate().is_ok())
                    .map(|saved| saved.name),
                SaveLoadKind::Custom => CustomPreset::from_json(&String::from_utf8_lossy(&bytes))
                    .ok()
                    .filter(|preset| preset.validate().is_ok())
                    .map(|preset| preset.name),
            };
            if held_name.as_deref() == Some(name) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The error for a name another slot already uses (wording differs
    /// between game saves and custom presets).
    fn name_conflict_err(kind: SaveLoadKind, slot: usize, name: &str) -> StorageError {
        let what = match kind {
            SaveLoadKind::Game => "save",
            SaveLoadKind::Custom => "preset",
        };
        StorageError::Invalid(format!(
            "slot {} already has a {} named {}",
            slot + 1,
            what,
            name
        ))
    }

    /// Whether two saves describe the same board position. The display name is
    /// excluded on purpose: identical states must not exist under different
    /// names either.
    fn same_state(a: &SavedGame, b: &SavedGame) -> bool {
        a.difficulty == b.difficulty
            && a.width == b.width
            && a.height == b.height
            && a.snake == b.snake
            && a.food == b.food
            && a.direction == b.direction
            && a.growth_pending == b.growth_pending
            && a.growth_per_food == b.growth_per_food
            && a.timestep_ms == b.timestep_ms
    }

    /// Loads the save called `name` and resumes it as an active game (paused).
    pub fn load(&mut self, name: &str) -> Result<(), StorageError> {
        // Reject names no backend can store, so every backend errors alike.
        if name.is_empty() || name == "<Empty>" {
            return Err(StorageError::Invalid(format!("invalid save name {name:?}")));
        }
        let bytes = self.storage_mut()?.load(name)?;
        let saved = SavedGame::from_json(&String::from_utf8_lossy(&bytes))?;
        // Reject impossible states before touching the live game.
        saved.validate()?;
        // A custom save carries its own board size and speed.
        self.game = match saved.difficulty {
            GameDifficulty::Custom => SnakeGame::custom(
                saved.width,
                saved.height,
                saved.growth_per_food,
                web_time::Duration::from_millis(saved.timestep_ms.into()),
            )
            .ok_or_else(|| StorageError::Invalid("invalid custom board".into()))?,
            difficulty => SnakeGame::new(difficulty),
        };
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
    pub fn delete_save(&mut self, name: &str) -> Result<(), StorageError> {
        self.storage_mut()?.delete(name)
    }

    // ------------------------------------------------------------------
    // Custom presets: named custom-difficulty settings in `customN` slots,
    // driven by the same save/load screens as game saves.
    // ------------------------------------------------------------------

    /// Saves the settings' current custom values as a named preset into the
    /// slot selected on the save/load screen (fixed key `customN`).
    fn save_custom_preset(&mut self, display_name: &str) -> Result<(), StorageError> {
        let Some(slot) = self.selected_slot() else {
            return Err(StorageError::Invalid("No slot selected".into()));
        };
        let preset = CustomPreset {
            name: display_name.to_string(),
            settings: self.menu.settings().custom(),
        };
        // Never persist a state that would fail validation on load.
        preset.validate()?;
        // No other slot may already use this name (case-sensitive).
        if self.slot_name_reserved(SaveLoadKind::Custom, slot as usize, display_name)? {
            return Err(Self::name_conflict_err(
                SaveLoadKind::Custom,
                slot as usize,
                display_name,
            ));
        }
        let key = Self::custom_slot_key(slot as usize);
        self.storage_mut()?.save(&key, preset.to_json()?.as_bytes())
    }

    /// Loads the preset under `key` into the settings' custom values (the
    /// live game is untouched).
    fn load_custom_preset(&mut self, key: &str) -> Result<(), StorageError> {
        let bytes = self.storage_mut()?.load(key)?;
        let preset = CustomPreset::from_json(&String::from_utf8_lossy(&bytes))?;
        // Reject impossible values before touching the settings.
        preset.validate()?;
        self.menu.set_custom(preset.settings);
        Ok(())
    }

    /// Renames the selected slot's preset: load it, set the new name in the
    /// payload and write it back under the same key.
    fn rename_custom_preset(&mut self, new_name: &str) -> Result<(), StorageError> {
        let Some(slot) = self.selected_slot() else {
            return Err(StorageError::Invalid("no slot selected".into()));
        };
        let key = Self::custom_slot_key(slot as usize);
        // No other slot may already use this name (case-sensitive).
        if self.slot_name_reserved(SaveLoadKind::Custom, slot as usize, new_name)? {
            return Err(Self::name_conflict_err(
                SaveLoadKind::Custom,
                slot as usize,
                new_name,
            ));
        }
        // One mutable borrow of the storage for the whole read-modify-write.
        let storage = self.storage_mut()?;
        let bytes = storage.load(&key)?;
        let mut preset = CustomPreset::from_json(&String::from_utf8_lossy(&bytes))?;
        preset.name = new_name.to_string();
        // The renamed payload must still be a valid preset.
        preset.validate()?;
        storage.save(&key, preset.to_json()?.as_bytes())
    }

    // ------------------------------------------------------------------
    // Save/load screens: slot bookkeeping, naming and preview.
    // ------------------------------------------------------------------

    /// The slot confirmed with Enter on the open save/load screen, if any.
    fn selected_slot(&self) -> Option<u8> {
        self.menu.save_load().and_then(|sl| sl.selected_slot())
    }

    /// Re-reads the fixed slots and updates their display names plus the
    /// menu's filled flags. A slot counts as empty when missing, unreadable
    /// or invalid.
    fn refresh_slots(&mut self) {
        let kind = self.screen_kind();
        let mut names: [Option<String>; SLOT_COUNT] = [const { None }; SLOT_COUNT];
        if let Some(storage) = self.storage.as_deref_mut() {
            for (i, name_slot) in names.iter_mut().enumerate() {
                let key = Self::slot_key_for(kind, i);
                *name_slot = match storage.load(&key) {
                    Ok(bytes) => match kind {
                        SaveLoadKind::Game => {
                            SavedGame::from_json(&String::from_utf8_lossy(&bytes))
                                .ok()
                                .filter(|saved| saved.validate().is_ok())
                                .map(|saved| saved.name)
                        }
                        SaveLoadKind::Custom => {
                            CustomPreset::from_json(&String::from_utf8_lossy(&bytes))
                                .ok()
                                .filter(|preset| preset.validate().is_ok())
                                .map(|preset| preset.name)
                        }
                    },
                    Err(_) => None,
                };
            }
        }
        // Compute the filled flags before moving `names` into the struct.
        let filled = [names[0].is_some(), names[1].is_some(), names[2].is_some()];
        self.slot_names = names;
        // The menu only needs the filled flags while its screen is open.
        self.menu.set_slots_filled(filled);
    }

    /// Hides both preview caches (game saves and custom presets).
    fn clear_previews(&mut self) {
        self.preview = None;
        self.custom_preview = None;
    }

    /// Refreshes the preview cache: in the slots column it shows the slot
    /// under the cursor; once the cursor moves to the actions it keeps
    /// showing the Enter-selected slot. Nothing is shown while a name prompt
    /// or a confirmation question (Save/Load/Rename/Delete) is displayed, or
    /// for empty/invalid slots.
    fn update_preview(&mut self) {
        let Some(sl) = self.menu.save_load() else {
            self.clear_previews();
            return;
        };
        // The name prompt takes over the screen, so no preview while typing.
        if self.name_prompt.is_some() {
            self.clear_previews();
            return;
        }
        // No preview while a confirmation question is open.
        if sl.question().is_some() {
            self.clear_previews();
            return;
        }
        let Some(slot) = (if sl.section() != SaveLoadSection::Slots {
            sl.selected_slot()
        } else {
            Some(sl.cursor())
        }) else {
            self.clear_previews();
            return;
        };
        if slot as usize >= SLOT_COUNT || self.slot_names[slot as usize].is_none() {
            self.clear_previews();
            return;
        }
        // Read the kind before borrowing the storage mutably.
        let kind = self.screen_kind();
        let Some(storage) = self.storage.as_deref_mut() else {
            self.preview = None;
            self.custom_preview = None;
            return;
        };
        let key = Self::slot_key_for(kind, slot as usize);
        match storage.load(&key) {
            Ok(bytes) => match kind {
                SaveLoadKind::Game => {
                    self.preview = SavedGame::from_json(&String::from_utf8_lossy(&bytes))
                        .ok()
                        .filter(|saved| saved.validate().is_ok());
                    self.custom_preview = None;
                }
                SaveLoadKind::Custom => {
                    self.custom_preview = CustomPreset::from_json(&String::from_utf8_lossy(&bytes))
                        .ok()
                        .filter(|preset| preset.validate().is_ok());
                    self.preview = None;
                }
            },
            Err(_) => {
                self.preview = None;
                self.custom_preview = None;
            }
        };
    }

    /// Confirms the open name prompt with Enter: performs the pending Save or
    /// Rename. An invalid name (rejected by [`SavedGame::validate`]) keeps the
    /// prompt open with an error message so it can be corrected.
    fn confirm_name(&mut self) {
        let Some(name) = self.name_prompt.take() else {
            return;
        };
        let Some(action) = self.naming_action.take() else {
            // No pending action (prompt opened by a test seam): just close it.
            return;
        };
        let result = match (self.screen_kind(), action) {
            (SaveLoadKind::Game, SaveLoadQuestion::Save) => self.save_selected_slot(&name),
            (SaveLoadKind::Game, SaveLoadQuestion::Rename) => self.rename_selected_slot(&name),
            (SaveLoadKind::Custom, SaveLoadQuestion::Save) => self.save_custom_preset(&name),
            (SaveLoadKind::Custom, SaveLoadQuestion::Rename) => self.rename_custom_preset(&name),
            // Load/Delete never open a name prompt.
            _ => Ok(()),
        };
        match result {
            Ok(()) => {
                self.refresh_slots();
                self.menu.set_message(None);
            }
            Err(e) => {
                self.menu.set_message(Some(e.to_string()));
                // Keep the buffer open so the name can be corrected — and
                // restore the pending action with it, so the corrected name
                // is performed (not silently dropped) on the next Enter.
                self.name_prompt = Some(name);
                self.naming_action = Some(action);
            }
        }
        self.update_preview();
    }

    /// Renames the selected slot's save: load it, set the new name in the
    /// payload and write it back under the same key.
    fn rename_selected_slot(&mut self, new_name: &str) -> Result<(), StorageError> {
        let Some(slot) = self.selected_slot() else {
            return Err(StorageError::Invalid("no slot selected".into()));
        };
        let key = Self::slot_key(slot as usize);
        // No other slot may already use this name (case-sensitive). Identical
        // states cannot sit in two slots because saving rejects them.
        if self.slot_name_reserved(SaveLoadKind::Game, slot as usize, new_name)? {
            return Err(Self::name_conflict_err(
                SaveLoadKind::Game,
                slot as usize,
                new_name,
            ));
        }
        // One mutable borrow of the storage for the whole read-modify-write.
        let storage = self.storage_mut()?;
        let bytes = storage.load(&key)?;
        let mut saved = SavedGame::from_json(&String::from_utf8_lossy(&bytes))?;
        saved.name = new_name.to_string();
        // The renamed payload must still describe a valid save.
        saved.validate()?;
        storage.save(&key, saved.to_json()?.as_bytes())
    }

    /// The confirmation question text for the open screen state.
    fn question_text(&self, question: SaveLoadQuestion) -> String {
        let Some(slot) = self.selected_slot() else {
            return String::new();
        };
        let name = self.slot_names[slot as usize]
            .clone()
            .unwrap_or_else(|| "<Empty>".to_string());
        match question {
            SaveLoadQuestion::Save => format!(
                "Are you sure you want to save slot {}? If so enter a name (Max 11 characters).",
                slot + 1
            ),
            SaveLoadQuestion::Load => {
                format!("Are you sure you want to load save with name {name}?")
            }
            SaveLoadQuestion::Rename => format!(
                "Are you sure you want to change the name of the save {name}? If so enter a new name (Max 11 characters)."
            ),
            SaveLoadQuestion::Delete => {
                format!("Are you sure you want to delete save with name {name}?")
            }
        }
    }

    fn handle_menu_action(&mut self) {
        let action = self.menu.enter_or_space_pressed();
        self.apply_menu_action(action);
    }

    fn apply_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::NoOp => (),
            MenuAction::NewGame => {
                self.game = self.start_game();
                self.game_or_menu = GameOrMenu::InGame;
            }
            MenuAction::OpenSaveLoad(mode, kind, origin) => {
                // From the pause screen we park in InMainMenu so the save/load
                // screen is drawn; CloseSaveLoad restores the paused game.
                self.game_or_menu = GameOrMenu::InMainMenu;
                self.menu.open_save_load(mode, kind, origin);
                self.refresh_slots();
            }
            MenuAction::StartNaming(kind) => {
                // Rename pre-fills the current name; Save starts empty.
                let prefilled = if kind == SaveLoadQuestion::Rename {
                    self.selected_slot()
                        .and_then(|slot| self.slot_names[slot as usize].clone())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                self.name_prompt = Some(prefilled);
                self.naming_action = Some(kind);
            }
            MenuAction::DoLoad => match self.selected_slot() {
                None => self.menu.set_message(Some("Select a slot first".into())),
                Some(slot) => {
                    let key = Self::slot_key_for(self.screen_kind(), slot as usize);
                    let result = match self.screen_kind() {
                        // load() already switched to the (paused) game.
                        SaveLoadKind::Game => self.load(&key),
                        // A preset only changes the settings' custom values.
                        SaveLoadKind::Custom => self.load_custom_preset(&key),
                    };
                    match result {
                        Ok(()) => self.menu.close_save_load(),
                        Err(e) => self.menu.set_message(Some(e.to_string())),
                    }
                }
            },
            MenuAction::DoDelete => match self.selected_slot() {
                None => self.menu.set_message(Some("Select a slot first".into())),
                Some(slot) => {
                    let key = Self::slot_key_for(self.screen_kind(), slot as usize);
                    match self.delete_save(&key) {
                        Ok(()) => {
                            self.refresh_slots();
                            self.menu.set_message(None);
                        }
                        Err(e) => self.menu.set_message(Some(e.to_string())),
                    }
                }
            },
            MenuAction::CloseSaveLoad => {
                let origin = self
                    .menu
                    .save_load()
                    .map_or(SaveLoadOrigin::MainMenu, |sl| sl.origin());
                self.menu.close_save_load();
                // Back returns to the origin: the paused game, the settings
                // screen or the main menu (close_save_load restored the
                // menu type).
                self.game_or_menu = match origin {
                    SaveLoadOrigin::Pause => GameOrMenu::InGame,
                    SaveLoadOrigin::MainMenu | SaveLoadOrigin::Settings => GameOrMenu::InMainMenu,
                };
            }
        }
        // Keep the preview in sync with whatever the action changed: a
        // question opening or closing, a slot's contents, or leaving the screen.
        self.update_preview();
    }

    /// Starts a game at the settings' difficulty. A custom difficulty uses
    /// the user-set size, speed and growth; the menu clamps those values,
    /// so an invalid combination falls back to a default game.
    fn start_game(&self) -> SnakeGame {
        let settings = self.menu.settings();
        match settings.difficulty() {
            Difficulty::Custom => {
                let custom = settings.custom();
                SnakeGame::custom(
                    custom.width(),
                    custom.height(),
                    custom.growth_per_food(),
                    web_time::Duration::from_millis(custom.timestep_ms() as u64),
                )
                .unwrap_or_default()
            }
            Difficulty::VeryEasy => SnakeGame::new(GameDifficulty::VeryEasy),
            Difficulty::Easy => SnakeGame::new(GameDifficulty::Easy),
            Difficulty::Normal => SnakeGame::new(GameDifficulty::Normal),
            Difficulty::Hard => SnakeGame::new(GameDifficulty::Hard),
            Difficulty::Extreme => SnakeGame::new(GameDifficulty::Extreme),
            Difficulty::Insane => SnakeGame::new(GameDifficulty::Insane),
            Difficulty::ExtremelyEasy => SnakeGame::new(GameDifficulty::ExtremelyEasy),
            Difficulty::Simple => SnakeGame::new(GameDifficulty::Simple),
        }
    }

    pub fn draw<T: DrawableOn>(&self, frame: &mut T) {
        let game_width = self.game.width();
        let game_height = self.game.height();

        // One shared gap for consecutive option lines (main menu, pause).
        let gap = TEXT_MENU as usize + TEXT_GAP_EXTRA;
        let small_gap = TEXT_SMALL as usize + TEXT_GAP_EXTRA;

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

                if self.on_pause_screen() {
                    // Pause screen: save/load options centered, resume hint below.
                    // saturating_sub: a frame smaller than one text line must not
                    // panic on underflow (iced passes the real window size).
                    let options = self.menu.pause_options();
                    let span = (options.len() - 1) * gap;
                    for (i, option) in options.iter().enumerate() {
                        let color_rgb = if i == self.menu.pause_selected() as usize {
                            SELECTED_COLOR
                        } else {
                            UNSELECTED_COLOR
                        };
                        frame.draw_text(
                            option,
                            color_rgb,
                            frame.width() / 2,
                            (frame.height() / 2).saturating_sub(span / 2) + i * gap,
                            TEXT_MENU as f32,
                        );
                    }
                    // The exit-run question replaces the resume hint while
                    // open; its answers sit one gap below.
                    if let Some((Confirm::ExitRun, answer_yes)) = self.confirm {
                        let qy = frame.height() / 2 + span / 2 + gap;
                        frame.draw_text(
                            "Are you sure you want to exit this snake run?",
                            UNSELECTED_COLOR,
                            frame.width() / 2,
                            qy,
                            TEXT_BASE as f32,
                        );
                        draw_answers(frame, answer_yes, frame.width() / 2, qy + gap);
                    } else {
                        frame.draw_text(
                            "Press space to resume",
                            UNSELECTED_COLOR,
                            frame.width() / 2,
                            frame.height() / 2 + span / 2 + gap,
                            TEXT_SMALL as f32,
                        );
                    }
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
                    TEXT_BASE as usize,
                    TEXT_BASE as f32,
                );

                if self.game.is_over() {
                    // A big banner (the board would otherwise overshadow the
                    // end-of-game message) with the instructions below; the
                    // score is already in the HUD.
                    frame.draw_text(
                        "Game Over",
                        BANNER_COLOR,
                        frame.width() / 2,
                        (frame.height() / 2).saturating_sub(small_gap),
                        TEXT_TITLE as f32,
                    );
                    frame.draw_text(
                        "Press space to start a new game, enter to return to the menu",
                        BANNER_COLOR,
                        frame.width() / 2,
                        frame.height() / 2 + small_gap / 2,
                        TEXT_SMALL as f32,
                    );
                } else if self.game.is_won() {
                    // Same layout as the game-over banner, in green.
                    frame.draw_text(
                        "You win!",
                        BANNER_COLOR,
                        frame.width() / 2,
                        (frame.height() / 2).saturating_sub(small_gap),
                        TEXT_TITLE as f32,
                    );
                    frame.draw_text(
                        "Press space to start a new game, enter to return to the menu",
                        BANNER_COLOR,
                        frame.width() / 2,
                        frame.height() / 2 + small_gap / 2,
                        TEXT_SMALL as f32,
                    );
                }
            }
            GameOrMenu::InMainMenu => {
                if self.menu.menu_type() == MenuType::SaveLoad {
                    self.draw_save_load_screen(frame);
                    return;
                }

                let options = self.menu.all_possibilities();
                // Center the option list vertically on the frame: the first
                // option starts half a span above center so the whole list is
                // balanced around it instead of hanging below. saturating_sub:
                // a frame smaller than one text line must not panic.
                let span = (options.len() - 1) * gap;
                for (i, option) in options.iter().enumerate() {
                    let color_rgb = if i == self.menu.selected_option() as usize {
                        SELECTED_COLOR
                    } else {
                        UNSELECTED_COLOR
                    };

                    frame.draw_text(
                        option,
                        color_rgb,
                        frame.width() / 2,
                        (frame.height() / 2).saturating_sub(span / 2) + i * gap,
                        TEXT_MENU as f32,
                    );
                }

                // The quit question sits below the options (default answer No).
                if let Some((Confirm::Quit, answer_yes)) = self.confirm {
                    let qy = frame.height() / 2 + span / 2 + gap;
                    frame.draw_text(
                        "Are you sure you want to quit?",
                        UNSELECTED_COLOR,
                        frame.width() / 2,
                        qy,
                        TEXT_BASE as f32,
                    );
                    draw_answers(frame, answer_yes, frame.width() / 2, qy + gap);
                }
            }
        }
    }

    /// Draws the save/load screen: title, slot column (left), action column
    /// (right), Back at bottom center, and — while the cursor sits on a filled
    /// slot — a scaled preview of that save between the two columns.
    fn draw_save_load_screen<T: DrawableOn>(&self, frame: &mut T) {
        let Some(sl) = self.menu.save_load() else {
            return;
        };

        let text_size: u8 = TEXT_BASE;
        let gap = (text_size + 10) as usize;
        let w = frame.width();
        let h = frame.height();

        // Title at double the screen's base size (both frontends already render
        // menu text bold, so only the size carries the emphasis).
        frame.draw_text(
            sl.mode().title(sl.kind()),
            UNSELECTED_COLOR,
            w / 2,
            text_size as usize + 5,
            TEXT_TITLE as f32,
        );

        // Slot column: left quarter, vertically centered (saturating_sub: a
        // frame smaller than one text line must not panic).
        let span = (SLOT_COUNT - 1) * gap;
        for i in 0..SLOT_COUNT {
            let label = self.slot_names[i]
                .clone()
                .unwrap_or_else(|| "<Empty>".to_string());
            // The cursor row and the Enter-selected slot both stay highlighted.
            let highlighted = (sl.section() == SaveLoadSection::Slots && sl.cursor() == i as u8)
                || sl.selected_slot() == Some(i as u8);
            frame.draw_text(
                &label,
                if highlighted {
                    SELECTED_COLOR
                } else {
                    UNSELECTED_COLOR
                },
                w / 4,
                (h / 2).saturating_sub(span / 2) + i * gap,
                text_size as f32,
            );
        }

        // Action column: right quarter, vertically centered (Back is separate).
        let actions = [sl.mode().primary_action(sl.kind()), "Rename", "Delete"];
        for (i, action) in actions.iter().enumerate() {
            let highlighted = sl.section() == SaveLoadSection::Actions && sl.cursor() == i as u8;
            frame.draw_text(
                action,
                if highlighted {
                    SELECTED_COLOR
                } else {
                    UNSELECTED_COLOR
                },
                3 * w / 4,
                (h / 2).saturating_sub(span / 2) + i * gap,
                text_size as f32,
            );
        }

        // Back: bottom center (the actions column's last entry, index 3).
        let back_highlighted = sl.section() == SaveLoadSection::Actions && sl.cursor() == 3;
        frame.draw_text(
            "Back",
            if back_highlighted {
                SELECTED_COLOR
            } else {
                UNSELECTED_COLOR
            },
            w / 2,
            h.saturating_sub(text_size as usize),
            text_size as f32,
        );

        // Preview of the selected slot, between the two columns. Hidden while
        // a confirmation question or a name prompt is displayed. Game saves
        // show a scaled board; presets show their values as text.
        if self.name_prompt.is_none() {
            match sl.kind() {
                SaveLoadKind::Game => {
                    if let Some(saved) = &self.preview {
                        Self::draw_preview(
                            frame,
                            saved,
                            (w / 2 - w / 8, h / 2 - h / 4),
                            (w / 4, h / 2),
                        );
                        frame.draw_text(
                            &format!("{:?}", saved.difficulty),
                            UNSELECTED_COLOR,
                            w / 2,
                            (h / 2 - h / 4).saturating_sub(text_size as usize),
                            text_size as f32,
                        );
                    }
                }
                SaveLoadKind::Custom => {
                    if let Some(preset) = &self.custom_preview {
                        let c = preset.settings;
                        frame.draw_text(
                            "Custom",
                            UNSELECTED_COLOR,
                            w / 2,
                            (h / 2 - h / 4).saturating_sub(text_size as usize),
                            text_size as f32,
                        );
                        let lines = [
                            format!("Width: {}", c.width()),
                            format!("Height: {}", c.height()),
                            format!("Speed: {} ms", c.timestep_ms()),
                            format!("Growth: {}", c.growth_per_food()),
                        ];
                        for (i, line) in lines.iter().enumerate() {
                            frame.draw_text(
                                line,
                                UNSELECTED_COLOR,
                                w / 2,
                                h / 2 - h / 4 + i * gap,
                                text_size as f32,
                            );
                        }
                    }
                }
            }
        }

        // The question (or name prompt) sits below the slot/action columns,
        // which end at h/2 + span/2, so it never overlaps them; the answers
        // or hint line go one gap further down.
        let qy = h / 2 + span / 2 + gap;
        let ay = qy + gap;

        // Open name prompt: replaces the question area while typing. The
        // trailing underscore is a text cursor so typed letters are visible.
        if let Some(buffer) = &self.name_prompt {
            frame.draw_text(
                &format!("Name: {}_", buffer),
                SELECTED_COLOR,
                w / 2,
                qy,
                text_size as f32,
            );
            frame.draw_text(
                "Enter confirms the name, Esc cancels",
                UNSELECTED_COLOR,
                w / 2,
                ay,
                TEXT_SMALL as f32,
            );
        } else if let Some(question) = sl.question() {
            frame.draw_text(
                &self.question_text(question),
                UNSELECTED_COLOR,
                w / 2,
                qy,
                text_size as f32,
            );
            draw_answers(frame, sl.answer_yes(), w / 2, ay);
        }

        // Transient error/guard line above Back.
        if let Some(message) = sl.message() {
            frame.draw_text(
                message,
                (255, 0, 0),
                w / 2,
                h.saturating_sub(text_size as usize * 3),
                text_size as f32,
            );
        }
    }

    /// Draws a saved state scaled into `box_size` at `top_left`: the snake and
    /// food on a grid with one line around every cell, so each square is clearly
    /// distinguishable.
    fn draw_preview<T: DrawableOn>(
        frame: &mut T,
        saved: &SavedGame,
        top_left: (usize, usize),
        box_size: (usize, usize),
    ) {
        let (bw, bh) = (saved.width, saved.height);
        if bw == 0 || bh == 0 {
            return;
        }
        // Largest square cell that fits the whole board in the box.
        let cell = (box_size.0 / bw).min(box_size.1 / bh).max(1);
        let grid_w = cell * bw;
        let grid_h = cell * bh;
        // Center the grid inside the box (boards may not be square).
        let ox = top_left.0 + (box_size.0 - grid_w) / 2;
        let oy = top_left.1 + (box_size.1 - grid_h) / 2;

        // One thin line past each row and column outlines every cell.
        for x in 0..=bw {
            frame.fill_rectangle((1, grid_h), (128, 128, 128), (ox + x * cell, oy));
        }
        for y in 0..=bh {
            frame.fill_rectangle((grid_w, 1), (128, 128, 128), (ox, oy + y * cell));
        }

        // Snake body and food on top of the grid, inset so their outline shows.
        let inset = cell.saturating_sub(2).max(1);
        for &(x, y) in &saved.snake {
            frame.fill_rectangle(
                (inset, inset),
                (0, 255, 0),
                (ox + x * cell + 1, oy + y * cell + 1),
            );
        }
        let (fx, fy) = saved.food;
        frame.fill_rectangle(
            (inset, inset),
            (255, 0, 0),
            (ox + fx * cell + 1, oy + fy * cell + 1),
        );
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

    /// Replaces the live game (test seam), e.g. with a custom-difficulty one.
    pub fn set_game(&mut self, game: SnakeGame) {
        self.game = game;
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

    /// Whether the quit question is open.
    pub fn confirm_open(&self) -> bool {
        self.confirm.is_some()
    }

    /// Raw bytes stored under `name` in the attached backend (test seam).
    pub fn stored_bytes(&mut self, name: &str) -> Option<Vec<u8>> {
        self.storage.as_deref_mut().and_then(|s| s.load(name).ok())
    }
}

/// Draws the No/Yes answer pair of an open confirmation question (centered
/// on `x`, 60 px apart).
fn draw_answers<T: DrawableOn>(frame: &mut T, answer_yes: bool, x: usize, y: usize) {
    frame.draw_text(
        "No",
        if !answer_yes {
            SELECTED_COLOR
        } else {
            UNSELECTED_COLOR
        },
        x.saturating_sub(60),
        y,
        TEXT_BASE as f32,
    );
    frame.draw_text(
        "Yes",
        if answer_yes {
            SELECTED_COLOR
        } else {
            UNSELECTED_COLOR
        },
        x + 60,
        y,
        TEXT_BASE as f32,
    );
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
