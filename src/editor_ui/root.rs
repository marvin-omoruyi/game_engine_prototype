// Defines the Screen scene. Simple

use bevy::{
    feathers::{containers::*, controls::*, theme::ThemeBackgroundColor, tokens},
    prelude::*,
};

use crate::editor_ui::*;

// root gui for editor
pub fn root() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),

            display: Display::Flex,
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::FlexStart,
            flex_direction: FlexDirection::Row,
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)

        Children [
            {properties::get_scene_list()}
        ]
    }
}
