use serde::{Deserialize, Serialize};
use strum::{EnumCount, EnumIter, FromRepr, IntoEnumIterator};

use crate::{save::StorageError, snakelogic::SnakeLogic};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum MenuType {
    #[default]
    MainMenu,
    SettingsMenu,
    /// The save/load screen; its state lives in [`Menu::save_load`].
    SaveLoad,
}

/// Which save/load screen is open.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SaveLoadMode {
    #[default]
    Save,
    Load,
}

/// What a save/load screen works on: game states (`slotN` keys) or custom
/// difficulty presets (`customN` keys).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SaveLoadKind {
    #[default]
    Game,
    Custom,
}

impl SaveLoadMode {
    /// The screen's title (also the main menu / pause option label).
    pub fn title(&self, kind: SaveLoadKind) -> &'static str {
        match (self, kind) {
            (SaveLoadMode::Save, SaveLoadKind::Game) => "Save game",
            (SaveLoadMode::Load, SaveLoadKind::Game) => "Load game",
            (SaveLoadMode::Save, SaveLoadKind::Custom) => "Save custom",
            (SaveLoadMode::Load, SaveLoadKind::Custom) => "Load custom",
        }
    }

    /// Label of the first entry in the actions column (the same for both
    /// kinds: presets are saved and loaded like game states).
    pub fn primary_action(&self, _kind: SaveLoadKind) -> &'static str {
        match self {
            SaveLoadMode::Save => "Save",
            SaveLoadMode::Load => "Load",
        }
    }
}

/// Where a save/load screen was opened from; where its Back returns to.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SaveLoadOrigin {
    #[default]
    MainMenu,
    Pause,
    /// The settings menu (custom preset screens).
    Settings,
}

/// Which column of the save/load screen holds the cursor.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SaveLoadSection {
    #[default]
    Slots,
    Actions,
}

/// A confirmation question open on the save/load screen (default answer No).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SaveLoadQuestion {
    Save,
    Load,
    Rename,
    Delete,
}

/// Number of fixed save slots.
pub const SLOT_COUNT: usize = 3;
/// The actions column holds the three actions plus Back as its last entry.
const ACTION_COUNT: usize = 4;

#[derive(Debug, Clone)]
pub struct SaveLoad {
    mode: SaveLoadMode,
    /// What the screen's slots hold (game states or custom presets).
    kind: SaveLoadKind,
    origin: SaveLoadOrigin,
    section: SaveLoadSection,
    /// Cursor index within the current section (slots: 0..3, actions: 0..4).
    cursor: u8,
    /// The slot confirmed with Enter; keeps its highlight even after the
    /// cursor moves to the actions column.
    selected_slot: Option<u8>,
    /// Which slots currently hold a save (refreshed by GameWithMenu).
    slots_filled: [bool; SLOT_COUNT],
    question: Option<SaveLoadQuestion>,
    /// The highlighted answer of an open question; false = No (default).
    answer_yes: bool,
    /// Transient error/guard text shown on the screen.
    message: Option<String>,
}

impl SaveLoad {
    fn new(mode: SaveLoadMode, kind: SaveLoadKind, origin: SaveLoadOrigin) -> Self {
        Self {
            mode,
            kind,
            origin,
            section: SaveLoadSection::Slots,
            cursor: 0,
            selected_slot: None,
            slots_filled: [false; SLOT_COUNT],
            question: None,
            answer_yes: false,
            message: None,
        }
    }

    pub fn mode(&self) -> SaveLoadMode {
        self.mode
    }

    pub fn origin(&self) -> SaveLoadOrigin {
        self.origin
    }

    /// What the screen's slots hold.
    pub fn kind(&self) -> SaveLoadKind {
        self.kind
    }

    pub fn section(&self) -> SaveLoadSection {
        self.section
    }

    pub fn cursor(&self) -> u8 {
        self.cursor
    }

    pub fn selected_slot(&self) -> Option<u8> {
        self.selected_slot
    }

    pub fn slots_filled(&self) -> [bool; SLOT_COUNT] {
        self.slots_filled
    }

    pub fn question(&self) -> Option<SaveLoadQuestion> {
        self.question
    }

    /// Whether the open question currently highlights Yes (false = No).
    pub fn answer_yes(&self) -> bool {
        self.answer_yes
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Sets or clears the transient message line.
    pub fn set_message(&mut self, message: Option<String>) {
        self.message = message;
    }

    /// Updates which slots hold a save (GameWithMenu refreshes after I/O).
    pub fn set_slots_filled(&mut self, filled: [bool; SLOT_COUNT]) {
        self.slots_filled = filled;
    }

    /// Up/down: toggles the open question's answer, else cycles the cursor
    /// within the current section.
    fn vertical(&mut self, next: bool) {
        if self.question.is_some() {
            // Two answers cycle in both directions.
            self.answer_yes = !self.answer_yes;
            return;
        }
        let count = match self.section {
            SaveLoadSection::Slots => SLOT_COUNT,
            SaveLoadSection::Actions => ACTION_COUNT,
        };
        let cursor = self.cursor as usize;
        self.cursor = if next {
            (cursor + 1) % count
        } else {
            (cursor + count - 1) % count
        } as u8;
    }

    /// Left/right switches columns, clamping the cursor where it no longer fits.
    fn horizontal(&mut self, to_actions: bool) {
        if self.question.is_some() {
            // While a question is open every arrow cycles the No/Yes answer.
            self.answer_yes = !self.answer_yes;
            return;
        }
        let target = if to_actions {
            SaveLoadSection::Actions
        } else {
            SaveLoadSection::Slots
        };
        if target == self.section {
            return;
        }
        // The slots column has one fewer entry than the actions column.
        self.cursor = (self.cursor as usize).min(SLOT_COUNT - 1) as u8;
        self.section = target;
    }

    /// Enter: selects a slot, opens a confirmation question, or returns Back.
    fn enter(&mut self) -> MenuAction {
        if let Some(question) = self.question.take() {
            // No (the default answer) just closes the question.
            if !self.answer_yes {
                return MenuAction::NoOp;
            }
            match question {
                SaveLoadQuestion::Save | SaveLoadQuestion::Rename => {
                    // The name input opens with the pointer back on the slot.
                    self.return_to_selected_slot();
                    MenuAction::StartNaming(question)
                }
                SaveLoadQuestion::Load => MenuAction::DoLoad,
                SaveLoadQuestion::Delete => MenuAction::DoDelete,
            }
        } else if self.section == SaveLoadSection::Slots {
            // An empty slot cannot be selected on the load screen: there is
            // no save to load, rename or delete — the guard fires immediately
            // instead of after a question is answered Yes. Actions listed in
            // alphabetical order.
            if self.mode == SaveLoadMode::Load && !self.slots_filled[self.cursor as usize] {
                self.guard("No such save to delete, load, or rename");
                return MenuAction::NoOp;
            }
            // Enter on a slot selects it; pressing Enter again on the already
            // selected slot deselects it (toggle). The highlight persists in
            // the actions column while selected; GameWithMenu refreshes the
            // preview.
            self.selected_slot = if self.selected_slot == Some(self.cursor) {
                None
            } else {
                Some(self.cursor)
            };
            self.message = None;
            MenuAction::NoOp
        } else {
            match self.cursor {
                0 => match self.selected_slot {
                    None => {
                        self.guard("Select a slot first");
                        MenuAction::NoOp
                    }
                    Some(_) => {
                        let question = match self.mode {
                            SaveLoadMode::Save => SaveLoadQuestion::Save,
                            SaveLoadMode::Load => SaveLoadQuestion::Load,
                        };
                        self.open_question(question);
                        MenuAction::NoOp
                    }
                },
                1 => match self.selected_slot {
                    None => {
                        self.guard("Select a slot first");
                        MenuAction::NoOp
                    }
                    Some(slot) if !self.slots_filled[slot as usize] => {
                        self.guard("No such save to rename");
                        MenuAction::NoOp
                    }
                    Some(_) => {
                        self.open_question(SaveLoadQuestion::Rename);
                        MenuAction::NoOp
                    }
                },
                2 => match self.selected_slot {
                    None => {
                        self.guard("Select a slot first");
                        MenuAction::NoOp
                    }
                    // On the save screen an empty slot is only good for
                    // saving into: deleting nothing is guarded up front
                    // (unreachable on the load screen, where empty slots
                    // cannot be selected).
                    Some(slot) if !self.slots_filled[slot as usize] => {
                        self.guard("No such save to delete");
                        MenuAction::NoOp
                    }
                    Some(_) => {
                        self.open_question(SaveLoadQuestion::Delete);
                        MenuAction::NoOp
                    }
                },
                // Back is the actions column's last entry.
                _ => MenuAction::CloseSaveLoad,
            }
        }
    }

    /// Esc closes an open question; reports whether it did.
    fn escape(&mut self) -> bool {
        self.question.take().is_some()
    }

    fn open_question(&mut self, question: SaveLoadQuestion) {
        self.question = Some(question);
        // Questions default to No.
        self.answer_yes = false;
    }

    /// Shows a guard message for an action that cannot run yet.
    fn guard(&mut self, message: &str) {
        self.message = Some(message.to_string());
    }

    /// Moves the cursor back onto the selected slot (after a name input).
    fn return_to_selected_slot(&mut self) {
        if let Some(slot) = self.selected_slot {
            self.section = SaveLoadSection::Slots;
            self.cursor = slot;
        }
    }
}

#[derive(Debug, Default)]
pub struct Menu {
    selected_option: SelectedOption,
    setting: Settings,
    menu_type: MenuType,
    /// The save/load screen state; Some exactly while `menu_type == SaveLoad`.
    save_load: Option<SaveLoad>,
    /// Cursor over the in-game pause options (0 = "Save game", 1 = "Load game").
    pause_cursor: u8,
}

pub enum MenuAction {
    NoOp,
    NewGame,
    /// Open the save/load screen from its origin.
    OpenSaveLoad(SaveLoadMode, SaveLoadKind, SaveLoadOrigin),
    /// A name input is to be opened for this pending action (empty buffer
    /// for Save, pre-filled with the current name for Rename).
    StartNaming(SaveLoadQuestion),
    /// Load the selected slot into a new game.
    DoLoad,
    /// Delete the selected slot's save.
    DoDelete,
    /// Close the save/load screen and return to its origin.
    CloseSaveLoad,
}

impl Menu {
    pub fn selected_option(&self) -> u8 {
        match self.menu_type {
            MenuType::MainMenu => self.selected_option as u8,
            // The settings' cursor is a row index, which matches the display
            // order of `Settings::all_possibilities`.
            MenuType::SettingsMenu => self.setting.selected_row() as u8,
            // The save/load screen draws through its dedicated accessors.
            MenuType::SaveLoad => self.save_load.as_ref().map_or(0, SaveLoad::cursor),
        }
    }

    pub fn menu_type(&self) -> MenuType {
        self.menu_type
    }

    /// The open save/load screen state (None while the screen is closed).
    pub fn save_load(&self) -> Option<&SaveLoad> {
        self.save_load.as_ref()
    }

    pub fn settings(&self) -> Settings {
        self.setting
    }

    /// Replaces the user-set custom values (when loading saved settings).
    pub fn set_custom(&mut self, custom: CustomSettings) {
        self.setting.set_custom(custom);
    }

    pub fn all_possibilities(&self) -> Vec<String> {
        let all_selectable_options: Vec<SelectedOption> = SelectedOption::iter().collect();
        let all_settings: Vec<String> = Settings::all_possibilities(&self.setting);

        let all_options = all_selectable_options
            .iter()
            .map(|t| t.menu_text().to_string())
            .collect::<Vec<_>>();

        match self.menu_type {
            MenuType::MainMenu => all_options,
            MenuType::SettingsMenu => all_settings,
            // The save/load screen draws through its dedicated accessors.
            MenuType::SaveLoad => Vec::new(),
        }
    }

    pub fn enter_or_space_pressed(&mut self) -> MenuAction {
        match self.menu_type() {
            MenuType::MainMenu => match self.selected_option {
                SelectedOption::Settings => {
                    self.set_menu_type(MenuType::SettingsMenu);
                    MenuAction::NoOp
                }
                SelectedOption::NewGame => MenuAction::NewGame,
                SelectedOption::LoadGame => MenuAction::OpenSaveLoad(
                    SaveLoadMode::Load,
                    SaveLoadKind::Game,
                    SaveLoadOrigin::MainMenu,
                ),
            },
            MenuType::SettingsMenu => {
                if self.setting.on_back() {
                    self.set_menu_type(MenuType::MainMenu);
                    MenuAction::NoOp
                } else if let Some(mode) = self.setting.custom_screen_row() {
                    MenuAction::OpenSaveLoad(mode, SaveLoadKind::Custom, SaveLoadOrigin::Settings)
                } else {
                    // Left/right change the difficulty and the custom values.
                    MenuAction::NoOp
                }
            }
            MenuType::SaveLoad => self
                .save_load
                .as_mut()
                .map_or(MenuAction::NoOp, SaveLoad::enter),
        }
    }

    pub fn select_next_option(&mut self) {
        match self.menu_type {
            MenuType::MainMenu => self.selected_option.next_selection(),
            MenuType::SettingsMenu => self.setting.next_row(),
            // Cycles within the current save/load section.
            MenuType::SaveLoad => {
                if let Some(sl) = &mut self.save_load {
                    sl.vertical(true);
                }
            }
        }
    }

    pub fn select_previous_option(&mut self) {
        match self.menu_type {
            MenuType::MainMenu => self.selected_option.previous_selection(),
            MenuType::SettingsMenu => self.setting.previous_row(),
            // Cycles within the current save/load section.
            MenuType::SaveLoad => {
                if let Some(sl) = &mut self.save_load {
                    sl.vertical(false);
                }
            }
        }
    }

    /// Left arrow in a menu: settings changes difficulty, the save/load
    /// screen moves to the slots column; the main menu does nothing.
    pub fn left_pressed(&mut self) {
        match self.menu_type {
            MenuType::MainMenu => (),
            MenuType::SettingsMenu => self.setting.left_pressed(),
            MenuType::SaveLoad => {
                if let Some(sl) = &mut self.save_load {
                    sl.horizontal(false);
                }
            }
        }
    }

    /// Right arrow in a menu (mirror of [`Self::left_pressed`]).
    pub fn right_pressed(&mut self) {
        match self.menu_type {
            MenuType::MainMenu => (),
            MenuType::SettingsMenu => self.setting.right_pressed(),
            MenuType::SaveLoad => {
                if let Some(sl) = &mut self.save_load {
                    sl.horizontal(true);
                }
            }
        }
    }

    /// Esc on the save/load screen: closes an open question, reports whether it did.
    pub fn escape_pressed(&mut self) -> bool {
        self.save_load.as_mut().is_some_and(SaveLoad::escape)
    }

    /// Sets or clears the save/load screen's message line (no-op when closed).
    pub fn set_message(&mut self, message: Option<String>) {
        if let Some(sl) = &mut self.save_load {
            sl.set_message(message);
        }
    }

    /// Updates which slots hold a save (no-op while the screen is closed).
    pub fn set_slots_filled(&mut self, filled: [bool; SLOT_COUNT]) {
        if let Some(sl) = &mut self.save_load {
            sl.set_slots_filled(filled);
        }
    }

    /// Opens the save/load screen from `origin`.
    pub fn open_save_load(
        &mut self,
        mode: SaveLoadMode,
        kind: SaveLoadKind,
        origin: SaveLoadOrigin,
    ) {
        self.save_load = Some(SaveLoad::new(mode, kind, origin));
        self.menu_type = MenuType::SaveLoad;
    }

    /// Closes the save/load screen (returns to its origin screen).
    pub fn close_save_load(&mut self) {
        let origin = self
            .save_load
            .as_ref()
            .map_or(SaveLoadOrigin::MainMenu, |sl| sl.origin());
        self.save_load = None;
        // Back returns to the origin: the settings keep their cursor,
        // anything else lands on the main menu.
        self.menu_type = match origin {
            SaveLoadOrigin::Settings => MenuType::SettingsMenu,
            _ => MenuType::MainMenu,
        };
    }

    // ------------------------------------------------------------------
    // In-game pause screen ("Save game" / "Load game").
    // ------------------------------------------------------------------

    /// The pause-screen options, in display order.
    pub fn pause_options(&self) -> Vec<String> {
        vec![
            SaveLoadMode::Save.title(SaveLoadKind::Game).to_string(),
            SaveLoadMode::Load.title(SaveLoadKind::Game).to_string(),
        ]
    }

    /// Which pause option is currently highlighted.
    pub fn pause_selected(&self) -> u8 {
        self.pause_cursor
    }

    pub fn pause_select_next(&mut self) {
        let count = self.pause_options().len();
        self.pause_cursor = ((self.pause_cursor as usize + 1) % count) as u8;
    }

    pub fn pause_select_previous(&mut self) {
        let count = self.pause_options().len();
        self.pause_cursor = ((self.pause_cursor as usize + count - 1) % count) as u8;
    }

    /// Enter on the pause screen opens the corresponding save/load screen.
    pub fn pause_enter(&mut self) -> MenuAction {
        match self.pause_cursor {
            0 => MenuAction::OpenSaveLoad(
                SaveLoadMode::Save,
                SaveLoadKind::Game,
                SaveLoadOrigin::Pause,
            ),
            _ => MenuAction::OpenSaveLoad(
                SaveLoadMode::Load,
                SaveLoadKind::Game,
                SaveLoadOrigin::Pause,
            ),
        }
    }

    pub fn set_menu_type(&mut self, menu_type: MenuType) {
        self.menu_type = menu_type
    }
}
#[derive(Debug, Default, EnumIter, PartialEq, FromRepr, Clone, Copy, EnumCount)]
#[repr(u8)]
pub enum SelectedOption {
    #[default]
    NewGame,
    Settings,
    LoadGame,
}

/// User-set values for the Custom difficulty.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CustomSettings {
    width: usize,
    height: usize,
    timestep_ms: usize,
    growth_per_food: usize,
}

impl Default for CustomSettings {
    fn default() -> Self {
        // Normal-like starting values.
        Self {
            width: 25,
            height: 25,
            timestep_ms: 100,
            growth_per_food: 4,
        }
    }
}

impl CustomSettings {
    /// Speed range and step in milliseconds.
    pub const MIN_SPEED_MS: usize = 10;
    pub const MAX_SPEED_MS: usize = 1000;
    const SPEED_STEP: usize = 10;
    /// Board-size step (the bounds themselves come from SnakeLogic).
    const SIZE_STEP: usize = 5;
    /// Growth range and step in squares per food.
    pub const MIN_GROWTH: usize = 1;
    pub const MAX_GROWTH: usize = 10;

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn timestep_ms(&self) -> usize {
        self.timestep_ms
    }

    pub fn growth_per_food(&self) -> usize {
        self.growth_per_food
    }

    /// Whether all values are within their menu ranges (used when loading a
    /// previously saved set, which could hold anything).
    pub fn is_valid(&self) -> bool {
        (SnakeLogic::MIN_WIDTH..=SnakeLogic::MAX_WIDTH).contains(&self.width)
            && (SnakeLogic::MIN_HEIGHT..=SnakeLogic::MAX_HEIGHT).contains(&self.height)
            && (Self::MIN_SPEED_MS..=Self::MAX_SPEED_MS).contains(&self.timestep_ms)
            && (Self::MIN_GROWTH..=Self::MAX_GROWTH).contains(&self.growth_per_food)
    }

    /// Steps a value up or down within `[min, max]`, wrapping around.
    fn step_value(value: usize, min: usize, max: usize, step: usize, up: bool) -> usize {
        if up {
            if value + step > max {
                min
            } else {
                value + step
            }
        } else if value < min + step {
            max
        } else {
            value - step
        }
    }
}

/// A named set of custom difficulty values stored in a preset slot (the
/// custom save/load screens' payload, parallel to `save::SavedGame`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomPreset {
    /// The user-chosen display name (same rules as game saves).
    pub name: String,
    pub settings: CustomSettings,
}

impl CustomPreset {
    pub fn to_json(&self) -> Result<String, StorageError> {
        serde_json::to_string(self).map_err(|e| StorageError::Parse(e.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, StorageError> {
        serde_json::from_str::<Self>(json).map_err(|e| StorageError::Parse(e.to_string()))
    }

    /// Checks the preset is storable/loadable: the game saves' name rules
    /// plus in-range values.
    pub fn validate(&self) -> Result<(), StorageError> {
        if self.name.is_empty() {
            return Err(StorageError::Invalid(
                "preset name must not be empty".into(),
            ));
        }
        if self.name.len() > crate::save::MAX_NAME_LENGTH {
            return Err(StorageError::Invalid(format!(
                "preset name is longer than {} characters",
                crate::save::MAX_NAME_LENGTH
            )));
        }
        if self.name == "<Empty>" {
            return Err(StorageError::Invalid(
                "<Empty> is reserved for empty slots".into(),
            ));
        }
        if !self.settings.is_valid() {
            return Err(StorageError::Invalid(
                "preset values are out of range".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Settings {
    /// Cursor row within the current row list (see `all_possibilities`).
    selected_row: usize,
    difficulty: Difficulty,
    custom: CustomSettings,
}

impl Settings {
    /// Cursor row of the Save-custom and Load-custom entries (custom layout
    /// only); they open the preset save/load screens.
    const SAVE_ROW: usize = 5;
    const LOAD_ROW: usize = 6;

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    /// The user-set Custom values (meaningful while the difficulty is
    /// Custom).
    pub fn custom(&self) -> CustomSettings {
        self.custom
    }

    /// The cursor row (matches the display order of `all_possibilities`).
    pub fn selected_row(&self) -> usize {
        self.selected_row
    }

    /// Replaces the user-set custom values (when loading saved settings).
    pub fn set_custom(&mut self, custom: CustomSettings) {
        self.custom = custom;
    }

    /// Number of visible rows: the custom rows (Width, Height, Speed,
    /// Growth, Save custom, Load custom) only exist while Custom is
    /// selected.
    fn row_count(&self) -> usize {
        if self.difficulty == Difficulty::Custom {
            8
        } else {
            2
        }
    }

    /// Whether the cursor is on the Back row (the last one).
    fn on_back(&self) -> bool {
        self.selected_row + 1 == self.row_count()
    }

    /// Which preset screen the cursor's row opens (custom layout only):
    /// Save or Load; None on every other row.
    fn custom_screen_row(&self) -> Option<SaveLoadMode> {
        if self.difficulty != Difficulty::Custom {
            return None;
        }
        match self.selected_row {
            Self::SAVE_ROW => Some(SaveLoadMode::Save),
            Self::LOAD_ROW => Some(SaveLoadMode::Load),
            _ => None,
        }
    }

    fn next_row(&mut self) {
        self.selected_row = (self.selected_row + 1) % self.row_count();
    }

    fn previous_row(&mut self) {
        self.selected_row = (self.selected_row + self.row_count() - 1) % self.row_count();
    }

    pub fn left_pressed(&mut self) {
        self.row_side(false);
    }

    pub fn right_pressed(&mut self) {
        self.row_side(true);
    }

    /// Left/right on a row: Difficulty cycles the difficulty, the custom
    /// rows step their value (wrapping within its range), Back does nothing.
    fn row_side(&mut self, up: bool) {
        match self.selected_row {
            0 => {
                if up {
                    self.difficulty.next_difficulty();
                } else {
                    self.difficulty.previous_difficulty();
                }
                // Leaving Custom hides the custom rows: keep the cursor on
                // a visible row.
                if self.selected_row >= self.row_count() {
                    self.selected_row = 0;
                }
            }
            1 if self.difficulty == Difficulty::Custom => {
                self.custom.width = CustomSettings::step_value(
                    self.custom.width,
                    SnakeLogic::MIN_WIDTH,
                    SnakeLogic::MAX_WIDTH,
                    CustomSettings::SIZE_STEP,
                    up,
                );
            }
            2 if self.difficulty == Difficulty::Custom => {
                self.custom.height = CustomSettings::step_value(
                    self.custom.height,
                    SnakeLogic::MIN_HEIGHT,
                    SnakeLogic::MAX_HEIGHT,
                    CustomSettings::SIZE_STEP,
                    up,
                );
            }
            3 if self.difficulty == Difficulty::Custom => {
                self.custom.timestep_ms = CustomSettings::step_value(
                    self.custom.timestep_ms,
                    CustomSettings::MIN_SPEED_MS,
                    CustomSettings::MAX_SPEED_MS,
                    CustomSettings::SPEED_STEP,
                    up,
                );
            }
            4 if self.difficulty == Difficulty::Custom => {
                self.custom.growth_per_food = CustomSettings::step_value(
                    self.custom.growth_per_food,
                    CustomSettings::MIN_GROWTH,
                    CustomSettings::MAX_GROWTH,
                    1,
                    up,
                );
            }
            _ => (), // Back
        }
    }

    pub fn all_possibilities(&self) -> Vec<String> {
        let mut rows = vec![format!("Difficulty: {:?}", self.difficulty)];
        // The custom rows are only visible while Custom is selected.
        if self.difficulty == Difficulty::Custom {
            rows.push(format!("Width: {}", self.custom.width));
            rows.push(format!("Height: {}", self.custom.height));
            rows.push(format!("Speed: {} ms", self.custom.timestep_ms));
            rows.push(format!("Growth: {}", self.custom.growth_per_food));
            rows.push("Save custom".to_string());
            rows.push("Load custom".to_string());
        }
        rows.push("Back".to_string());
        rows
    }
}

#[derive(Debug, Clone, Copy, PartialEq, FromRepr, EnumCount, EnumIter, Default)]
pub enum Difficulty {
    VeryEasy,
    Easy,
    #[default]
    Normal,
    Hard,
    Extreme,
    Insane,
    ExtremelyEasy,
    Simple,
    /// User-set board size, speed and growth (edited in the settings menu).
    Custom,
}

impl Difficulty {
    pub fn next_difficulty(&mut self) {
        if Self::COUNT - 1 == *self as usize {
            return *self = Self::from_repr(0).expect("Cannot Fail");
        }
        *self = Self::from_repr(((*self as u8) + 1) as usize).expect("Cannot Fail")
    }

    pub fn previous_difficulty(&mut self) {
        if 0 == *self as usize {
            return *self = Self::from_repr(Self::COUNT - 1).expect("Cannot Fail");
        }
        *self = Self::from_repr(((*self as u8) - 1) as usize).expect("Cannot Fail")
    }
}
impl SelectedOption {
    pub fn next_selection(&mut self) {
        if Self::COUNT - 1 == *self as usize {
            return *self = Self::from_repr(0).expect("Cannot Fail");
        }
        *self = Self::from_repr((*self as u8) + 1).expect("Cannot Fail")
    }

    pub fn previous_selection(&mut self) {
        if 0 == *self as usize {
            return *self = Self::from_repr((Self::COUNT - 1) as u8).expect("Cannot Fail");
        }
        *self = Self::from_repr((*self as u8) - 1).expect("Cannot Fail")
    }

    pub fn menu_text(&self) -> &str {
        match self {
            SelectedOption::NewGame => "New Game",
            SelectedOption::Settings => "Settings",
            SelectedOption::LoadGame => SaveLoadMode::Load.title(SaveLoadKind::Game),
        }
    }
}
