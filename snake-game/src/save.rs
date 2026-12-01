//! Save/load backend: a versioned JSON snapshot of the game state plus
//! pluggable byte storage for named saves.
//!
//! [`SavedGame`] owns serialization; [`Storage`] backends only move raw
//! bytes in and out under a name. Two backends exist: native file storage
//! (one `<name>.json` file next to the executable) and browser storage
//! (`localStorage`, so saves persist across page reloads without any
//! download or file picker).

use std::collections::{BTreeMap, HashSet};

#[cfg(not(target_family = "wasm"))]
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    Direction,
    game::{GameDifficulty, SnakeGame},
    snakelogic::SnakeLogic,
};

/// Current save file format version. Bump when the schema changes and add a
/// migration in [`SavedGame::from_json`].
pub const SAVE_VERSION: u32 = 2;

/// Maximum length of a user-typed save name.
pub const MAX_NAME_LENGTH: usize = 11;

#[derive(Debug)]
/// What went wrong with a save or load.
pub enum StorageError {
    Io(std::io::Error),
    /// The bytes were not valid JSON / did not match the schema.
    Parse(String),
    /// No save exists under this name.
    NotFound,
    /// The save parsed but describes an impossible game state.
    Invalid(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::Parse(msg) => write!(f, "unreadable save: {msg}"),
            Self::NotFound => write!(f, "no such save"),
            Self::Invalid(msg) => write!(f, "invalid save: {msg}"),
        }
    }
}

impl From<std::io::Error> for StorageError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Raw byte storage for named saves. Serialization lives above this layer.
pub trait Storage {
    /// Stores `data` under `name`, overwriting any existing save.
    fn save(&mut self, name: &str, data: &[u8]) -> Result<(), StorageError>;
    /// Reads the save called `name`.
    fn load(&mut self, name: &str) -> Result<Vec<u8>, StorageError>;
    /// Deletes the save called `name`.
    fn delete(&mut self, name: &str) -> Result<(), StorageError>;
}

/// One saved game state. The snake's size is derived from `snake.len()`, and
/// its score can be recomputed from it plus `growth_per_food` (see
/// [`SnakeGame::score`]). Board size and speed are stored explicitly so the
/// custom difficulty (arbitrary size/speed) restores exactly, even if the
/// enum variant's defaults ever change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedGame {
    pub version: u32,
    /// The user-chosen display name (see [`MAX_NAME_LENGTH`]). v1 saves have
    /// no name; they migrate to an empty one and fail validation on load.
    #[serde(default)]
    pub name: String,
    /// Difficulty the game was played at.
    pub difficulty: GameDifficulty,
    /// Board size in cells (width, height) at save time.
    pub width: usize,
    pub height: usize,
    /// Snake body in board coordinates, head last (same order as the live game).
    pub snake: Vec<(usize, usize)>,
    pub food: (usize, usize),
    pub direction: Direction,
    /// Growth squares still to be applied after the next move.
    pub growth_pending: usize,
    /// Squares added per food eaten.
    pub growth_per_food: usize,
    /// Milliseconds between logic steps at save time.
    pub timestep_ms: u32,
}

impl SavedGame {
    /// Captures the current game state for saving under `name` (the menu
    /// supplies it; validated by [`Self::validate`]).
    pub fn from_game(game: &SnakeGame, name: String) -> Self {
        Self {
            version: SAVE_VERSION,
            name,
            difficulty: game.difficulty(),
            width: game.width(),
            height: game.height(),
            snake: game.snake().iter().copied().collect(),
            food: game.food(),
            direction: game.direction(),
            growth_pending: game.growth_pending(),
            growth_per_food: game.growth_per_food(),
            // Timesteps are sub-second, so u32 milliseconds never overflow.
            timestep_ms: game.timestep().as_millis() as u32,
        }
    }

    pub fn to_json(&self) -> Result<String, StorageError> {
        serde_json::to_string(self).map_err(|e| StorageError::Parse(e.to_string()))
    }

    pub fn from_json(json: &str) -> Result<Self, StorageError> {
        let mut saved =
            serde_json::from_str::<Self>(json).map_err(|e| StorageError::Parse(e.to_string()))?;
        // v1 saves predate the name field: migrate them forward. The empty
        // name then fails validation, so old saves report as invalid rather
        // than silently loading under a made-up name.
        if saved.version == 1 {
            saved.name.clear();
            saved.version = SAVE_VERSION;
        }
        Ok(saved)
    }

    /// Checks the save describes a playable state on its difficulty's board.
    pub fn validate(&self) -> Result<(), StorageError> {
        if self.version != SAVE_VERSION {
            return Err(StorageError::Invalid(format!(
                "unsupported version {} (expected {})",
                self.version, SAVE_VERSION
            )));
        }
        // The stored board must match the difficulty's board, otherwise the
        // restored game would play on a different size than it was saved at.
        // A custom difficulty has no fixed board: only SnakeLogic's bounds
        // apply. The per-cell checks below re-use these dimensions.
        let (width, height) = (self.width, self.height);
        if self.difficulty == GameDifficulty::Custom {
            if width < SnakeLogic::MIN_WIDTH
                || height < SnakeLogic::MIN_HEIGHT
                || width > SnakeLogic::MAX_WIDTH
                || height > SnakeLogic::MAX_HEIGHT
            {
                return Err(StorageError::Invalid(format!(
                    "custom board {width}x{height} is out of bounds"
                )));
            }
        } else {
            let (fixed_width, fixed_height) = self.difficulty.game_size();
            if (width, height) != (fixed_width, fixed_height) {
                return Err(StorageError::Invalid(format!(
                    "board {width}x{height} does not match {:?}'s {fixed_width}x{fixed_height}",
                    self.difficulty
                )));
            }
        }
        if self.name.is_empty() {
            return Err(StorageError::Invalid("save name must not be empty".into()));
        }
        if self.name.len() > MAX_NAME_LENGTH {
            return Err(StorageError::Invalid(format!(
                "save name is longer than {} characters",
                MAX_NAME_LENGTH
            )));
        }
        // "<Empty>" labels slots without a save, so it cannot double as one.
        if self.name == "<Empty>" {
            return Err(StorageError::Invalid(
                "<Empty> is reserved for empty slots".into(),
            ));
        }
        if self.snake.is_empty() {
            return Err(StorageError::Invalid("empty snake".into()));
        }
        // A live game only has direction None while the snake is a single
        // cell with no growth pending (its starting state). Otherwise the
        // None step re-pushes the head without popping the tail (pending
        // growth) or duplicates the head outright (multi-cell snake).
        if self.direction == Direction::None && (self.snake.len() > 1 || self.growth_pending > 0) {
            return Err(StorageError::Invalid(
                "direction None is only valid for a single-cell snake with no pending growth"
                    .into(),
            ));
        }
        let mut cells = HashSet::new();
        for &(x, y) in &self.snake {
            if x >= width || y >= height {
                return Err(StorageError::Invalid(format!(
                    "snake cell ({x}, {y}) is off the board"
                )));
            }
            if !cells.insert((x, y)) {
                return Err(StorageError::Invalid("snake overlaps itself".into()));
            }
        }
        let (fx, fy) = self.food;
        if fx >= width || fy >= height {
            return Err(StorageError::Invalid(format!(
                "food ({fx}, {fy}) is off the board"
            )));
        }
        if cells.contains(&self.food) {
            return Err(StorageError::Invalid("food is inside the snake".into()));
        }
        if self.growth_per_food == 0 {
            return Err(StorageError::Invalid(
                "growth_per_food must be positive".into(),
            ));
        }
        if self.timestep_ms == 0 {
            return Err(StorageError::Invalid("timestep must be positive".into()));
        }
        Ok(())
    }
}

/// In-memory storage, mainly for tests.
#[derive(Default)]
pub struct MemoryStorage {
    saves: BTreeMap<String, Vec<u8>>,
}

impl Storage for MemoryStorage {
    fn save(&mut self, name: &str, data: &[u8]) -> Result<(), StorageError> {
        self.saves.insert(name.to_string(), data.to_vec());
        Ok(())
    }

    fn load(&mut self, name: &str) -> Result<Vec<u8>, StorageError> {
        match self.saves.get(name) {
            Some(data) => Ok(data.clone()),
            None => Err(StorageError::NotFound),
        }
    }

    fn delete(&mut self, name: &str) -> Result<(), StorageError> {
        if self.saves.remove(name).is_none() {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Native backend: one `<name>.json` file per save, next to the executable.
// ---------------------------------------------------------------------------

#[cfg(not(target_family = "wasm"))]
pub struct FileStorage {
    dir: PathBuf,
}

#[cfg(not(target_family = "wasm"))]
impl FileStorage {
    /// The directory holding saves: next to the running executable.
    pub fn new() -> Self {
        let dir = match std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf))
        {
            Some(dir) => dir,
            None => match std::env::current_dir() {
                Ok(dir) => dir,
                Err(_) => PathBuf::from("."),
            },
        };
        Self { dir }
    }

    /// Points at an explicit directory (used by tests).
    pub fn with_dir(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Rejects names that could escape the save directory (e.g. `../x`).
    fn path(&self, name: &str) -> Result<PathBuf, StorageError> {
        if name.is_empty()
            || name == "."
            || name == ".."
            || name.contains('/')
            || name.contains('\\')
        {
            return Err(StorageError::Invalid(format!("invalid save name {name:?}")));
        }
        Ok(self.dir.join(format!("{name}.json")))
    }
}

#[cfg(not(target_family = "wasm"))]
impl Default for FileStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(target_family = "wasm"))]
impl Storage for FileStorage {
    fn save(&mut self, name: &str, data: &[u8]) -> Result<(), StorageError> {
        std::fs::write(self.path(name)?, data).map_err(StorageError::Io)
    }

    fn load(&mut self, name: &str) -> Result<Vec<u8>, StorageError> {
        match std::fs::read(self.path(name)?) {
            Ok(bytes) => Ok(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(StorageError::NotFound),
            Err(e) => Err(StorageError::Io(e)),
        }
    }

    fn delete(&mut self, name: &str) -> Result<(), StorageError> {
        match std::fs::remove_file(self.path(name)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(StorageError::NotFound),
            Err(e) => Err(StorageError::Io(e)),
        }
    }
}

// ---------------------------------------------------------------------------
// Browser backend: `localStorage`. Saves persist across page reloads and
// need no download or file picker; loads are synchronous, so there is no
// pending state to poll.
// ---------------------------------------------------------------------------

#[cfg(target_family = "wasm")]
#[derive(Default)]
pub struct BrowserStorage;

#[cfg(target_family = "wasm")]
impl BrowserStorage {
    /// Keys are prefixed so our saves do not collide with other site data.
    fn key(name: &str) -> String {
        format!("snake-save:{name}")
    }

    fn storage() -> Result<web_sys::Storage, StorageError> {
        let window = web_sys::window().ok_or_else(|| StorageError::Invalid("no window".into()))?;
        // local_storage is None when the browser blocks it (e.g. some private
        // browsing modes). JsValue errors are reported via Debug because they
        // have no Display impl.
        let storage = window
            .local_storage()
            .map_err(|e| StorageError::Invalid(format!("{e:?}")))?;
        storage.ok_or_else(|| StorageError::Invalid("browser storage unavailable".into()))
    }
}

#[cfg(target_family = "wasm")]
impl Storage for BrowserStorage {
    fn save(&mut self, name: &str, data: &[u8]) -> Result<(), StorageError> {
        let storage = Self::storage()?;
        let text = String::from_utf8_lossy(data);
        storage
            .set_item(&Self::key(name), &text)
            .map_err(|e| StorageError::Invalid(format!("{e:?}")))
    }

    fn load(&mut self, name: &str) -> Result<Vec<u8>, StorageError> {
        let storage = Self::storage()?;
        match storage
            .get_item(&Self::key(name))
            .map_err(|e| StorageError::Invalid(format!("{e:?}")))?
        {
            Some(text) => Ok(text.into_bytes()),
            None => Err(StorageError::NotFound),
        }
    }

    fn delete(&mut self, name: &str) -> Result<(), StorageError> {
        let storage = Self::storage()?;
        // remove_item does not report whether the key existed, so check first.
        let exists = storage
            .get_item(&Self::key(name))
            .map_err(|e| StorageError::Invalid(format!("{e:?}")))?;
        if exists.is_none() {
            return Err(StorageError::NotFound);
        }
        storage
            .remove_item(&Self::key(name))
            .map_err(|e| StorageError::Invalid(format!("{e:?}")))
    }
}
