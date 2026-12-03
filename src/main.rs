use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
};

mod components;
mod editor_ui;
mod enums;
mod prefabs;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FeathersPlugins))
        .add_systems(Startup, setup)
        .insert_resource(UiTheme(create_dark_theme()))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn_scene(editor_ui::root::root());
    commands.spawn_scene_list(scene());
}

fn scene() -> impl SceneList {
    bsn_list! {
        @prefabs::part::spawn()
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::WHITE))
        Transform {
            scale: Vec3::new(4.0, 1.0, 7.0),
            translation: Vec3::new(0.0, -0.5, 0.0)
        }
        --
        @prefabs::part::spawn()
        Transform::from_xyz(0.0, 0.5, 0.0)
        --
        @prefabs::point_light::spawn()
        Transform::from_xyz(4.0, 8.0, 4.0)
        --
        Camera3d
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y)
    }
}
