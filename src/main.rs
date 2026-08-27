#![allow(unused)]

use bevy::{math::bool, prelude::*, text::TextPlugin};
use bevy_egui::EguiPlugin;
use bevy_inspector_egui::{prelude::*, quick::WorldInspectorPlugin};
use bevy_rand::{plugin::EntropyPlugin, prelude::WyRand};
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
use crate::{
    asset_loader::AssetLoaderPlugin,
    brush::{BrushChanged, BrushPlugin, BrushType},
    building::BuildingPlugin,
    camera::CameraPlugin,
    citizens::PopulationPlugin,
    debug::DebugPlugin,
    paths::{RoadPlugin, SetRoadBoundary},
    ui::UiPlugin,
    world::WorldPlugin,
    zoning::ZoneType,
};

#[derive(Resource)]
pub struct GameState {
    brush_type: BrushType,
    zone_type: ZoneType,
    grid_enabled: bool,
    brush_enabled: bool,
}

fn main() {
    App::new()
        .insert_resource(GameState {
            brush_type: BrushType::Road,
            zone_type: ZoneType::Residential,
            grid_enabled: false,
            brush_enabled: false,
        })
        .add_message::<BrushChanged>()
        .add_message::<SetRoadBoundary>()
        .add_plugins(DefaultPlugins)
        .add_plugins(EntropyPlugin::<WyRand>::default())
        .add_plugins(DebugPlugin)
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        .add_plugins(PopulationPlugin)
        .add_plugins(CameraPlugin)
        .add_plugins(BrushPlugin)
        .add_plugins(WorldPlugin)
        .add_plugins(BuildingPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(AssetLoaderPlugin)
        .add_plugins(RoadPlugin)
        .run();
}
