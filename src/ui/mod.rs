pub mod citizen;
pub mod components;
pub mod in_game;
pub mod loading;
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
use bevy_svg::prelude::{Origin, Svg2d, Svg3d};

use crate::{
    GameConfig, GameStage, asset_loader::SceneAssets, brush::{BrushChanged, BrushType}, ui::{components::button_system, loading::loading_screen}, world::{Ground, WORLD_SIZE}, zoning::ZoneType,
};

const GLOBAL_UI_PADDING: f32 = 20.0;
const BUTTON_PADDING: f32 = 5.0;

#[derive(Component, Clone, Default)]
struct NotificationMarker;

#[derive(Message)]
struct NotificationEmitted(String);

fn notification_builder() -> impl Scene {
    bsn! {
        Node {} Children [
            NotificationMarker
            Text::new("Button")
        ]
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
pub struct UiPlugin;
// fn create_ui(mut commands: Commands, assets: Res<AssetServer>) {
//     commands.spawn(scene.spawn());
// }
fn create_notification(mut notification_events: MessageReader<NotificationEmitted>) {
    for evt in notification_events.read() {}
}
#[derive(Event)]
struct LoadingStateChange;

fn on_loading_state_change(
    mut commands: Commands,
    event: On<LoadingStateChange>,
    state: State<GameStage>,
    assets: Res<SceneAssets>,
) {
    let mut a = Vec::new();
    match *state {
        GameStage::InMenu => {
            a.push(main_menu_ui());
        }
        GameStage::Loading => {
            // a.push(loading_screen());1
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
        // app.add_observer(on_loading_state_change);
    }
}
