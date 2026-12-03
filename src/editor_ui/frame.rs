use bevy::{
    feathers::{theme::ThemeBackgroundColor, tokens},
    prelude::*,
};

// implementing a basic frame. We use the Node component, and then the 'ThemeBackgroundColor' and input the window
// background colour, so that if the theme changes, the background colour will change automatically without us needing
// to change it ourselves. Very cool!
pub fn frame() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::FlexStart,
            justify_content: JustifyContent::FlexStart,
            display: Display::Flex
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
    }
}
