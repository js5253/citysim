pub mod citizen;
pub mod components;
pub mod debug;
pub mod in_game;
pub mod loading;
use std::default;

use bevy::{
    color::palettes::css::RED,
    ecs::{error::panic, system::command},
    input_focus::{FocusCause, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets,
};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};
use bevy_svg::prelude::{Origin, Svg2d, Svg3d};

use crate::{
    GameConfig, GameStage, asset_loader::SceneAssets, brush::{BrushChanged, BrushType}, ui::{components::{NotificationOptions, button_system, notification}, in_game::main_menu_ui, loading::loading_screen}, world::{Ground, WORLD_SIZE}, zoning::ZoneType,
};

const GLOBAL_UI_PADDING: f32 = 20.0;
const BUTTON_PADDING: f32 = 5.0;

#[derive(Component, Clone, Default)]
struct NotificationMarker;

#[derive(Message)]
pub struct NotificationEmitted(pub String);

fn notification_builder() -> impl Scene {
    bsn! {
        Node {} Children [
            NotificationMarker
            Text::new("Button")
        ]
    }
}

fn initial_ui() -> impl SceneList {
    let stage = GameStage::Loading;
    let mut a: Vec<Box<dyn Scene>> = Vec::new();
    match stage {
        GameStage::InMenu => {
            // a.push(main_menu_ui());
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

fn playing_ui() -> Box<dyn Scene> {
    Box::new(bsn! {})
}
fn paused_ui() -> Box<dyn Scene> {
    Box::new(bsn! {})
}
pub struct UiPlugin;

pub enum LoadingState {
    AssetsLoaded,
}
#[derive(Event)]
pub struct LoadingStateChange(pub LoadingState);

fn on_loading_state_change(
    mut commands: Commands,
    event: On<LoadingStateChange>,
    assets: Res<SceneAssets>,
    state: Res<State<GameStage>>,
    loading_screen: Query<(Entity, &Name), With<Name>>,
) {
    let Some((screen_id, loading_screen)) = loading_screen
        .iter()
        .find(|item| item.1.contains("LoadingUi"))
    else {
        return;
    };
    // let loading_screen = loading_screen.iter().find(|item| item.1.0. == "LoadingUi") else {
    panic(
        BevyError::error("Could not get loading screen to replace"),
        bevy::ecs::error::ErrorContext::Command {
            name: DebugName::from("ABCD"),
        },
    );
    info!("Next state change!");
    // let state = GameStage::InMenu;
    commands.entity(screen_id).despawn();
    let mut a = Vec::new();
    match state.get() {
        GameStage::InMenu => {
            a.push(main_menu_ui(assets));
        }
        GameStage::Loading => {
            // a.push(loading_screen());1
        }
        GameStage::Paused => {
            a.push(paused_ui());
        }
        GameStage::Playing => a.push(playing_ui()),
    }
    info!("Up to loading state change");
    // let loading_screen = loading_screen.iter().find(|it| {

    // });
    commands.spawn_scene_list(a);
}
#[derive(Component, Clone, Default)]
struct NotificationTimer(Timer);
pub fn write_notifications(mut commands: Commands, time: Res<Time>, mut notification_events: MessageReader<NotificationEmitted>, current_notifs: Query<(Entity, &NotificationTimer), With<NotificationMarker>>) {
    for noti in current_notifs {
        if noti.1.0.is_finished() {
            commands.entity(noti.0).despawn();
        }
    }

    for noti_contents in notification_events.read() {
        let timer = Timer::from_seconds(5.0, TimerMode::Once);
        commands.spawn_scene(
            bsn! {
                Node {

                } Children [
                    @notification("ABCD", "body", NotificationOptions::default())
                    NotificationTimer(timer)
                ]
            }
        );
    }
}
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, initial_ui.spawn());
        app.add_observer(
            |event: On<LoadingStateChange>,
             assets: Res<SceneAssets>,
             mut commands: Commands,
             state: Res<State<GameStage>>,
             loading_screen: Query<(Entity, &Name), With<Name>>| {
                on_loading_state_change(commands, event, assets, state, loading_screen);
            },
        );
        app.add_systems(Update, write_notifications);
        app.add_systems(Update, button_system);
        //     app.add_observer(|mut commands: Commands,
        // event: On<LoadingStateChange>,
        // state: State<GameStage>,
        // assets: Res<SceneAssets>| on_loading_state_change(commands, event, state, assets));
    }
}
