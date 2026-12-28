use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
use bevy_svg::prelude::{Origin, Svg2d};

use crate::ui::{citizen::citizen_popup, components::{ButtonOptions, button}};

pub fn loading_screen() -> Box<dyn Scene> {
    info!("Creating Loading Screen..");
    Box::new(bsn! {
        #LoadingScreen
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(8)
        } Children [
            // Circle::new(20.0)
            Origin::Center
            Text("Loading...")
            Transform {
                translation: {Vec3::new(0.0, 0.0, 0.0)}
            }
            --
            #LoadingUi
        ]
    })
}
