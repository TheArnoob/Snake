use crate::*;
use bevy::asset::AssetApp;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::text::FontSize;
use snake_game::save::MemoryStorage;

/// Sends one non-repeat key press through the message queue and runs one
/// update (mirrors a real key press reaching `snake_keys`).
fn press_key(app: &mut App, key_code: KeyCode) {
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code,
            // key_code is matched first for named keys; the character is
            // only used by the typed-input fallback.
            logical_key: Key::Character(String::new().into()),
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();
}

////////////////////////////////////////////////////////////// Mesh asset drop (old AssetId-only pattern)
/// Old pattern: keep only an `AssetId`. Once no entity references the mesh,
/// bevy drops it and `get_strong_handle` fails — the game's panic.
#[test]
fn mesh_id_stale() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(AssetPlugin::default());
    app.init_asset::<Mesh>();

    let handle = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(Rectangle::new(48., 24.));
    let id = handle.id();
    drop(handle); // no strong references left

    app.update(); // track_assets processes the drop

    assert!(
        app.world_mut()
            .resource_mut::<Assets<Mesh>>()
            .get_strong_handle(id)
            .is_none()
    );
}

////////////////////////////////////////////////////////////// Rectangle entity reuse across sizes
#[derive(Resource, Default)]
struct TestCounter(u32);

fn draw_rect_test(
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
    mut entities: ResMut<Entities>,
    mut counter: ResMut<TestCounter>,
    rect_query: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial2d<ColorMaterial>,
            &mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    text_query: TextQuery<'_, '_, '_, '_, '_, '_, '_>,
) {
    let mut buffer = Vec::new();
    buffer.append(&mut entities.used_rects);
    entities.unused_rects.append(&mut buffer);

    let size = if counter.0.is_multiple_of(2) {
        (48usize, 24)
    } else {
        (49, 25)
    };
    counter.0 += 1;

    let mut frame = Frame {
        commands,
        meshes,
        materials,
        entities,
        rect_query,
        text_query,
    };
    frame.fill_rectangle(size, (0, 255, 0), (0, 0));
}

/// Alternating sizes reuse one entity with different meshes, so a size can be
/// unreferenced between frames. The old code panicked in `fill_rectangle`.
#[test]
fn rect_reuse() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(AssetPlugin::default());
    app.init_asset::<Mesh>();
    app.init_asset::<ColorMaterial>();
    app.init_resource::<Entities>();
    app.insert_resource(TestCounter(0));
    app.add_systems(Update, draw_rect_test);

    for _ in 0..6 {
        app.update();
    }

    let entities = app.world().resource::<Entities>();
    assert_eq!(entities.used_rects.len(), 1);
}

////////////////////////////////////////////////////////////// Text spawn position
fn draw_text_once(
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
    entities: ResMut<Entities>,
    rect_query: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial2d<ColorMaterial>,
            &mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    text_query: TextQuery<'_, '_, '_, '_, '_, '_, '_>,
) {
    let mut frame = Frame {
        commands,
        meshes,
        materials,
        entities,
        rect_query,
        text_query,
    };
    frame.draw_text("hi", (0, 255, 0), 100, 50, 25.);
}

/// A newly spawned text entity must be at the requested position on its first frame.
#[test]
fn text_spawn_pos() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(AssetPlugin::default());
    app.init_asset::<Mesh>();
    app.init_asset::<ColorMaterial>();
    app.init_resource::<Entities>();
    app.add_systems(Update, draw_text_once);

    app.update();

    let mut query = app.world_mut().query::<(&Transform, &Text2d)>();
    let (transform, text) = query
        .iter(app.world())
        .next()
        .expect("text entity was not spawned");
    assert_eq!(text.0, "hi");
    assert_eq!(
        transform.translation,
        Vec3::new(100. - X_EXTENT / 2., -(50.) + Y_EXTENT / 2., 0.)
    );
}

////////////////////////////////////////////////////////////// Text reuse size
#[derive(Resource)]
struct DrawArgs {
    text: String,
    size: f32,
}

fn draw_one(
    args: Res<DrawArgs>,
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
    mut entities: ResMut<Entities>,
    rect_query: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial2d<ColorMaterial>,
            &mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    text_query: TextQuery<'_, '_, '_, '_, '_, '_, '_>,
) {
    // Same recycling as `draw_frame`: everything used last frame is available again.
    let mut buffer = Vec::new();
    buffer.append(&mut entities.used_text);
    entities.unused_text.append(&mut buffer);

    let mut frame = Frame {
        commands,
        meshes,
        materials,
        entities,
        rect_query,
        text_query,
    };
    frame.draw_text(&args.text, (0, 255, 0), 10, 10, args.size);
}

/// A reused pooled text entity must pick up the new font size.
#[test]
fn text_reuse_size() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(AssetPlugin::default());
    app.init_asset::<Mesh>();
    app.init_asset::<ColorMaterial>();
    app.init_resource::<Entities>();
    app.insert_resource(DrawArgs {
        text: "aa".into(),
        size: 25.,
    });
    app.add_systems(Update, draw_one);

    // First frame spawns the entity at size 25 / 1.2.
    app.update();

    // Second frame reuses it with a different size.
    {
        let mut args = app.world_mut().resource_mut::<DrawArgs>();
        args.text = "bb".into();
        args.size = 10.;
    }
    app.update();

    let mut query = app.world_mut().query::<(&Text2d, &TextFont)>();
    // The pooled entity is reused, not a new one spawned.
    let count = query.iter(app.world()).count();
    assert_eq!(count, 1);
    let (text, font) = query.iter(app.world()).next().expect("no text entity");
    assert_eq!(text.0, "bb");
    assert_eq!(font.font_size, FontSize::Px(10. / 1.2));
}

////////////////////////////////////////////////////////////// Escape quits through the quit question
#[test]
fn escape_quits() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<AppExit>();
    app.add_message::<KeyboardInput>();
    app.init_resource::<GameWithMenuResource>();
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    // Escape on the main menu opens the quit question; Up highlights Yes
    // and Enter confirms — the key system then exits the app.
    press_key(&mut app, KeyCode::Escape);
    press_key(&mut app, KeyCode::ArrowUp);
    press_key(&mut app, KeyCode::Enter);
    assert_eq!(app.world().resource::<Messages<AppExit>>().len(), 1);
}

#[test]
fn escape_cancel_no_quit() {
    // The pause screen's exit question, opened and cancelled through the
    // real input flow: no quit is processed.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<AppExit>();
    app.add_message::<KeyboardInput>();
    app.init_resource::<GameWithMenuResource>();
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    press_key(&mut app, KeyCode::Enter); // start a game
    press_key(&mut app, KeyCode::Space); // pause
    press_key(&mut app, KeyCode::Escape); // "exit this run?" question
    press_key(&mut app, KeyCode::Escape); // cancel it
    assert_eq!(app.world().resource::<Messages<AppExit>>().len(), 0);
}

////////////////////////////////////////////////////////////// Stale preview pixels
/// A frame that draws fewer rectangles than the previous one must hide the
/// leftovers: hovering off a filled slot leaves no stale preview behind.
#[test]
fn stale_preview_hidden() {
    let mut gwm = GameWithMenu::default();
    gwm.attach_storage(Box::new(MemoryStorage::default()));
    gwm.enter_pressed(); // start a game from the main menu
    assert!(gwm.save("slot1").is_ok());

    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_plugins(AssetPlugin::default());
    app.init_asset::<Mesh>();
    app.init_asset::<ColorMaterial>();
    app.init_resource::<Entities>();
    app.init_resource::<QuitMessage>();
    app.insert_resource(GameWithMenuResource(gwm));
    app.add_systems(Update, draw_frame);

    // Frame 1: save screen with the cursor on filled slot 1 -> preview drawn.
    {
        let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
        gwm.0.space_pressed(); // pause
        gwm.0.enter_pressed(); // open the save screen
    }
    app.update();
    assert!(!app.world().resource::<Entities>().used_rects.is_empty());

    // Frame 2: cursor moves to empty slot 2 -> no preview, no rectangles.
    app.world_mut()
        .resource_mut::<GameWithMenuResource>()
        .0
        .down_pressed();
    app.update();

    let mut vis = app.world_mut().query::<(&Visibility, &Mesh2d)>();
    for (v, _) in vis.iter(app.world()) {
        assert!(matches!(*v, Visibility::Hidden));
    }
}

////////////////////////////////////////////////////////////// Quit message hides on input
/// After a confirmed quit the wasm quit message shows; any further key
/// input must hide it again. The confirming Enter itself keeps it.
#[test]
fn quit_message_hides_on_input() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<AppExit>();
    app.add_message::<KeyboardInput>();
    app.init_resource::<GameWithMenuResource>();
    app.insert_resource(QuitMessage(true));
    app.add_systems(Update, snake_keys);

    // A key press with nothing requested clears the message… (a neutral
    // key that does not change any game state, so part 2 starts fresh)
    press_key(&mut app, KeyCode::Tab);
    assert!(!app.world().resource::<QuitMessage>().0);

    // …while a confirmed quit fires, the quit branch wins over the clear
    // branch of the same event: re-show the message (as wasm would), open
    // the question directly, then confirm with a real Enter (native exits
    // the app and leaves the flag alone; wasm re-sets it).
    app.world_mut().resource_mut::<QuitMessage>().0 = true;
    {
        let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
        gwm.0.escape_pressed(); // quit question
        gwm.0.up_pressed(); // Yes
    }
    press_key(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<QuitMessage>().0);
}

////////////////////////////////////////////////////////////// Multi-char typed input
#[test]
fn multi_char_prompt() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<KeyboardInput>();
    app.insert_resource(GameWithMenuResource({
        let mut gwm = GameWithMenu::default();
        gwm.attach_storage(Box::new(MemoryStorage::default()));
        gwm
    }));
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    // Drive the real flow into a save-name prompt: start a game, pause,
    // open the save screen, select slot 1, Save -> Yes.
    {
        let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
        gwm.0.enter_pressed();
        gwm.0.space_pressed();
        gwm.0.enter_pressed();
        gwm.0.enter_pressed();
        gwm.0.right_pressed();
        gwm.0.enter_pressed();
        gwm.0.down_pressed();
        gwm.0.enter_pressed();
    }

    // A composed multi-character string feeds every character, not just
    // the first (dead keys / IME produce such events).
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code: KeyCode::KeyA,
            logical_key: Key::Character("ab".into()),
            state: ButtonState::Pressed,
            text: Some("ab".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();

    // Confirming the prompt saves slot 1 under the typed name.
    let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
    gwm.0.enter_pressed();
    assert_eq!(gwm.0.slot_names()[0].as_deref(), Some("ab"));
}

/// A repeat (OS auto-repeat) of a gameplay key must be swallowed: after
/// pausing with Space, repeat=true Space events must not resume the game.
#[test]
fn gameplay_repeat_suppressed() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<AppExit>();
    app.add_message::<KeyboardInput>();
    app.init_resource::<GameWithMenuResource>();
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    press_key(&mut app, KeyCode::Enter); // start a game

    let press_repeat = |app: &mut App, key_code: KeyCode, repeat: bool| {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(KeyboardInput {
                key_code,
                logical_key: Key::Space,
                state: ButtonState::Pressed,
                text: None,
                repeat,
                window: Entity::PLACEHOLDER,
            });
        app.update();
    };

    press_repeat(&mut app, KeyCode::Space, false); // pause
    press_repeat(&mut app, KeyCode::Space, true); // auto-repeat
    press_repeat(&mut app, KeyCode::Space, true); // more auto-repeat
    let gwm = app.world().resource::<GameWithMenuResource>();
    assert!(gwm.0.game().is_paused(), "a repeat Space resumed the game");
}

/// Held Backspace auto-repeats in the name prompt (text editing), while
/// gameplay keys stay suppressed — a repeat event deletes a second char.
#[test]
fn backspace_repeat_edits() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<KeyboardInput>();
    app.insert_resource(GameWithMenuResource({
        let mut gwm = GameWithMenu::default();
        gwm.attach_storage(Box::new(MemoryStorage::default()));
        gwm
    }));
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    // Drive the real flow into a save-name prompt (as above).
    {
        let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
        gwm.0.enter_pressed();
        gwm.0.space_pressed();
        gwm.0.enter_pressed();
        gwm.0.enter_pressed();
        gwm.0.right_pressed();
        gwm.0.enter_pressed();
        gwm.0.down_pressed();
        gwm.0.enter_pressed();
    }

    let queue = |app: &mut App, key_code: KeyCode, typed: &str, repeat: bool| {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(KeyboardInput {
                key_code,
                logical_key: Key::Character(typed.into()),
                state: ButtonState::Pressed,
                text: None,
                repeat,
                window: Entity::PLACEHOLDER,
            });
        app.update();
    };

    queue(&mut app, KeyCode::KeyA, "a", false); // prompt: "a"
    queue(&mut app, KeyCode::Backspace, "", true); // held Backspace repeat #1
    queue(&mut app, KeyCode::Backspace, "", true); // repeat #2: prompt empty

    // Retype and confirm: the save lands under the typed name.
    queue(&mut app, KeyCode::KeyB, "b", false); // prompt: "b"
    let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
    gwm.0.enter_pressed();
    assert_eq!(gwm.0.slot_names()[0].as_deref(), Some("b"));
}

/// WASD letters are menu-navigation aliases OUTSIDE prompts, so a held
/// letter there must NOT machine-gun the menu cursor (the text-repeat
/// exemption only applies while a name prompt is open — same behavior as
/// the iced held-key guard). With a prompt open, repeats still type.
#[test]
fn menu_letter_repeat_suppressed() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_message::<KeyboardInput>();
    app.insert_resource(GameWithMenuResource({
        let mut gwm = GameWithMenu::default();
        gwm.attach_storage(Box::new(MemoryStorage::default()));
        gwm
    }));
    app.init_resource::<QuitMessage>();
    app.add_systems(Update, snake_keys);

    let queue = |app: &mut App, key_code: KeyCode, typed: &str, repeat: bool| {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(KeyboardInput {
                key_code,
                logical_key: Key::Character(typed.into()),
                state: ButtonState::Pressed,
                text: None,
                repeat,
                window: Entity::PLACEHOLDER,
            });
        app.update();
    };

    // Main menu: a repeat 'w' (alias of ArrowUp) must not move the cursor.
    let before = app
        .world()
        .resource::<GameWithMenuResource>()
        .0
        .menu()
        .selected_option();
    queue(&mut app, KeyCode::KeyW, "w", true);
    let after = app
        .world()
        .resource::<GameWithMenuResource>()
        .0
        .menu()
        .selected_option();
    assert_eq!(after, before, "a repeat letter machine-gunned the menu");

    // With a prompt open (driven by the real flow), repeats type — the
    // whole point of the text exemption. Two repeat 'a's must land both.
    {
        let mut gwm = app.world_mut().resource_mut::<GameWithMenuResource>();
        gwm.0.enter_pressed();
        gwm.0.space_pressed();
        gwm.0.enter_pressed();
        gwm.0.enter_pressed();
        gwm.0.right_pressed();
        gwm.0.enter_pressed();
        gwm.0.down_pressed();
        gwm.0.enter_pressed();
    }
    queue(&mut app, KeyCode::KeyA, "a", true);
    queue(&mut app, KeyCode::KeyA, "a", true);
    queue(&mut app, KeyCode::Enter, "", false);
    let gwm = app.world().resource::<GameWithMenuResource>();
    assert_eq!(gwm.0.slot_names()[0].as_deref(), Some("aa"));
}
