use bevy::platform::time::Instant;
use std::collections::BTreeMap;

use bevy::{
    asset::load_internal_binary_asset,
    camera::{OrthographicProjection, Projection, ScalingMode},
    input::common_conditions::input_just_pressed,
    prelude::*,
    sprite::Text2dShadow,
};

use snake_game::{game_with_menu::GameWithMenu, traits::DrawableOn};
#[derive(Debug, bevy::prelude::Resource, Default)]
struct GameWithMenuResource(GameWithMenu);

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);

    app.init_resource::<GameWithMenuResource>();

    app.init_resource::<Entities>();

    app.add_systems(Startup, setup)
        .add_systems(
            Update,
            snake_space_pressed.run_if(input_just_pressed(KeyCode::Space)),
        )
        .add_systems(Update, (update_time, draw_frame).chain())
        .add_systems(Update, touches)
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
            snake_space_pressed.run_if(input_just_pressed(KeyCode::Enter)),
        );
    load_internal_binary_asset!(
        app,
        Handle::default(),
        "../fonts/FiraSans-Bold.ttf",
        |bytes: &[u8], _path: String| { Font::try_from_bytes(bytes.to_vec()).unwrap() }
    );

    app.run();
}

const X_EXTENT: f32 = 1220.;
const Y_EXTENT: f32 = 620.;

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
    game_with_menu.0.enter_or_space_pressed();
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

struct Frame<'a, 'b, 'c, 'd, 'e, 'f, 'g, 'h, 'i, 'j> {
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
    text_query: Query<
        'a,
        'b,
        (
            &'f mut Transform,
            &'g mut Visibility,
            &'h mut TextColor,
            &'i mut Text2d,
        ),
        Without<MeshMaterial2d<ColorMaterial>>,
    >,
}

impl DrawableOn for Frame<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_> {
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
                let (mut transform, mut vis, mut color, mut text_comp) =
                    self.text_query.get_mut(t).expect("Cannot fail");
                transform.translation = Vec3::new(text_x, text_y, text_z);
                *vis = Visibility::Visible;
                *color = text_color;
                text_comp.0 = text.to_string();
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
                    Transform::from_xyz(0., 100., 0.),
                    Text2dShadow::default(),
                    text_color,
                ));
                self.entities.used_text.push(text_entity.id());
            }
        }

        //   Going over all leftover text and then doing the following:
        self.entities.unused_text.iter().for_each(|entity| {
            //   Destructuring queries entity
            let (_transform, mut vis, _, _text) =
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
        let color_material_handle = (*self.entities.materials.entry(color_rgb).or_insert_with(
            || {
                self.materials.add(Color::linear_rgb(
                    color_rgb.0 as f32 / 255.,
                    color_rgb.1 as f32 / 255.,
                    color_rgb.2 as f32 / 255.,
                ))
            },
        ))
        .clone();

        let rectangle = (*self.entities.mesh_map.entry(size).or_insert_with(|| {
            self.meshes.add(Rectangle::new(size.0 as f32, size.1 as f32))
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
fn draw_frame(
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<ColorMaterial>>,
    mut entities: ResMut<Entities>,
    game_with_menu: ResMut<GameWithMenuResource>,
    rect_query: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial2d<ColorMaterial>,
            &mut Mesh2d,
        ),
        Without<Text2d>,
    >,
    text_query: Query<
        (&mut Transform, &mut Visibility, &mut TextColor, &mut Text2d),
        Without<MeshMaterial2d<ColorMaterial>>,
    >,
) {
    //   Adding all used rectangles to the unused ones.
    {
        let mut buffer = Vec::new();
        buffer.append(&mut entities.used_rects);
        entities.unused_rects.append(&mut buffer);
    }
    {
        let mut buffer = Vec::new();
        buffer.append(&mut entities.used_text);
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
}

fn touches(touches: Res<Touches>) {
    for finger in touches.iter() {
        if touches.just_pressed(finger.id()) {
            println!("A new touch with ID {} just began.", finger.id());
        }
        println!(
            "Finger {} is at position ({},{}), started from ({},{}).",
            finger.id(),
            finger.position().x,
            finger.position().y,
            finger.start_position().x,
            finger.start_position().y,
        );
    }

    for finger in touches.iter_just_released() {
        println!("Touch with ID {} just ended.", finger.id());
    }
    for finger in touches.iter_just_canceled() {
        println!("Touch with ID {} was canceled.", finger.id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetApp;

    /// Old pattern: keep only an `AssetId`. Once no entity references the mesh,
    /// bevy drops it and `get_strong_handle` fails — the game's panic.
    #[test]
    fn mesh_id_stale() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(AssetPlugin::default());
        app.init_asset::<Mesh>();

        let handle = app.world_mut().resource_mut::<Assets<Mesh>>().add(Rectangle::new(48., 24.));
        let id = handle.id();
        drop(handle); // no strong references left

        app.update(); // track_assets processes the drop

        assert!(app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .get_strong_handle(id)
            .is_none());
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
        text_query: Query<(&mut Transform, &mut Visibility, &mut TextColor, &mut Text2d), Without<MeshMaterial2d<ColorMaterial>>>,
    ) {
        let mut buffer = Vec::new();
        buffer.append(&mut entities.used_rects);
        entities.unused_rects.append(&mut buffer);

        let size = if counter.0 % 2 == 0 { (48usize, 24) } else { (49, 25) };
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
}
