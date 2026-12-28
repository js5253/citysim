use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
use bevy_svg::prelude::Svg2d;

use crate::{asset_loader::SceneAssets, ui::components::{ButtonOptions, button}};


#[derive(Component)]
pub struct GridMarker;
#[derive(Clone, Default)]
enum MenuTabs {
    #[default]
    Road,
    Electricity,
    Water,
}
#[derive(Component, Clone, Default)]
struct MenuMarker(MenuTabs);
fn zone_area() -> impl Scene {
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            column_gap: px(25)
        }
        Children [
            @button("Residential", ButtonOptions::default())
            @button("Commercial", ButtonOptions::default())
            @button("Industrial", ButtonOptions::default())
        ]
    }
}
fn tab_selector() -> impl Scene {
    bsn! {
        Node {
            border: UiRect::top(px(5)),
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            row_gap: px(5),
            column_gap: px(5),
            padding: px(10)
        } Children [
            @button("ROAD", ButtonOptions::default())
            @button("ELEC", ButtonOptions::default())
            @button("WAT", ButtonOptions::default())
        ]
    }
}
fn menu() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            row_gap: px(20),
            height: px(300)
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::SpaceBetween
        }
        MenuMarker(MenuTabs::Road)
        BackgroundColor(Color::srgba(0.6, 0.6, 0.6, 0.8))
        Children [
            @zone_area()
            @tab_selector()
        ]
    }
}
fn submenu() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: px(400),
            padding: px(10),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center

        }
        BackgroundColor(Color::srgba(0.4, 0.4, 0.4, 0.8))
        Children [
            Text("Submenu Area goes here...")
        ]
    }
}
fn bottom_panel() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            display: Display::Flex,
            border_radius: px(35),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
        }
        Children [
            @submenu()
            @menu()
        ]
    }
}
fn layout() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center
        } Children [
            Text::new("Shitty Skylines")
            @bottom_panel()
            // notification_builder()
        ]
    }
}
pub fn main_menu_ui(assets: Res<SceneAssets>) -> Box<dyn Scene> {
    Box::new(bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Center

        } Children [
            // Svg2d(asset_value(assets.logo))
            Text("Item")
            --
            #MainMenuUi
        ]
    })
}