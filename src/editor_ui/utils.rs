use bevy::{
    feathers::{containers::*, controls::*, display::label_small, theme::ThemeToken, tokens},
    prelude::*,
};

pub fn pane_prefab() -> impl Scene {
    bsn! {
        // pane contained is pretty and idiomatic soooo
        @pane()
        Node {
            width: Val::Percent(100.)
        }
    }
}

pub fn vec3_input_prefab(title: &str) -> impl SceneList {
    bsn_list! {
        // the title of what its representing
        @label_small(title)
        --
        // spacing out each input item evenly
        Node {
            column_gap: Val::Px(4.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceEvenly,
            align_items: AlignItems::Center
        }
        Children [
            // make a number input and then sum properties?
            @number_input("X", tokens::TEXT_INPUT_X_AXIS)
            --
            @number_input("Y", tokens::TEXT_INPUT_Y_AXIS)
            --
            @number_input("Z", tokens::TEXT_INPUT_Z_AXIS)
        ]
    }
}

// the same as the vec3 but 4
pub fn vec4_input_prefab(title: &str) -> impl SceneList {
    bsn_list! {
        // the title of what its representing
        @label_small(title)
        --
        // spacing out each input item evenly
        Node {
            column_gap: Val::Px(4.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceEvenly,
            align_items: AlignItems::Center
        }
        Children [
            // make a number input and then sum properties
            @number_input("X", tokens::TEXT_INPUT_X_AXIS)
            --
            @number_input("Y", tokens::TEXT_INPUT_Y_AXIS)
            --
            @number_input("Z", tokens::TEXT_INPUT_Z_AXIS)
            --
            @number_input("W", tokens::TEXT_INPUT_W_AXIS)
        ]
    }
}

pub fn number_input(label: &'static str, colour_token: ThemeToken) -> impl Scene {
    bsn! {
    @FeathersNumberInput {
        // sigil is the coloured strip on the left
        @sigil_color: colour_token,
        @label_text: label
    }
    NumberInputPrecision(2) // round to the neared 100th
    }
}
