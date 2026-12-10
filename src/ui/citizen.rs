use bevy::scene::{Scene, bsn};
use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};

use crate::ui::components::{ITEM_BACKGROUND, SMALLER_TEXT, popup};
pub fn citizen_popup() -> impl Scene {
    bsn! {
    Node {
        padding: px(15),
        border_radius: px(15),
        border: UiRect::all(px(5)),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        max_width: px(400),
        // min_height: px(400)
      }
      BackgroundColor(ITEM_BACKGROUND)
    //   popup([])

      TextFont {
        font_size: SMALLER_TEXT
      }
      Children [
        
        Text::new("Firstname Lastname")
        --
        Text::new("Adult")
        --
        Text::new("Lives at: 300 W South Street")
        --
        Text::new("Traveling to: 1500 N Fish Ave")

      ]
    }
}

