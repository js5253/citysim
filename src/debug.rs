use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};

use crate::{
    GameConfig, GameStage,
    asset_loader::AssetListManifest,
    citizens::{Citizen, CitizenSpawnRequested, Happiness, LivesIn},
    paths::Routable,
};

#[derive(States, Clone, Copy, Default, Eq, PartialEq, Hash, Debug)]
pub enum DebugEnabled {
    #[default]
    Normal,
    InDebug,
}
pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        info!("Debug Plugin Enabled!");
        app.add_systems(EguiPrimaryContextPass, create_ui);
        app.add_systems(Update, monitor_state_change);
    }
}
fn monitor_state_change(state: Res<State<GameStage>>, mut next_state: ResMut<NextState<GameStage>>) {
    let current_state = *state.get();
    if state_changed(Some(state)) {
        if (current_state == GameStage::Playing) {return}
        info!("State Changed: {:?} -> {:?}!", current_state, next_state);
        next_state.set(GameStage::Playing);
    }
}

fn create_ui(
    mut contexts: EguiContexts,
    mut config: ResMut<GameConfig>,
    mut asset_manifests: ResMut<Assets<AssetListManifest>>,
    mut assets_loaded: ResMut<Assets<WorldAsset>>,
    citizens: Query<(&Happiness, &LivesIn, Entity), With<Citizen>>,
    paths: Query<(Entity), With<Routable>>,
    state: Res<State<GameStage>>,
    mut citizen_writer: MessageWriter<CitizenSpawnRequested>,
) -> Result {
    let citizens = citizens.iter();
    egui::Window::new("Game Overview").show(contexts.ctx_mut()?, |ui| {
        ui.label(format!("State: {:?}", state.get()));
        ui.label("Asset Manifests".to_string());
        for manifest in asset_manifests.iter() {
            ui.label(format!("{} - {:?}", manifest.0, manifest.1));
        }
        ui.label("Assets".to_string());
        for asset in assets_loaded.iter() {
            ui.label(format!("{} - {:?}", asset.0, asset.1));
        }

        // ui.checkbox();

        // for path in paths.clone() {
        //     ui.label(format!("Path {}", &path.to_string()));
        // }
    });
    egui::Window::new("Paths").show(contexts.ctx_mut()?, |ui| {
        ui.label(format!("Total Paths: {}", paths.iter().len()));

        for path in paths {
            ui.label(format!("Path {}", path));
        }
    });
    egui::Window::new("Citizens").show(contexts.ctx_mut()?, |ui| {
        for citizen in citizens.clone() {
            ui.collapsing(&citizen.2.to_string(), |ui| {
                ui.label(format!("{:?}", &citizen.1));
                ui.label(format!("{:?}", &citizen.0));
            });
        }
        /// TODO: add happiness meter here :
        ui.horizontal(|ui| {
            ui.label(format!("Citizens: {}", &citizens.len()));
        });
        if ui.button("Add School").clicked() {}
        if ui.button("Add Workplace").clicked() {}
        if ui.button("Add Citizen").clicked() {
            citizen_writer.write(CitizenSpawnRequested);
        }
    });
    Ok(())
}
