use iced::keyboard::{Event as KeyboardEvent, Key, Location, Modifiers};
use iced::keyboard::key::{Named, NativeCode, Physical};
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
    fn draw_text(
        &mut self,
        text: &str,
        color_rgb: (u8, u8, u8),
        _x: usize,
        _y: usize,
        _size: f32,
    ) {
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

/// Sends a synthetic key-press event through the canvas program.
fn press_key(gui: &SnakeGUI, key: Key) -> canvas::event::Status {
    let mut state = ();
    let (status, _): (canvas::event::Status, Option<()>) = <SnakeGUI as Program<()>>::update(
        gui,
        &mut state,
        CanvasEvent::Keyboard(KeyboardEvent::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Unidentified(NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::default(),
            text: None,
        }),
        Rectangle::new(Point::ORIGIN, Size::new(1220., 620.)),
        Cursor::default(),
    );
    status
}

/// Draws the current state into a recording frame and returns its texts.
fn drawn_texts(gui: &SnakeGUI) -> Vec<(String, (u8, u8, u8))> {
    let mut frame = RecordingFrame { width: 1220, height: 620, texts: Vec::new() };
    gui.game_with_menu.lock().expect("Poisoned").draw(&mut frame);
    frame.texts
}

////////////////////////////////////////////////////////////// Message default
#[test]
fn message_default_is_tick() {
    let message = Message::default();
    assert!(matches!(message, Message::Tick(_)));
}

////////////////////////////////////////////////////////////// Close message
#[test]
fn close_message_does_not_panic() {
    let mut gui = SnakeGUI::default();
    // Must not call process::exit; it returns a graceful window-close task.
    let _task = SnakeGUI::update(&mut gui, Message::Close);
}

////////////////////////////////////////////////////////////// Menu navigation
#[test]
fn menu_navigation_highlights_the_selected_option() {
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
fn enter_from_menu_starts_the_game() {
    let gui = SnakeGUI::default();

    press_key(&gui, Key::Named(Named::Enter));

    // The in-game HUD is drawn and the menu is gone.
    let texts = drawn_texts(&gui);
    assert!(texts.iter().any(|(text, _)| text.starts_with("Your score")));
    assert!(!texts.iter().any(|(text, _)| text == "New Game"));
}

////////////////////////////////////////////////////////////// Key capture status
#[test]
fn arrow_keys_captured_other_keys_ignored() {
    let gui = SnakeGUI::default();

    assert_eq!(
        press_key(&gui, Key::Named(Named::ArrowUp)),
        canvas::event::Status::Captured
    );
    assert_eq!(
        press_key(&gui, Key::Character("a".into())),
        canvas::event::Status::Ignored
    );
}
