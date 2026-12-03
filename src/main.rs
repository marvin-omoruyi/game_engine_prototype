use bevy::prelude::*;

mod components;
mod enums;
mod prefabs;
mod widgets;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, scene.spawn())
        .run();
}

fn scene() -> impl SceneList {
    bsn_list! {
        Mesh3d(asset_value(Rectangle::new(5.0, 5.0)))
        Transform::default()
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
