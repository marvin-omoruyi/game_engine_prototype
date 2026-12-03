use crate::editor_ui::frame::frame;
use bevy::{
    feathers::{controls::*, display::caption, theme::ThemeBackgroundColor, tokens},
    prelude::*,
};

pub fn get_scene_list() -> impl SceneList {
    bsn_list! {
        @frame()
        Node {
            height: Val::Percent(50.),
            width: Val::Percent(20.)
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)

        Children [
            @FeathersButton
            Children [ @caption("changes with caption size") ]
        ]
    }
}
