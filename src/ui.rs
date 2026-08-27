use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};

use crate::{
    GameState,
    brush::{BrushChanged, BrushType},
    world::{Ground, WORLD_SIZE},
    zoning::ZoneType,
};

const UI_PADDING: f32 = 20.0;
const BUTTON_PADDING: f32 = 5.0;

#[derive(Component)]
struct NotificationMarker;

#[derive(Message)]
struct NotificationEmitted(String);

#[derive(Component)]
pub struct GridMarker;

fn button() -> impl Scene {
    bsn! {
      Button
      Node {
        width: px(150),
        height: px(65),
        border: UiRect::all(px(5)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center
      }
      BorderColor::all(Color::WHITE)
      BackgroundColor(Color::BLACK)
      Children [
        (
          Text::new("Button")
          TextColor(Color::srgb(0.9, 0.9, 0.9))
          TextShadow::default()
        )
      ]
    }
}
fn notification_builder() -> impl Scene {
    bsn!{
        Node {} Children {
            NotificationMarker
            Text::new("NotificationContent")

        }
    }
}
fn layout() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::Start
        } Children [
            button()
            notification_builder()
        ]
    }
}
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

fn button_system(
    mut game_state: ResMut<GameState>,
    mut input_focus: ResMut<InputFocus>,
    mut interaction_query: Query<
        (
            Entity,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Button,
            &Children,
        ),
        Changed<Interaction>,
    >,
    mut text_query: Query<&mut Text>,
) {
    for (entity, interaction, mut color, mut border_color, mut button, children) in
        &mut interaction_query
    {
        let mut text = text_query.get_mut(children[0]).unwrap();

        match *interaction {
            Interaction::Pressed => {
                input_focus.set(entity, FocusCause::Pressed);
                *color = PRESSED_BUTTON.into();
                game_state.brush_enabled = !game_state.brush_enabled;

                // The accessibility system's only update the button's state when the `Button` component is marked as changed.
                button.set_changed();
            }
            Interaction::Hovered => {
                input_focus.set(entity, FocusCause::Pressed);
                *color = HOVERED_BUTTON.into();
                *border_color = BorderColor::all(Color::WHITE);
                button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
                **text = "B".to_string();
                *color = NORMAL_BUTTON.into();
                *border_color = BorderColor::all(Color::BLACK);
            }
        }
    }
}
fn scene() -> impl SceneList {
    bsn_list![layout()]
}

pub struct UiPlugin;
// fn create_ui(mut commands: Commands, assets: Res<AssetServer>) {
//     commands.spawn(scene.spawn());
// }
fn create_grid(
    state: Res<GameState>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut items: Query<&Transform, With<GridMarker>>, // ground: Query<&Transform, With<Ground>>
) {
    return;
}
fn create_notification(mut notification_events: MessageReader<NotificationEmitted>) {
    for evt in notification_events.read() {

    }
}
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, scene.spawn());
        app.add_systems(Update, button_system);
    }
}
