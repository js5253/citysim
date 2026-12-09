use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
use bevy_svg::prelude::{Origin, Svg2d};

pub fn loading_screen() -> Box<dyn Scene> {
    info!("Creating Loading Screen..");
    Box::new(bsn! {
        Node {

        } Children [
            Svg2d("tube-spinner.svg")
            Origin::Center
            Text("Loading...")
            Transform {
                translation: {Vec3::new(0.0, 0.0, 0.0)}
            }
        ]
    })
}
