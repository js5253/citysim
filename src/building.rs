use crate::{GameStage, asset_loader::SceneAssets, util::Alias};
use bevy::prelude::*;
use bevy_rand::{prelude::WyRand, traits::ForkableSeed};
use fake::{
    Fake, Faker, RngExt,
    faker::{self, address::raw::StreetName},
    locales::EN,
};
pub struct BuildingPlugin;
#[derive(PartialEq, Debug)]
pub enum DestinationType {
    SCHOOL,
    WORKPLACE,
    HOME,
}
#[derive(Component)]
pub struct Building;
#[derive(Component)]
pub struct Destination(pub DestinationType);

#[derive(Component)]
pub struct School;

#[derive(Component)]
pub struct Workplace;

#[derive(Component, Reflect)]
pub struct Home;

#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct AfterBuildingSpawn;

#[derive(Bundle)]
struct BuildingBundle {
    destination: Destination,
    transform: Transform,
    building: Building,
    alias: Alias,
    home: Home
}

fn spawn_buildings(
    mut q_source: Single<&mut WyRand>,
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
) {
    for _ in 0..=10 {
        spawn_building(&mut q_source, &mut commands, &scene_assets);
    }
}

fn spawn_building(
    mut q_source: &mut Single<&mut WyRand>,
    mut commands: &mut Commands,
    scene_assets: &Res<SceneAssets>,
) {
    let building_name: String = StreetName(EN).fake();
    let random_type = &q_source.random_range(0..=2);
    let destination_type = match random_type {
        0 => DestinationType::HOME,
        1 => DestinationType::SCHOOL,
        2 => DestinationType::WORKPLACE,
        _ => panic!("Error"),
    };

    println!("Spawning Building {} - {:?}", building_name, destination_type);

    commands.spawn(BuildingBundle {
        building: Building,
        destination: Destination(destination_type),
        transform: Transform::default(),
        alias: Alias(building_name),
        home: Home
    });
}
impl Plugin for BuildingPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Alias>();
        app.add_systems(Startup, spawn_buildings.run_if(in_state(GameStage::Playing)).in_set(AfterBuildingSpawn));
    }
}
