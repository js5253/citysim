use std::default;

use bevy::{
    color::palettes::css::RED,
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};
use bevy_svg::prelude::{Origin, Svg3d};

use crate::{
    GameStage, GameState,
    asset_loader::SceneAssets,
    brush::{BrushChanged, BrushType},
    world::{Ground, WORLD_SIZE},
    zoning::ZoneType,
};

const UI_PADDING: f32 = 20.0;
const BUTTON_PADDING: f32 = 5.0;

#[derive(Component, Clone, Default)]
struct NotificationMarker;

#[derive(Message)]
struct NotificationEmitted(String);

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

fn button(text: String) -> impl Scene {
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
fn notification_builder() -> impl Scene {
    bsn! {
        Node {} Children [
            NotificationMarker
            Text::new("Button")
        ]
    }
}
fn zone_area() -> impl Scene {
    bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            column_gap: px(25)
        }
        Children [
            @button("Residential".into())
            @button("Commercial".into())
            @button("Industrial".into())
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
            @button("ROAD".into())
            @button("ELEC".into())
            @button("WAT".into())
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

            @bottom_panel()
            // notification_builder()
        ]
    }
}
const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

fn button_system(
    mut game_state: ResMut<GameState>,
    mut input_focus: ResMut<InputFocus>,
    mut item_tab: Single<Entity, With<MenuMarker>>,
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
            game_state.brush_enabled = !game_state.brush_enabled;
            commands.spawn(Text::new(format!("{:?}", text)));

            button.set_changed();
        }
        // Interaction::None => {
        //     input_focus.clear();
        //     *color = NORMAL_BUTTON.into();
        //     *border_color = BorderColor::all(Color::BLACK);
    }
}
fn scene() -> impl SceneList {
    let stage = GameStage::InMenu;
    let mut a: Vec<Box<dyn Scene>> = Vec::new();
    match stage {
        GameStage::InMenu => {
            a.push(main_menu_ui());
        }
        GameStage::Loading => {
            a.push(loading_screen());
        }
        GameStage::Paused => {
            a.push(paused_ui());
        }
        GameStage::Playing => a.push(playing_ui()),
    }
    a
}
fn main_menu_ui() -> Box<dyn Scene> {
    Box::new(bsn! {})
}
fn playing_ui() -> Box<dyn Scene> {
    Box::new(bsn! {})
}
fn paused_ui() -> Box<dyn Scene> {
    Box::new(bsn! {})
}
fn loading_screen() -> Box<dyn Scene> {
    println!("Creating Loadign Screen");
    // let loading_spinner = scene_assets.loading_spinner.path().unwrap();
    Box::new(bsn! {
        Node {

        } Children [
            Svg3d("tube-spinner.svg")
            Origin::Center
            Transform
            --
            Text("Loading...")
        Transform {
            translation: {Vec3::new(0.0, 0.0, -600.0)}
        }
        ]
    })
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
    for evt in notification_events.read() {}
}
#[derive(Event)]
struct LoadingStateChange;

fn on_loading_state_change(event: On<LoadingStateChange>, state: Res<GameState>, assets: Res<SceneAssets>) {
    let mut a = Vec::new();
    match state.game_stage {
        GameStage::InMenu => {
            a.push(main_menu_ui());
        }
        GameStage::Loading => {
            a.push(loading_screen());
        }
        GameStage::Paused => {
            a.push(paused_ui());
        }
        GameStage::Playing => a.push(playing_ui()),
    }
}
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, scene.spawn());
        app.add_systems(Update, button_system);
        app.add_observer(on_loading_state_change);
    }
}
