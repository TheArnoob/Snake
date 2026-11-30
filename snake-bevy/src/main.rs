use bevy::platform::time::Instant;
use std::collections::BTreeMap;

use bevy::{
    asset::load_internal_binary_asset,
    camera::{OrthographicProjection, Projection, ScalingMode},
    ecs::message::MessageReader,
    input::{
        ButtonState,
        common_conditions::input_just_pressed,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    sprite::Text2dShadow,
};

use snake_game::{game_with_menu::GameWithMenu, traits::DrawableOn};

#[cfg(test)]
mod tests;

// No `Debug` derive: the storage backend inside is a trait object.
#[derive(bevy::prelude::Resource, Default)]
struct GameWithMenuResource(GameWithMenu);

/// Set after a confirmed quit on wasm (tabs cannot close themselves); the
/// frame then draws a message telling the user to close the tab.
#[derive(Resource, Default)]
struct QuitMessage(bool);

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    app.init_resource::<GameWithMenuResource>();

    app.init_resource::<Entities>();

    app.init_resource::<QuitMessage>();

    app.add_systems(Startup, (setup, attach_storage))
        .add_systems(
            Update,
            snake_space_pressed.run_if(input_just_pressed(KeyCode::Space)),
        )
        .add_systems(Update, (update_time, draw_frame).chain())
        .add_systems(
            Update,
            snake_left_pressed.run_if(input_just_pressed(KeyCode::ArrowLeft)),
        )
        .add_systems(
            Update,
            snake_right_pressed.run_if(input_just_pressed(KeyCode::ArrowRight)),
        )
        .add_systems(
            Update,
            snake_up_pressed.run_if(input_just_pressed(KeyCode::ArrowUp)),
        )
        .add_systems(
            Update,
            snake_down_pressed.run_if(input_just_pressed(KeyCode::ArrowDown)),
        )
        .add_systems(
            Update,
            snake_enter_pressed.run_if(input_just_pressed(KeyCode::Enter)),
        )
        .add_systems(
            Update,
            snake_escape_pressed.run_if(input_just_pressed(KeyCode::Escape)),
        )
        .add_systems(Update, snake_handle_quit)
        .add_systems(Update, snake_text_input);
    load_internal_binary_asset!(
        app,
        Handle::default(),
        "../fonts/FiraSans-Bold.ttf",
        |bytes: &[u8], _path: String| { Font::try_from_bytes(bytes.to_vec()).unwrap() }
    );

    app.run();
}

const X_EXTENT: f32 = 1220.;
const Y_EXTENT: f32 = 610.;

/// Attaches the save/load backend once at startup. Native builds save to
/// files next to the executable; wasm builds use browser download/upload.
fn attach_storage(mut game_with_menu: ResMut<GameWithMenuResource>) {
    #[cfg(not(target_family = "wasm"))]
    game_with_menu
        .0
        .attach_storage(Box::new(snake_game::save::FileStorage::new()));
    #[cfg(target_family = "wasm")]
    game_with_menu
        .0
        .attach_storage(Box::new(snake_game::save::BrowserStorage::default()));
}

fn setup(mut commands: Commands) {
    // The board is drawn in a fixed X_EXTENT × Y_EXTENT world region centered
    // at the origin. Size the camera projection to exactly that region so the
    // board always fills the screen (stretched if the window aspect differs).
    let projection = Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::Fixed {
            width: X_EXTENT,
            height: Y_EXTENT,
        },
        ..OrthographicProjection::default_2d()
    });
    commands.spawn((Camera2d, projection));
}

fn snake_space_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.space_pressed();
}

fn snake_enter_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.enter_pressed();
}

fn snake_left_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.left_pressed();
}

fn snake_right_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.right_pressed();
}

fn snake_up_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.up_pressed();
}

fn snake_down_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.down_pressed();
}

/// Escape goes back one screen (handled in the game); it never quits
/// directly.
fn snake_escape_pressed(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.escape_pressed();
}

/// Quits the app when the user confirmed the quit question on the main
/// menu. A wasm tab cannot be closed programmatically, so there the message
/// is shown instead.
fn snake_handle_quit(
    mut game_with_menu: ResMut<GameWithMenuResource>,
    #[cfg(not(target_family = "wasm"))] mut app_exit: MessageWriter<AppExit>,
    #[cfg(target_family = "wasm")] mut quit_message: ResMut<QuitMessage>,
) {
    if game_with_menu.0.take_quit_requested() {
        #[cfg(not(target_family = "wasm"))]
        {
            app_exit.write(AppExit::Success);
        }
        #[cfg(target_family = "wasm")]
        {
            quit_message.0 = true;
        }
    }
}

/// Feeds typed characters into the save-name prompt. GameWithMenu ignores
/// characters when no prompt is open, so this can run every frame.
fn snake_text_input(
    mut events: MessageReader<KeyboardInput>,
    mut game_with_menu: ResMut<GameWithMenuResource>,
) {
    for event in events.read() {
        if event.state != ButtonState::Pressed || event.repeat {
            continue;
        }
        match &event.logical_key {
            // Layout-aware typed character (e.g. "a", "7", "_"). The prompt
            // itself filters out anything outside the save-name alphabet.
            Key::Character(text) => {
                if let Some(c) = text.chars().next() {
                    game_with_menu.0.input_char(c);
                }
            }
            _ if event.key_code == KeyCode::Backspace => {
                game_with_menu.0.backspace_pressed();
            }
            _ => (),
        }
    }
}

#[derive(Resource, Default)]
struct Entities {
    used_rects: Vec<Entity>,
    unused_rects: Vec<Entity>,
    // Strong handles are kept so bevy never drops these assets while the app
    // runs. Storing only AssetIds let meshes get dropped once no entity
    // displayed that size anymore, and made lookups panic.
    materials: BTreeMap<(u8, u8, u8), Handle<ColorMaterial>>,
    mesh_map: BTreeMap<(usize, usize), Handle<Mesh>>,
    unused_text: Vec<Entity>,
    used_text: Vec<Entity>,
}

// Each reference keeps its own lifetime parameter: bevy's system
// registration requires every elided lifetime in a system signature to stay
// distinct, so the queries below cannot share lifetimes with `commands`.
type TextQuery<'q, 's, 't, 'u, 'v, 'w, 'x> = Query<
    'q,
    's,
    (
        &'t mut Transform,
        &'u mut Visibility,
        &'v mut TextColor,
        &'w mut Text2d,
        &'x mut TextFont,
    ),
    Without<MeshMaterial2d<ColorMaterial>>,
>;

struct Frame<'a, 'b, 'c, 'd, 'e, 'f, 'g, 'h, 'i, 'j, 'k> {
    commands: Commands<'a, 'b>,
    meshes: ResMut<'a, Assets<Mesh>>,
    materials: ResMut<'a, Assets<ColorMaterial>>,
    entities: ResMut<'a, Entities>,
    rect_query: Query<
        'a,
        'b,
        (
            &'c mut Transform,
            &'d mut Visibility,
            &'e mut MeshMaterial2d<ColorMaterial>,
            &'j mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    text_query: TextQuery<'a, 'b, 'f, 'g, 'h, 'i, 'k>,
}

impl DrawableOn for Frame<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_> {
    fn draw_text(&mut self, text: &str, color_rgb: (u8, u8, u8), x: usize, y: usize, size: f32) {
        let text_x = (x as f32) - X_EXTENT / 2.;
        let text_y = -(y as f32) + Y_EXTENT / 2.;

        let text_z = 0f32;
        let text_color = TextColor(Color::linear_rgb(
            color_rgb.0 as f32 / 255.,
            color_rgb.1 as f32 / 255.,
            color_rgb.2 as f32 / 255.,
        ));

        match self.entities.unused_text.pop() {
            Some(t) => {
                let (mut transform, mut vis, mut color, mut text_comp, mut font) =
                    self.text_query.get_mut(t).expect("Cannot fail");
                transform.translation = Vec3::new(text_x, text_y, text_z);
                *vis = Visibility::Visible;
                *color = text_color;
                text_comp.0 = text.to_string();
                // Font size is only set when spawning, so it must be updated
                // here too: pooled entities get reused for texts of different sizes.
                font.font_size = size / 1.2;
                self.entities.used_text.push(t);
            }
            None => {
                let text_font: TextFont = TextFont {
                    font_size: size / 1.2,
                    ..Default::default()
                };

                let text_entity = self.commands.spawn((
                    Text2d::new(text.to_string()),
                    text_font,
                    Transform::from_xyz(text_x, text_y, text_z),
                    Text2dShadow::default(),
                    text_color,
                ));
                self.entities.used_text.push(text_entity.id());
            }
        }

        //   Going over all leftover text and then doing the following:
        self.entities.unused_text.iter().for_each(|entity| {
            //   Destructuring queries entity
            let (_transform, mut vis, _, _, _) =
                self.text_query.get_mut(*entity).expect("Cannot fail");
            //   Changing their visibility to invisible
            *vis = Visibility::Hidden;
        });
    }
    fn height(&self) -> usize {
        Y_EXTENT as usize
    }

    fn width(&self) -> usize {
        X_EXTENT as usize
    }

    fn fill_rectangle(
        &mut self,
        size: (usize, usize),
        color_rgb: (u8, u8, u8),
        top_left: (usize, usize),
    ) {
        //   Position xyz for rectangle. Bevy centers the mesh on its transform,
        //   so offset by half the size to make `top_left` a true top-left corner.
        let rect_x = (top_left.0 as f32) + (size.0 as f32) / 2. - X_EXTENT / 2.;
        let rect_y = -(top_left.1 as f32) - (size.1 as f32) / 2. + Y_EXTENT / 2.;
        let rect_z = 0.;
        //   Keep strong handles in the pool so bevy never drops these assets.
        let color_material_handle =
            (*self.entities.materials.entry(color_rgb).or_insert_with(|| {
                self.materials.add(Color::linear_rgb(
                    color_rgb.0 as f32 / 255.,
                    color_rgb.1 as f32 / 255.,
                    color_rgb.2 as f32 / 255.,
                ))
            }))
            .clone();

        let rectangle = (*self.entities.mesh_map.entry(size).or_insert_with(|| {
            self.meshes
                .add(Rectangle::new(size.0 as f32, size.1 as f32))
        }))
        .clone();

        match self.entities.unused_rects.pop() {
            Some(rect) => {
                let (mut transform, mut vis, mut color, mut mesh) =
                    self.rect_query.get_mut(rect).expect("Cannot fail");
                //   Changing the position to the desired position (See rect_x/y/z)
                transform.translation = Vec3::new(rect_x, rect_y, rect_z);
                //   Making the rectangle visible
                *vis = Visibility::Visible;
                *mesh = Mesh2d(rectangle);
                //   Changing the color the color_material_handle color
                *color = MeshMaterial2d(color_material_handle);
                //   Adding the drawn rectangle to the used list
                self.entities.used_rects.push(rect);
            }
            None => {
                let rectangle_entity = self.commands.spawn((
                    MeshMaterial2d(color_material_handle),
                    Visibility::Visible,
                    Transform::from_xyz(rect_x, rect_y, rect_z),
                    Mesh2d(rectangle),
                ));

                //   Adding the drawn rectangle to the used list
                self.entities.used_rects.push(rectangle_entity.id());
            }
        }

        //   Going over all leftover rectangles and then doing the following:
        self.entities.unused_rects.iter().for_each(|entity| {
            //   Destructuring queries entity
            let (_transform, mut vis, _, _) =
                self.rect_query.get_mut(*entity).expect("Cannot fail");
            //   Changing their visibility to invisible
            *vis = Visibility::Hidden;
        });
    }
}

fn update_time(mut game_with_menu: ResMut<GameWithMenuResource>) {
    game_with_menu.0.update(Instant::now());
}
// The pooled queries and resources need one parameter each; the extra
// QuitMessage puts this just over clippy's default limit.
#[allow(clippy::too_many_arguments)]
fn draw_frame(
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
    mut entities: ResMut<Entities>,
    game_with_menu: ResMut<GameWithMenuResource>,
    // Only ever true on wasm (see snake_handle_quit); natively the message
    // block below is dead but compiles, which avoids cfg-gating the draw.
    quit_message: ResMut<QuitMessage>,
    mut rect_query: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial2d<ColorMaterial>,
            &mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    mut text_query: TextQuery<'_, '_, '_, '_, '_, '_, '_>,
) {
    //   Hiding everything drawn last frame and returning it to the pool. This
    //   frame's draw calls re-show exactly what they use, so a frame that draws
    //   fewer things (e.g. no preview) never leaves stale pixels behind.
    {
        let mut buffer = Vec::new();
        buffer.append(&mut entities.used_rects);
        for e in &buffer {
            let (_transform, mut vis, _color, _mesh) = rect_query.get_mut(*e).expect("Cannot fail");
            *vis = Visibility::Hidden;
        }
        entities.unused_rects.append(&mut buffer);
    }
    {
        let mut buffer = Vec::new();
        buffer.append(&mut entities.used_text);
        for e in &buffer {
            let (_transform, mut vis, _color, _text, _font) =
                text_query.get_mut(*e).expect("Cannot fail");
            *vis = Visibility::Hidden;
        }
        entities.unused_text.append(&mut buffer);
    }
    let mut frame = Frame {
        commands,
        meshes,
        materials,
        entities,
        rect_query,
        text_query,
    };
    game_with_menu.0.draw(&mut frame);
    // Shown after a confirmed quit on wasm: a tab cannot close itself, so
    // the user closes it (the message never shows natively, where the app
    // just exits).
    if quit_message.0 {
        frame.draw_text(
            "Close the tab to close the game",
            (230, 230, 230),
            X_EXTENT as usize / 2,
            Y_EXTENT as usize / 2,
            snake_game::game_with_menu::TEXT_MENU as f32,
        );
    }
}
