use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};

use crate::{
    GameState,
    citizens::{Citizen, CitizenSpawnRequested, Happiness, LivesIn},
};
pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, create_ui);
    }
}

fn create_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<GameState>,
    citizens: Query<(&Happiness, &LivesIn, Entity), With<Citizen>>,
    mut citizen_writer: EventWriter<CitizenSpawnRequested>,
) -> Result {
    let citizens = citizens.iter();
    egui::Window::new("Citizens").show(contexts.ctx_mut()?, |ui| {
        for citizen in citizens.clone() {
            ui.collapsing(&citizen.2.to_string(), |ui| {
            ui.label(format!("Lives in {:?}", &citizen.1));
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
