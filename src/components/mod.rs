use bevy::prelude::*;

#[derive(Component, Clone, PartialEq, Copy, Debug, Reflect)]
pub struct Colour4 {
    colour: Srgba,
}

impl Default for Colour4 {
    fn default() -> Self {
        Colour4::new(0.5, 0.5, 0.5, 0.0)
    }
}

impl Colour4 {
    pub fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Self {
        Colour4 {
            colour: Srgba {
                red: red.clamp(0., 1.),
                green: green.clamp(0., 1.),
                blue: blue.clamp(0., 1.),
                alpha: alpha.clamp(0., 1.),
            },
        }
    }

    pub fn from_colour(colour: Color) -> Self {
        Colour4 {
            colour: colour.to_srgba(),
        }
    }
}
