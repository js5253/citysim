#![allow(unused)]

use std::collections::BTreeMap;

use bevy::ecs::world::WorldId;
use bevy::{prelude::*, text::TextPlugin};
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, prelude::*};
use bevy_rand::{plugin::EntropyPlugin, prelude::WyRand};
// use ui;
mod asset_loader;
mod brush;
mod building;
mod camera;
mod citizens;
mod debug;
mod paths;
mod settings;
mod ui;
mod util;
mod world;
mod zoning;
use crate::ui::{NotificationEmitted, debug as UiDebug};
use crate::asset_loader::{AssetListManifest, CitizenArchetypeFile};
use crate::building::Home;
use crate::citizens::Citizen;
use crate::{
    asset_loader::AssetLoaderPlugin,
    brush::{BrushChanged, BrushPlugin, BrushType},
    building::BuildingPlugin,
    camera::CameraPlugin,
    citizens::PopulationPlugin,
    debug::DebugPlugin,
    paths::{PathsPlugin, SetPathBoundary},
    ui::UiPlugin,
    world::WorldPlugin,
    zoning::ZoneType,
};
use bevy_common_assets::toml::TomlAssetPlugin;

#[derive(Resource)]
pub struct GameConfig {
    brush_type: BrushType,
    zone_type: ZoneType,
    grid_enabled: bool,
    brush_enabled: bool,
    // loaded: bool,
}
#[derive(Resource)]
pub struct SimulSpeed(f32);

#[derive(States, Clone, Copy, Default, Eq, PartialEq, Hash, Debug)]
pub enum GameStage {
    #[default]
    Loading,
    InMenu,
    Playing,
    Paused,
}
#[derive(Resource, Deref, Default, DerefMut)]
pub struct AssetLoadingStatus(BTreeMap<AssetId<WorldAsset>, bool>);

fn main() {
    App::new()
        .insert_resource(GameConfig {
            // loaded: false,
            brush_type: BrushType::Road,
            zone_type: ZoneType::Residential,
            grid_enabled: false,
            brush_enabled: true,
        })
        .insert_resource(AssetLoadingStatus::default())
        .register_type::<Citizen>()
        .register_type::<Home>()
        .insert_resource(SimulSpeed(1.0))
        .add_message::<AssetEvent<AssetListManifest>>()
        .add_message::<BrushChanged>()
        .add_message::<NotificationEmitted>()
        .add_message::<SetPathBoundary>()
        .add_plugins(DefaultPlugins)
        .add_plugins(UiDebug::UiDebugPlugin)
        .add_plugins(TomlAssetPlugin::<AssetListManifest>::new(&["asset.toml"]))
        .add_plugins(TomlAssetPlugin::<CitizenArchetypeFile>::new(&[
            "archetype.toml",
        ]))
        // .init_asset::<CitizenArchetypeFile>()
        // .init_asset::<AssetListManifest>()
        .add_plugins(bevy_svg::prelude::SvgPlugin)
        .add_plugins(BuildingPlugin)
        .add_plugins(EntropyPlugin::<WyRand>::default())
        .add_plugins(DebugPlugin)
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        .add_plugins(PopulationPlugin)
        .add_plugins(CameraPlugin)
        .add_plugins(BrushPlugin)
        .add_plugins(WorldPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(AssetLoaderPlugin)
        .add_plugins(PathsPlugin)
        .init_state::<GameStage>()
        .run();
}

fn create_test_app() -> App {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins)
        .add_plugins(AssetLoaderPlugin)
        .add_plugins(EntropyPlugin::<WyRand>::default())
        .add_plugins(PopulationPlugin);
    app.init_asset::<CitizenArchetypeFile>();
    app.insert_resource(ButtonInput::<KeyCode>::default());
    app.insert_resource(GameConfig {
        brush_type: BrushType::Road,
        zone_type: ZoneType::Residential,
        grid_enabled: false,
        brush_enabled: true,
    })
    .insert_resource(SimulSpeed(1.0));

    app.world_mut().spawn(Window::default());
    app.update();
    app
}
#[test]
fn test_found_route() {
    let mut app = create_test_app();
    let actual = app.world_mut().query::<&Citizen>().single(app.world());
    assert!(actual.is_ok());
}
