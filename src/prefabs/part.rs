use crate::components::Colour4;
use bevy::prelude::*;

// will contain the prefabs needed to create complex objects easily

pub fn spawn() -> impl Scene {
    bsn! {
        Transform {
            translation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
        Colour4::default()
        Mesh3d(asset_value(Cuboid::new(1.0, 1.0, 1.0)))
        MeshMaterial3d::<StandardMaterial>(asset_value(Color::srgb_u8(20, 40, 40)))
    }
}
