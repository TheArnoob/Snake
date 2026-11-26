use strum::{EnumCount, EnumIter, FromRepr, IntoEnumIterator};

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

impl SaveLoadMode {
    /// The screen's title (also the main menu / pause option label).
    pub fn title(&self) -> &'static str {
        match self {
            SaveLoadMode::Save => "Save game",
            SaveLoadMode::Load => "Load game",
        }
    }

    /// Label of the first entry in the actions column.
    pub fn primary_action(&self) -> &'static str {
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
    fn new(mode: SaveLoadMode, origin: SaveLoadOrigin) -> Self {
        Self {
            mode,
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
                        self.guard("select a slot first");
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
                        self.guard("select a slot first");
                        MenuAction::NoOp
                    }
                    Some(slot) if !self.slots_filled[slot as usize] => {
                        self.guard("nothing to rename");
                        MenuAction::NoOp
                    }
                    Some(_) => {
                        self.open_question(SaveLoadQuestion::Rename);
                        MenuAction::NoOp
                    }
                },
                2 => match self.selected_slot {
                    None => {
                        self.guard("select a slot first");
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
    OpenSaveLoad(SaveLoadMode, SaveLoadOrigin),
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
            MenuType::SettingsMenu => self.setting.selected_setting as u8,
            // The save/load screen draws through its dedicated accessors.
            MenuType::SaveLoad => self.save_load.as_ref().map_or(0, SaveLoad::cursor),
        }
    }

    pub fn next_difficulty(&mut self) {
        self.setting.next_difficulty();
    }
    pub fn previous_difficulty(&mut self) {
        self.setting.previous_difficulty();
    }

    #[cfg(test)]
    pub fn new() -> Menu {
        Menu {
            selected_option: SelectedOption::default(),
            setting: Settings::default(),
            menu_type: MenuType::default(),
            save_load: None,
            pause_cursor: 0,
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

    pub fn update(&mut self, _now: web_time::Instant) {}

    pub fn enter_or_space_pressed(&mut self) -> MenuAction {
        match self.menu_type() {
            MenuType::MainMenu => match self.selected_option {
                SelectedOption::Settings => {
                    self.set_menu_type(MenuType::SettingsMenu);
                    MenuAction::NoOp
                }
                SelectedOption::NewGame => MenuAction::NewGame,
                SelectedOption::LoadGame => {
                    MenuAction::OpenSaveLoad(SaveLoadMode::Load, SaveLoadOrigin::MainMenu)
                }
            },
            MenuType::SettingsMenu => {
                match self.selected_setting() {
                    // Left/right change the difficulty; Enter/Space does nothing here.
                    SelectedSetting::Difficulty => (),
                    SelectedSetting::Back => {
                        self.set_menu_type(MenuType::MainMenu);
                    }
                }
                MenuAction::NoOp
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
            MenuType::SettingsMenu => self.setting.selected_setting.next_selection(),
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
            MenuType::SettingsMenu => self.setting.selected_setting.previous_selection(),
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
            MenuType::SettingsMenu => match self.selected_setting() {
                SelectedSetting::Difficulty => self.setting.previous_difficulty(),
                SelectedSetting::Back => (),
            },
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
            MenuType::SettingsMenu => match self.selected_setting() {
                SelectedSetting::Difficulty => self.setting.next_difficulty(),
                SelectedSetting::Back => (),
            },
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
    pub fn open_save_load(&mut self, mode: SaveLoadMode, origin: SaveLoadOrigin) {
        self.save_load = Some(SaveLoad::new(mode, origin));
        self.menu_type = MenuType::SaveLoad;
    }

    /// Closes the save/load screen (the main menu's state is restored).
    pub fn close_save_load(&mut self) {
        self.save_load = None;
        self.menu_type = MenuType::MainMenu;
    }

    // ------------------------------------------------------------------
    // In-game pause screen ("Save game" / "Load game").
    // ------------------------------------------------------------------

    /// The pause-screen options, in display order.
    pub fn pause_options(&self) -> Vec<String> {
        vec![
            SaveLoadMode::Save.title().to_string(),
            SaveLoadMode::Load.title().to_string(),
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
            0 => MenuAction::OpenSaveLoad(SaveLoadMode::Save, SaveLoadOrigin::Pause),
            _ => MenuAction::OpenSaveLoad(SaveLoadMode::Load, SaveLoadOrigin::Pause),
        }
    }

    pub fn selected_setting(&self) -> SelectedSetting {
        self.setting.selected_setting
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

#[derive(Debug, Clone, Copy, Default)]
pub struct Settings {
    selected_setting: SelectedSetting,
    difficulty: Difficulty,
}

impl Settings {
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn next_difficulty(&mut self) {
        self.difficulty.next_difficulty();
    }

    pub fn previous_difficulty(&mut self) {
        self.difficulty.previous_difficulty();
    }

    pub fn all_possibilities(&self) -> Vec<String> {
        SelectedSetting::all_possibilities()
            .iter()
            .map(|t| match t {
                SelectedSetting::Difficulty => format!("Difficulty: {:?}", self.difficulty),
                SelectedSetting::Back => "Back".to_string(),
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, FromRepr, EnumCount, EnumIter)]
#[repr(u8)]
pub enum SelectedSetting {
    #[default]
    Difficulty,
    Back,
}

impl SelectedSetting {
    pub fn all_possibilities() -> Vec<SelectedSetting> {
        SelectedSetting::iter().collect()
    }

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
            SelectedOption::LoadGame => SaveLoadMode::Load.title(),
        }
    }
}
