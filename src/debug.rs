use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};

use crate::{
    GameConfig,
    citizens::{Citizen, CitizenSpawnRequested, Happiness, LivesIn},
    paths::Routable,
};

#[derive(States, Clone, Copy, Default, Eq, PartialEq, Hash, Debug)]
pub enum DebugEnabled {
    #[default]
    Normal,
    InDebug
}
pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, create_ui);
    }
}

fn create_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<GameConfig>,
    citizens: Query<(&Happiness, &LivesIn, Entity), With<Citizen>>,
    paths: Query<(Entity), With<Routable>>,
    mut citizen_writer: MessageWriter<CitizenSpawnRequested>,
) -> Result {
    let citizens = citizens.iter();
    egui::Window::new("Paths").show(contexts.ctx_mut()?, |ui| {
        ui.label(format!("Total Paths: {}", &paths.iter().len()));

        for path in paths.clone() {
            ui.label(format!("Path {}", &path.to_string()));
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
