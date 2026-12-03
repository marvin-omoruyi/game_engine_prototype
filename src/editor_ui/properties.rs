use crate::editor_ui::frame::frame;
use crate::editor_ui::utils;
use bevy::{
    feathers::{
        containers::*,
        controls::*,
        display::{caption, label},
        theme::ThemeBackgroundColor,
        tokens::{self, PANE_HEADER_TEXT},
    },
    prelude::*,
};

pub fn get_scene_list() -> impl SceneList {
    bsn_list! {
        @frame()
        Node {
            height: Val::Percent(50.),
            width: Val::Percent(20.),
            min_width: Val::Px(250.),
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)

        Children [
            // defining a pane using the prefab we made, with a pane header and a pane body
            @utils::pane_prefab()
            Children [
                @pane_header()
                Children [
                     @label("COMPONENTS")
                ]
                --
                @pane_body()
                Children [
                    @label("Inspect and edit components here")
                    --
                    @component_subpane("Transform")
                ]
            ]

        ]
    }
}

fn component_subpane(name: &str) -> impl Scene {
    bsn! {
        @subpane()
        Children [
            @subpane_header()
            Children [ @label(name)]

            --

            @subpane_body()
            Children [
                {utils::vec3_input_prefab("Translation")}
                --
                {utils::vec3_input_prefab("Scale")}
                --
                {utils::vec3_input_prefab("Rotation")}
            ]
        ]
    }
}
