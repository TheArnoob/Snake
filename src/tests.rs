use iced::keyboard::key::{Named, NativeCode, Physical};
use iced::keyboard::{Event as KeyboardEvent, Key, Location, Modifiers};
use iced::mouse::Cursor;
use iced::widget::canvas::{Action, Program};
use iced::{Event as IcedEvent, Point, Rectangle, Size};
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
fn press_key(gui: &SnakeGUI, key: Key) -> bool {
    let mut state = ();
    let pressed = IcedEvent::Keyboard(KeyboardEvent::KeyPressed {
        key: key.clone(),
        modified_key: key.clone(),
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::default(),
        text: None,
        repeat: false,
    });
    let released = IcedEvent::Keyboard(KeyboardEvent::KeyReleased {
        key: key.clone(),
        modified_key: key.clone(),
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::default(),
    });
    // The release is ALWAYS sent (a real key press ends): returning on the
    // press alone would strand the key in `held_keys` and turn later presses
    // of the same key into phantom repeats.
    let mut captured = false;
    for event in [pressed, released] {
        let action: Option<Action<()>> = <SnakeGUI as Program<()>>::update(
            gui,
            &mut state,
            &event,
            Rectangle::new(Point::ORIGIN, Size::new(1220., 620.)),
            Cursor::default(),
        );
        if let Some(status) = action.map(Action::into_inner) {
            captured = status.2 == iced::event::Status::Captured;
        }
    }
    captured
}

/// Sends a key-press through the canvas program **without a release**
/// (simulates holding a key down, so the next press is an auto-repeat).
fn raw_press(gui: &SnakeGUI, key: &Key) {
    let event = IcedEvent::Keyboard(KeyboardEvent::KeyPressed {
        key: key.clone(),
        modified_key: key.clone(),
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: Location::Standard,
        modifiers: Modifiers::default(),
        text: None,
        // The repeat guard is held-key based (matches the old 0.13 test
        // semantics): a second `raw_press` of a non-text key is swallowed
        // because the key is still in `held_keys`, no `repeat` flag needed.
        repeat: false,
    });
    let _: Option<Action<()>> = <SnakeGUI as Program<()>>::update(
        gui,
        &mut (),
        &event,
        Rectangle::new(Point::ORIGIN, Size::new(1220., 620.)),
        Cursor::default(),
    );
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
    let gui = SnakeGUI::default();
    // Escape on the main menu opens the quit question; no panic, no close.
    press_key(&gui, Key::Named(Named::Escape));
}

#[test]
fn escape_quit_question() {
    let gui = SnakeGUI::default();

    // Escape opens the quit question on the main menu (canvas key path).
    press_key(&gui, Key::Named(Named::Escape));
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

/// Holding Escape fires OS auto-repeat presses. Only the first one may
/// reach the game: the quit question stays open instead of toggling.
#[test]
fn escape_repeat_swallowed() {
    let gui = SnakeGUI::default();
    let escape = Key::Named(Named::Escape);

    // Two presses with no release in between = a held key auto-repeating.
    // Only the first may reach the game.
    raw_press(&gui, &escape);
    raw_press(&gui, &escape);

    let texts = drawn_texts(&gui);
    assert!(
        texts
            .iter()
            .any(|(text, _)| text == "Are you sure you want to quit?"),
        "repeat Escape closed the quit question"
    );
}

/// Losing focus mid-press strands the held key (its release never
/// arrives): the unfocus message must clear it, so the key's next press
/// is a fresh action instead of a swallowed "repeat".
#[test]
fn unfocus_clears_held_keys() {
    let mut gui = SnakeGUI::default();
    let escape = Key::Named(Named::Escape);
    let question_shown = |gui: &SnakeGUI| {
        drawn_texts(gui)
            .iter()
            .any(|(text, _)| text == "Are you sure you want to quit?")
    };

    // Hold Escape: the press opens the quit question, the repeat is
    // swallowed (see escape_repeat_swallowed).
    raw_press(&gui, &escape);
    raw_press(&gui, &escape);
    assert!(question_shown(&gui));

    // Alt-tab: the key is stranded as "held"; the unfocus clears it…
    let _task = SnakeGUI::update(&mut gui, Message::Unfocused);

    // …so this press is fresh: it cancels the quit question.
    raw_press(&gui, &escape);
    assert!(!question_shown(&gui));
}

/// Held Backspace auto-repeats in the name prompt (text editing keeps its
/// repeat), while gameplay keys stay suppressed — see escape_repeat_swallowed.
#[test]
fn text_repeat_allowed() {
    let gui = SnakeGUI::for_tests();
    // Drive the real flow into a save-name prompt: start a game, pause,
    // open the save screen, select slot 1, Save -> Yes.
    for key in [
        Named::Enter,
        Named::Space,
        Named::Enter,
        Named::Enter,
        Named::ArrowRight,
        Named::Enter,
        Named::ArrowDown,
        Named::Enter,
    ] {
        press_key(&gui, Key::Named(key));
    }
    press_key(&gui, Key::Character("a".into()));

    // Held Backspace: two presses, no release — both must delete.
    raw_press(&gui, &Key::Named(Named::Backspace));
    raw_press(&gui, &Key::Named(Named::Backspace));

    press_key(&gui, Key::Character("b".into()));
    press_key(&gui, Key::Named(Named::Enter));
    let game = gui.game_with_menu.lock().expect("Poisoned");
    assert_eq!(game.slot_names()[0].as_deref(), Some("b"));
}

////////////////////////////////////////////////////////////// Menu navigation
/// Held letters are WASD menu aliases outside prompts: their auto-repeat
/// must not machine-gun the main-menu cursor (the text-repeat exemption is
/// prompt-scoped — mirrors the bevy `menu_letter_repeat_suppressed`).
#[test]
fn menu_letter_repeat_suppressed() {
    let gui = SnakeGUI::for_tests();
    // Hold 'w' (the ArrowUp alias): the first press legitimately steps the
    // main-menu cursor; the auto-repeat that follows must be swallowed.
    raw_press(&gui, &Key::Character("w".into()));
    let after_press = gui
        .game_with_menu
        .lock()
        .expect("Poisoned")
        .menu()
        .selected_option();
    raw_press(&gui, &Key::Character("w".into()));
    let after_repeat = gui
        .game_with_menu
        .lock()
        .expect("Poisoned")
        .menu()
        .selected_option();
    assert_eq!(
        after_repeat, after_press,
        "a repeat letter machine-gunned the menu"
    );

    // With a prompt open the same hold types every repeat: step the cursor
    // back to New Game ('s' wraps from Load game), drive the real save flow,
    // hold 'a' twice (both must land), confirm — the save is named "aa".
    press_key(&gui, Key::Character("s".into()));
    for key in [
        Named::Enter,
        Named::Space,
        Named::Enter,
        Named::Enter,
        Named::ArrowRight,
        Named::Enter,
        Named::ArrowDown,
        Named::Enter,
    ] {
        press_key(&gui, Key::Named(key));
    }
    raw_press(&gui, &Key::Character("a".into()));
    raw_press(&gui, &Key::Character("a".into()));
    press_key(&gui, Key::Named(Named::Enter));
    let game = gui.game_with_menu.lock().expect("Poisoned");
    assert_eq!(game.slot_names()[0].as_deref(), Some("aa"));
}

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

    assert!(press_key(&gui, Key::Named(Named::ArrowUp)));
    // Typed characters are captured: they feed the save-name prompt (the
    // game ignores them while no prompt is open).
    assert!(press_key(&gui, Key::Character("a".into())));
}

////////////////////////////////////////////////////////////// Multi-char typed input
#[test]
fn multi_char_prompt() {
    let gui = SnakeGUI::for_tests();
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
    let gui = SnakeGUI::for_tests();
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
    // …as does Escape (canvas key path)…
    gui.quit_message.store(true, Ordering::Relaxed);
    press_key(&gui, Key::Named(Named::Escape));
    assert!(!gui.quit_message.load(Ordering::Relaxed));
    // …while ticks leave the message in place.
    gui.quit_message.store(true, Ordering::Relaxed);
    let _task = SnakeGUI::update(&mut gui, Message::default());
    assert!(gui.quit_message.load(Ordering::Relaxed));
}

////////////////////////////////////////////////////////////// FPS watermark
/// The watermark counts rendered frames (one Tick each) in one-second
/// windows: after ~1.2 s of evenly spaced ticks the committed rate must
/// equal the per-second tick count, and the next window restarts from 1.
#[test]
fn watermark_fps_counts_one_second_windows() {
    use std::thread::sleep;
    use std::time::Duration;
    use web_time::Instant;

    let mut gui = SnakeGUI::for_tests();
    // Two full windows: 10 ticks/s, so each window commits fps = 10.
    for _ in 0..2 {
        for _ in 0..10 {
            let _task = SnakeGUI::update(&mut gui, Message::Tick(Instant::now()));
            sleep(Duration::from_millis(100));
        }
    }
    assert_eq!(gui.fps.get(), 10);
    // The next window is already counting (sleep drift means it may or may
    // not have closed again, so only the count-in-progress is asserted).
    assert!(gui.frames.get() >= 1);
}
