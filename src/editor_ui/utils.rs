use bevy::{
    feathers::{containers::*, controls::*, display::label_small, tokens},
    prelude::*,
};

pub fn pane_prefab() -> impl Scene {
    bsn! {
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
            @FeathersNumberInput {
                // sigil is the coloured strip on the left
                @sigil_color: tokens::TEXT_INPUT_X_AXIS,
                @label_text: "X"
            }
            NumberInputPrecision(2) // round to the neared 100th
            --
            @FeathersNumberInput {
                // sigil is the coloured strip on the left
                @sigil_color: tokens::TEXT_INPUT_Y_AXIS,
                @label_text: "Y"
            }
            NumberInputPrecision(3) // round to the neared 100th
            --
            @FeathersNumberInput {
                // sigil is the coloured strip on the left
                @sigil_color: tokens::TEXT_INPUT_Z_AXIS,
                @label_text: "Z"
            }
            NumberInputPrecision(1) // round to the neared 100th
        ]
    }
}
