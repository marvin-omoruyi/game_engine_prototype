use bevy::prelude::*;

pub fn spawn() -> impl Scene {
    bsn! {
        PointLight {
            color: Color::WHITE,
            shadow_maps_enabled: true
        }
        Transform {
            scale: Vec3::ZERO
        }
    }
}
