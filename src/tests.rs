use iced::keyboard::key::{Named, NativeCode, Physical};
use iced::keyboard::{Event as KeyboardEvent, Key, Location, Modifiers};
use iced::mouse::Cursor;
use iced::widget::canvas::{self, Event as CanvasEvent, Program};
use iced::{Point, Rectangle, Size};
use snake_game::traits::DrawableOn;

use crate::{Message, SnakeGUI};

const SELECTED: (u8, u8, u8) = (255, 255, 0);
const UNSELECTED: (u8, u8, u8) = (255, 255, 255);

/// A frame that records every text it is asked to draw, with its color.
struct RecordingFrame {
    width: usize,
    height: usize,
    texts: Vec<(String, (u8, u8, u8))>,
}

impl DrawableOn for RecordingFrame {
    fn draw_text(&mut self, text: &str, color_rgb: (u8, u8, u8), _x: usize, _y: usize, _size: f32) {
        self.texts.push((text.to_string(), color_rgb));
    }

    fn height(&self) -> usize {
        self.height
    }

    fn width(&self) -> usize {
        self.width
    }

    fn fill_rectangle(
        &mut self,
        _size: (usize, usize),
        _color_rgb: (u8, u8, u8),
        _top_left: (usize, usize),
    ) {
    }
}

/// Sends a synthetic key-press (followed by a release) through the canvas
/// program. The release matters: held keys swallow repeat presses.
fn press_key(gui: &SnakeGUI, key: Key) -> canvas::event::Status {
    let mut state = ();
    let (status, _): (canvas::event::Status, Option<()>) = <SnakeGUI as Program<()>>::update(
        gui,
        &mut state,
        CanvasEvent::Keyboard(KeyboardEvent::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::default(),
            text: None,
        }),
        Rectangle::new(Point::ORIGIN, Size::new(1220., 620.)),
        Cursor::default(),
    );
    let (_, _): (canvas::event::Status, Option<()>) = <SnakeGUI as Program<()>>::update(
        gui,
        &mut state,
        CanvasEvent::Keyboard(KeyboardEvent::KeyReleased {
            key,
            location: Location::Standard,
            modifiers: Modifiers::default(),
        }),
        Rectangle::new(Point::ORIGIN, Size::new(1220., 620.)),
        Cursor::default(),
    );
    status
}

/// Draws the current state into a recording frame and returns its texts.
fn drawn_texts(gui: &SnakeGUI) -> Vec<(String, (u8, u8, u8))> {
    let mut frame = RecordingFrame {
        width: 1220,
        height: 620,
        texts: Vec::new(),
    };
    gui.game_with_menu
        .lock()
        .expect("Poisoned")
        .draw(&mut frame);
    frame.texts
}

////////////////////////////////////////////////////////////// Message default
#[test]
fn default_tick() {
    let message = Message::default();
    assert!(matches!(message, Message::Tick(_)));
}

////////////////////////////////////////////////////////////// Close message
#[test]
fn escape_no_panic() {
    let mut gui = SnakeGUI::default();
    // Escape on the main menu opens the quit question; no panic, no close.
    let _task = SnakeGUI::update(&mut gui, Message::Escape);
}

#[test]
fn escape_quit_question() {
    let mut gui = SnakeGUI::default();

    // Escape opens the quit question on the main menu (app-level handling).
    let _task = SnakeGUI::update(&mut gui, Message::Escape);
    let texts = drawn_texts(&gui);
    assert!(
        texts
            .iter()
            .any(|(text, _)| text == "Are you sure you want to quit?")
    );
    assert!(texts.iter().any(|(text, _)| text == "Yes"));

    // Confirming Yes sets the quit flag the app reacts to.
    press_key(&gui, Key::Named(Named::ArrowUp));
    press_key(&gui, Key::Named(Named::Enter));
    let mut game = gui.game_with_menu.lock().expect("Poisoned");
    assert!(game.take_quit_requested());
}

////////////////////////////////////////////////////////////// Menu navigation
#[test]
fn nav_highlight() {
    let gui = SnakeGUI::default();

    // "New Game" is the default selection (yellow), "Settings" unselected.
    let texts = drawn_texts(&gui);
    assert!(texts.contains(&("New Game".to_string(), SELECTED)));
    assert!(texts.contains(&("Settings".to_string(), UNSELECTED)));

    press_key(&gui, Key::Named(Named::ArrowDown));

    // The selection moved to "Settings".
    let texts = drawn_texts(&gui);
    assert!(texts.contains(&("Settings".to_string(), SELECTED)));
    assert!(texts.contains(&("New Game".to_string(), UNSELECTED)));
}

////////////////////////////////////////////////////////////// Enter starts a game
#[test]
fn enter_starts_game() {
    let gui = SnakeGUI::default();

    press_key(&gui, Key::Named(Named::Enter));

    // The in-game HUD is drawn and the menu is gone.
    let texts = drawn_texts(&gui);
    assert!(texts.iter().any(|(text, _)| text.starts_with("Your score")));
    assert!(!texts.iter().any(|(text, _)| text == "New Game"));
}

////////////////////////////////////////////////////////////// Key capture status
#[test]
fn key_capture() {
    let gui = SnakeGUI::default();

    assert_eq!(
        press_key(&gui, Key::Named(Named::ArrowUp)),
        canvas::event::Status::Captured
    );
    // Typed characters are captured: they feed the save-name prompt (the
    // game ignores them while no prompt is open).
    assert_eq!(
        press_key(&gui, Key::Character("a".into())),
        canvas::event::Status::Captured
    );
}

////////////////////////////////////////////////////////////// Multi-char typed input
#[test]
fn multi_char_prompt() {
    let gui = SnakeGUI::default();
    // Drive the real flow into a save-name prompt: start a game, pause,
    // open the save screen, select slot 1, Save -> Yes.
    press_key(&gui, Key::Named(Named::Enter));
    press_key(&gui, Key::Named(Named::Space));
    press_key(&gui, Key::Named(Named::Enter));
    press_key(&gui, Key::Named(Named::Enter));
    press_key(&gui, Key::Named(Named::ArrowRight));
    press_key(&gui, Key::Named(Named::Enter));
    press_key(&gui, Key::Named(Named::ArrowDown));
    press_key(&gui, Key::Named(Named::Enter));

    // A composed multi-character string feeds every character, not just
    // the first (dead keys / IME).
    press_key(&gui, Key::Character("ab".into()));
    let texts = drawn_texts(&gui);
    assert!(texts.iter().any(|(text, _)| text == "Name: ab_"));
}

////////////////////////////////////////////////////////////// Storage attached at startup
#[test]
fn storage_attached() {
    let gui = SnakeGUI::default();
    // Start a game, then save and delete through the attached backend.
    press_key(&gui, Key::Named(Named::Enter));
    let mut gwm = gui.game_with_menu.lock().expect("Poisoned");
    assert!(gwm.save("slot1").is_ok());
    assert!(gwm.delete_save("slot1").is_ok());
}

////////////////////////////////////////////////////////////// Quit message hides on input
/// After a confirmed quit the wasm quit message shows; any further key
/// input (navigating on) must hide it again. Ticks do not.
#[test]
fn quit_message_hides_on_input() {
    use std::sync::atomic::Ordering;
    let mut gui = SnakeGUI::default();
    gui.quit_message.store(true, Ordering::Relaxed);
    // Enter into a menu (canvas key path) clears it…
    press_key(&gui, Key::Named(Named::Enter));
    assert!(!gui.quit_message.load(Ordering::Relaxed));
    // …as does Escape (application-level path)…
    gui.quit_message.store(true, Ordering::Relaxed);
    let _task = SnakeGUI::update(&mut gui, Message::Escape);
    assert!(!gui.quit_message.load(Ordering::Relaxed));
    // …while ticks leave the message in place.
    gui.quit_message.store(true, Ordering::Relaxed);
    let _task = SnakeGUI::update(&mut gui, Message::default());
    assert!(gui.quit_message.load(Ordering::Relaxed));
}
