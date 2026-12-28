use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_render::stack_z_offsets::BACKGROUND_COLOR,
    ui_widgets,
};
use bevy_egui::egui::TextStyle;

use crate::{GameConfig, ui::NotificationMarker};
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);
pub const ITEM_BACKGROUND: Color = Color::linear_rgba(0.0, 0.0, 0.0, 0.4);
pub const SMALLER_TEXT: FontSize = FontSize::Px(10.0);
const BUTTON_PADDING: f32 = 5.0;
#[derive(Default)]
pub struct ButtonOptions {
    // r#type: 
}
#[derive(Default)]
pub struct NotificationOptions {}
pub fn notification(title: &'static str, body: &'static str, options: NotificationOptions) -> impl Scene {
    bsn! {
        Node {
            padding: px(10),
            border_radius: px(5)
        }
        Children [
            NotificationMarker
            Text(title)
            Text(body)
            BackgroundColor(Color::WHITE)
        ]
    }
     
}

pub fn button(text: &'static str, options: ButtonOptions) -> impl Scene {
    bsn! {
      Hovered
    Node {
        height: px(65),
        border: UiRect::all(px(5)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: px(10),
        border_radius: px(5)
      }
      BorderColor::all(Color::WHITE)
      BackgroundColor(Color::WHITE)
      Children [
          Text::new(text)
          TextColor(Color::srgb(0.3, 0.3, 0.9))
          TextFont {
            font: bevy::text::FontSourceTemplate::Handle("fonts/RedHatText.ttf"),
            weight: FontWeight(500)
          }
        //   TextShadow::default()

      ]
    }
}

pub fn button_system(
    mut game_config: ResMut<GameConfig>,
    mut input_focus: ResMut<InputFocus>,
    mut commands: Commands,
    mut interaction_query: Query<
        (
            Entity,
            &Hovered,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut ui_widgets::Button,
            &Children,
            &Text,
            Option<&Pressed>,
        ),
        Changed<(Pressed)>
    >,
    // mut text_query: Query<&mut Text>,
) {
    for (entity, hovered, mut color, mut border_color, mut button, children, text, pressed) in
        &mut interaction_query
    {
        if pressed.is_some() {
            input_focus.set(entity, FocusCause::Pressed);
            *color = PRESSED_BUTTON.into();
            game_config.brush_enabled = !game_config.brush_enabled;
            commands.spawn(Text::new(format!("{:?}", text)));

            button.set_changed();
        } else if hovered.0 {
            input_focus.set(entity, FocusCause::Pressed);
            *color = HOVERED_BUTTON.into();
            *border_color = BorderColor::all(Color::WHITE);
            button.set_changed();
        } else {
            input_focus.clear();
            *color = NORMAL_BUTTON.into();
            *border_color = BorderColor::all(Color::BLACK);
        }
    }
}
pub fn popup(children: impl SceneList) -> impl Scene {
    bsn! {
        Node {
        height: px(65),
        padding: px(25),
        border_radius: px(15),
        border: UiRect::all(px(5)),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        max_width: px(400),
        min_height: px(400)
        }
        BorderColor::all(Color::WHITE)
        // BackgroundColor(BACKGROUND_COLOR)
            Children[

            ]
    }
}
