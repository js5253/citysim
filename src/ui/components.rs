use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};

use crate::GameConfig;
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

const BUTTON_PADDING: f32 = 5.0;

pub fn button(text: String) -> impl Scene {
    bsn! {
      Hovered
    Node {
        height: px(65),
        border: UiRect::all(px(5)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center
      }
      BorderColor::all(Color::WHITE)
      BackgroundColor(Color::BLACK)
      Children [
          Text::new(text)
          TextColor(Color::srgb(0.9, 0.9, 0.9))
          TextShadow::default()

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
        // Changed<Hovered, Pressed>
    >,
    // mut text_query: Query<&mut Text>,
) {
    for (entity, hovered, mut color, mut border_color, mut button, children, text, pressed) in
        &mut interaction_query
    {
        if hovered.0 {
            input_focus.set(entity, FocusCause::Pressed);
            *color = HOVERED_BUTTON.into();
            *border_color = BorderColor::all(Color::WHITE);
            button.set_changed();
        }
        if pressed.is_some() {
            input_focus.set(entity, FocusCause::Pressed);
            *color = PRESSED_BUTTON.into();
            game_config.brush_enabled = !game_config.brush_enabled;
            commands.spawn(Text::new(format!("{:?}", text)));

            button.set_changed();
        }
        // Interaction::None => {
        //     input_focus.clear();
        //     *color = NORMAL_BUTTON.into();
        //     *border_color = BorderColor::all(Color::BLACK);
    }
}
