use crate::editor_ui::frame::frame;
use bevy::{feathers::controls::*, prelude::*};

pub fn get_scene_list() -> impl SceneList {
    bsn_list! {
        @frame()

        Children [

        ]
    }
}
