use bevy::scene::{Scene, bsn};
use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
pub fn citizen_popup() -> impl Scene {
    bsn! {
    Node {
        height: px(65),
        border: UiRect::all(px(5)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center
      }
      BorderColor::all(Color::WHITE)
      BackgroundColor(Color::BLACK)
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
