use iced::event;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::task::Task;
use iced::widget::canvas::Action;
use iced::widget::canvas::{Frame, Geometry, Text};
use iced::{Color, Point, window};
use iced::{Element, Fill, Font, Pixels, Rectangle, Renderer, Size, Subscription, Theme};
use snake_game::game_with_menu::{GameWithMenu, TEXT_MENU, TEXT_SMALL};
use snake_game::traits::DrawableOn;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

/// The iced version for the debug watermark. Bump alongside the dependency:
/// iced 0.14 removed the F12 overlay that displayed it automatically
/// (HANDOFF gotcha — the watermark replaces that overlay).
const ICED_VERSION: &str = "0.14";

#[cfg(test)]
mod tests;

pub fn main() -> iced::Result {
    // On wasm32, std::time::SystemTime::now() panics (unsupported on the
    // platform), so log without timestamps there; natively we keep them.
    #[cfg(target_family = "wasm")]
    {
        // Panics surface in the console (otherwise they abort silently) and
        // tracing (ours + wgpu's via the log bridge) goes to the console.
        console_error_panic_hook::set_once();
        tracing_log::LogTracer::init();
        tracing_wasm::set_as_global_default();
    }
    #[cfg(not(target_family = "wasm"))]
    tracing_subscriber::fmt().init();
    // Load the same font the bevy frontend uses. iced only ships an icon
    // font plus Fira Sans *Regular* on wasm, and text is requested in Bold:
    // without an exact weight match cosmic-text falls back to the icon font,
    // whose Latin glyphs are .notdef — everything renders invisibly.
    // The boot closure now builds the initial state; the title moved from
    // the boot call into its own builder method in iced 0.14.
    iced::application(SnakeGUI::default, SnakeGUI::update, SnakeGUI::view)
        .title("Snake by Arnold Afach")
        .font(include_bytes!("../snake-bevy/fonts/FiraSans-Bold.ttf"))
        .subscription(SnakeGUI::subscription)
        .theme(SnakeGUI::theme)
        .run()
}

struct SnakeGUI {
    system_cache: iced::widget::canvas::Cache,
    game_with_menu: Arc<Mutex<GameWithMenu>>,
    /// Set after a confirmed quit on wasm (tabs cannot close themselves);
    /// the canvas then shows a message instead of the window closing. An
    /// atomic because the canvas event handler mutates it through `&self`.
    /// Any handled key input clears it again.
    quit_message: AtomicBool,
    /// Keys currently held down. OS auto-repeat fires extra `KeyPressed`
    /// events for a held key and iced exposes no repeat flag, so repeats
    /// are detected as presses of an already-held key and swallowed
    /// (holding Space no longer machine-guns the pause toggle).
    held_keys: RefCell<Vec<Key>>,
    /// Redraws counted within the current one-second window (see the Tick
    /// arm in `update`) for the debug watermark.
    frames: Cell<u32>,
    /// Redraw rate computed from the last completed one-second window.
    fps: Cell<u32>,
    /// Start of the current fps counting window (`None` until the first tick).
    fps_window: Cell<Option<Instant>>,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Tick(Instant),
    Unfocused,
}

impl Default for Message {
    fn default() -> Self {
        Message::Tick(Instant::now())
    }
}

/// The task that gracefully closes the window. Never built for wasm: a tab
/// cannot be closed programmatically there (see `handle_quit`).
#[cfg(not(target_family = "wasm"))]
fn close_window() -> Task<Message> {
    // In iced 0.14, `Task::and_then` on an `Option`-yielding task flattens:
    // the closure receives the `Id` directly (and is skipped when `None`).
    window::oldest().and_then(window::close)
}

/// The iced 0.14 equivalent of the old `(Status::Captured, Some(msg))` pair:
/// publish the message (which also requests a redraw) and stop event
/// bubbling so no other widget acts on the key.
fn handled<T: Default>() -> Option<Action<T>> {
    Some(Action::publish(T::default()).and_capture())
}

impl SnakeGUI {
    /// Reacts to a confirmed quit: natively the window closes; a wasm tab
    /// cannot close itself, so the canvas shows a message telling the user
    /// to close it themselves.
    fn handle_quit(&mut self, quit: bool) -> Task<Message> {
        if !quit {
            return Task::none();
        }
        #[cfg(target_family = "wasm")]
        {
            self.quit_message.store(true, Ordering::Relaxed);
            // The message itself must show up: redraw once.
            self.system_cache.clear();
            return Task::none();
        }
        #[cfg(not(target_family = "wasm"))]
        close_window()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick(now) => {
                // One-second fps window for the debug watermark: every Tick
                // is one rendered frame. The tick that closes a window
                // commits the previous window's count and opens the new
                // window with itself as the first frame (commit before
                // counting, else the closing tick is counted into the
                // window it ends after).
                match self.fps_window.get() {
                    None => {
                        self.frames.set(1);
                        self.fps_window.set(Some(now));
                    }
                    Some(start) if now.duration_since(start) >= Duration::from_secs(1) => {
                        self.fps.set(self.frames.get());
                        self.frames.set(1);
                        self.fps_window.set(Some(now));
                    }
                    Some(_) => {
                        self.frames.set(self.frames.get() + 1);
                    }
                }
                let mut game = self.game_with_menu.lock().expect("Poisoned");
                game.update(now);
                let dirty = game.take_dirty();
                let quit = game.take_quit_requested();
                drop(game);
                // Redraw only when the picture changed: a logic step or an
                // input. Idle frames reuse the cached canvas geometry.
                if dirty {
                    self.system_cache.clear();
                }
                self.handle_quit(quit)
            }
            Message::Unfocused => {
                // The window lost focus: a held key's release may never
                // arrive (alt-tabbing mid-press would strand it in
                // `held_keys` and swallow the key's next press as a
                // phantom repeat). Focus loss ends every hold.
                self.held_keys.borrow_mut().clear();
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        iced::widget::canvas(self).width(Fill).height(Fill).into()
    }

    fn theme(&self) -> Theme {
        Theme::Moonfly
    }

    fn subscription(&self) -> Subscription<Message> {
        // Escape needs no app-level listener: the canvas handler sees every
        // key (iced forwards keyboard events to the canvas unconditionally),
        // so Escape flows through the same repeat-guarded path as the rest.
        Subscription::batch([
            window::frames().map(Message::Tick),
            // Focus loss can strand a held key (its release never arrives —
            // see `Message::Unfocused`).
            event::listen_with(|event, _status, _window| match event {
                iced::event::Event::Window(window::Event::Unfocused) => Some(Message::Unfocused),
                _ => None,
            }),
        ])
    }
}

struct IcedFrame<'a>(&'a mut Frame<Renderer>);

impl DrawableOn for IcedFrame<'_> {
    fn draw_text(&mut self, text: &str, color: (u8, u8, u8), x: usize, y: usize, size: f32) {
        let color = Color::from_rgb8(color.0, color.1, color.2);
        let text = Text {
            content: text.to_string(),
            position: Point {
                x: x as f32,
                y: y as f32,
            },
            // Never wrap: menu/board text is positioned, not flowed.
            max_width: f32::INFINITY,
            color,
            size: Pixels(size),
            // Scale the line box with the font size; a fixed pixel line
            // height squishes/offsets the larger text sizes.
            line_height: iced::widget::text::LineHeight::Relative(1.3),
            font: Font {
                family: iced::font::Family::SansSerif,
                // Must match the loaded Fira Sans Bold exactly (weight 700);
                // any other weight misses the exact-match lookup and falls
                // back to the icon font, which has no Latin glyphs.
                weight: iced::font::Weight::Bold,
                stretch: iced::font::Stretch::Normal,
                style: iced::font::Style::Normal,
            },
            // 0.14 renamed the alignment fields and widened the horizontal
            // one from `alignment::Horizontal` to `text::Alignment`.
            align_x: iced::widget::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            shaping: iced::widget::text::Shaping::Basic,
        };
        self.0.fill_text(text);
    }

    fn height(&self) -> usize {
        self.0.height() as usize
    }

    fn width(&self) -> usize {
        self.0.width() as usize
    }

    fn fill_rectangle(
        &mut self,
        size: (usize, usize),
        color_rgb: (u8, u8, u8),
        top_left: (usize, usize),
    ) {
        self.0.fill_rectangle(
            Point {
                x: top_left.0 as f32,
                y: top_left.1 as f32,
            },
            Size {
                width: size.0 as f32,
                height: size.1 as f32,
            },
            Color::from_rgb8(color_rgb.0, color_rgb.1, color_rgb.2),
        );
    }
}

impl<T: Default> iced::widget::canvas::Program<T> for SnakeGUI {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let my_snake = self.system_cache.draw(renderer, bounds.size(), |frame| {
            self.game_with_menu
                .lock()
                .expect("Poisoned")
                .draw(&mut IcedFrame(frame));
            // Shown after a confirmed quit on wasm: a tab cannot close
            // itself, so the user closes it (the message never shows
            // natively, where the window just closes). Placed in the lower
            // quarter: the centered screens (menu options, hints) never
            // reach there.
            if self.quit_message.load(Ordering::Relaxed) {
                let (x, y) = (frame.width() as usize / 2, frame.height() as usize * 3 / 4);
                IcedFrame(frame).draw_text(
                    "Close the tab to close the game",
                    (230, 230, 230),
                    x,
                    y,
                    TEXT_MENU as f32,
                );
            }
            // The debug watermark: version + redraw rate, bottom center.
            // Replaces the F12 metrics overlay that iced 0.14 removed (a
            // permanent fixture per the HANDOFF decision). Drawn last so
            // nothing covers it, at the shared TEXT_SMALL size.
            let (w, h) = (frame.width(), frame.height());
            IcedFrame(frame).draw_text(
                &format!("iced {ICED_VERSION} \u{b7} {} fps", self.fps.get()),
                (110, 110, 110),
                w as usize / 2,
                h as usize - 12,
                TEXT_SMALL as f32,
            );
        });

        vec![my_snake]
    }

    fn update(
        &self,
        _state: &mut Self::State,
        event: &iced::Event,
        _bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Option<Action<T>> {
        // 0.14 merged the old (Status, Option<Message>) pair into a single
        // `Option<Action<T>>`: `publish(..).and_capture()` replaces a handled
        // event, `Action::capture()` a swallowed one, `None` an ignored one.
        match event {
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) => {
                // OS auto-repeat: only text editing benefits from
                // repeats (holding Backspace deletes steadily, held
                // letters type steadily) — a press of an already-held
                // gameplay key is a repeat and is swallowed. The text
                // exemption only holds while a name prompt is open: the
                // same keys are WASD menu aliases outside prompts, and a
                // held letter there would machine-gun the menu cursor.
                let is_text = matches!(key, Key::Character(_) | Key::Named(Named::Backspace));
                if self.held_keys.borrow().contains(key) {
                    let prompt_open = {
                        let game = self.game_with_menu.lock().expect("Poisoned");
                        game.name_prompt_buffer().is_some()
                    };
                    if !is_text || !prompt_open {
                        return Some(Action::capture());
                    }
                } else {
                    self.held_keys.borrow_mut().push(key.clone());
                }
                let mut game_with_menu = self.game_with_menu.lock().expect("Poisoned");
                let action = match key {
                    Key::Named(Named::ArrowUp) => {
                        game_with_menu.up_pressed();
                        handled()
                    }
                    Key::Named(Named::ArrowDown) => {
                        game_with_menu.down_pressed();
                        handled()
                    }
                    Key::Named(Named::ArrowLeft) => {
                        game_with_menu.left_pressed();
                        handled()
                    }
                    Key::Named(Named::ArrowRight) => {
                        game_with_menu.right_pressed();
                        handled()
                    }
                    Key::Named(Named::Space) => {
                        game_with_menu.space_pressed();
                        handled()
                    }
                    Key::Named(Named::Enter) => {
                        game_with_menu.enter_pressed();
                        handled()
                    }
                    Key::Named(Named::Backspace) => {
                        game_with_menu.backspace_pressed();
                        handled()
                    }
                    // Escape goes back one screen (and opens the quit
                    // question on the main menu); it never quits directly.
                    // Same path as every other key: the repeat guard above
                    // applies, and the published Tick pass does the
                    // cache-clearing and quit handling.
                    Key::Named(Named::Escape) => {
                        game_with_menu.escape_pressed();
                        handled()
                    }
                    // Typed characters feed the save-name prompt; the game
                    // ignores them when no prompt is open. Feed every
                    // character: dead keys / IME can compose multi-char
                    // strings; the prompt filters and caps them.
                    Key::Character(text) => {
                        for c in text.chars() {
                            game_with_menu.input_char(c);
                        }
                        handled()
                    }
                    // The only unhandled keys are ones the game does not
                    // use (e.g. T, F5); ignoring them changes nothing.
                    _ => None,
                };
                if action.is_some() {
                    // A handled key changes the picture (the game marks
                    // itself dirty, so the next tick redraws) and leaves
                    // the quit-message state. Ignored keys change nothing:
                    // clearing the flag without a redraw would strand the
                    // message on screen.
                    self.quit_message.store(false, Ordering::Relaxed);
                }
                action
            }
            iced::Event::Keyboard(iced::keyboard::Event::KeyReleased { key, .. }) => {
                // The key is up again: a later press of it is a new
                // action, not an auto-repeat.
                self.held_keys.borrow_mut().retain(|held| held != key);
                None
            }
            // Mouse, touch, window, and IME events change nothing here.
            _ => None,
        }
    }
}

impl Default for SnakeGUI {
    fn default() -> Self {
        // Attach the save/load backend once at startup (mirrors bevy): files
        // next to the executable natively, localStorage on wasm.
        let mut game_with_menu = GameWithMenu::default();
        #[cfg(not(target_family = "wasm"))]
        game_with_menu.attach_storage(Box::new(snake_game::save::FileStorage::new()));
        #[cfg(target_family = "wasm")]
        game_with_menu.attach_storage(Box::new(snake_game::save::BrowserStorage::default()));
        Self {
            system_cache: Default::default(),
            game_with_menu: Arc::new(Mutex::new(game_with_menu)),
            quit_message: AtomicBool::new(false),
            held_keys: RefCell::default(),
            frames: Cell::new(0),
            fps: Cell::new(0),
            fps_window: Cell::new(None),
        }
    }
}

/// Test-only seam: like [`Default`], but with an in-memory backend, so
/// tests neither touch real save files nor race other tests over them.
#[cfg(test)]
impl SnakeGUI {
    pub fn for_tests() -> Self {
        let mut game_with_menu = GameWithMenu::default();
        game_with_menu.attach_storage(Box::new(snake_game::save::MemoryStorage::default()));
        Self {
            system_cache: Default::default(),
            game_with_menu: Arc::new(Mutex::new(game_with_menu)),
            quit_message: AtomicBool::new(false),
            held_keys: RefCell::default(),
            frames: Cell::new(0),
            fps: Cell::new(0),
            fps_window: Cell::new(None),
        }
    }
}
