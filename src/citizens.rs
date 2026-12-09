use std::time::Duration;

use bevy::{prelude::*, time::common_conditions::on_timer};
use bevy_rand::prelude::WyRand;
use fake::{
    Fake, RngExt,
    faker::name::raw::{Name, *},
    locales::EN,
};
use rand::Rng;
use serde::Deserialize;

use crate::{GameStage, asset_loader::SceneAssets, building::{AfterBuildingSpawn, Building, Destination, DestinationType, Home}, util::Alias};

const CITIZEN_COUNT: usize = 5;


#[derive(Component, Debug, Reflect)]
pub struct Citizen;

#[derive(Component, Debug)]
pub struct Happiness(f32);

#[derive(Component, Debug)]
pub struct LivesIn(Entity);

#[derive(Component, Debug)]
pub struct Family(Entity);

#[derive(Message)]
pub struct CitizenSpawnRequested;

fn spawn_initial_citizens(
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
    mut q_source: Single<&mut WyRand>,
    available_homes: Query<Entity, With<Home>>,
) {
    let available_homes: Vec<Entity> = available_homes.iter().collect();
    for _ in 0..=CITIZEN_COUNT {
        let citizen_name: String = Name(EN).fake();
        println!("Spawning Individual {}", citizen_name);

        let pos = Vec3::new(q_source.random(), 5., q_source.random());
        if available_homes.is_empty() {
            panic!("No homes for individuals!")
        }
        commands.spawn(CitizenBundle {
            citizen: Citizen,
            lives_in: LivesIn(
                *available_homes
                    .get(q_source.random_range(0..available_homes.len() - 1))
                    .unwrap(),
            ),
            alias: Alias(citizen_name),
            happiness: Happiness(100.),
            asset_root: WorldAssetRoot(scene_assets.citizens.first().unwrap().clone()),
            transform: Transform {
                translation: 40. * pos,
                ..default()
            },
        });
    }
}
#[derive(Bundle)]
struct CitizenBundle {
    citizen: Citizen,
    alias: Alias,
    lives_in: LivesIn,
    happiness: Happiness,
    asset_root: WorldAssetRoot,
    transform: Transform
}
// fn spawn_citizen(
//     mut reader: MessageReader<CitizenSpawnRequested>,
//     scene_assets: Res<SceneAssets>,
//     mut commands: Commands,
//     available_homes: Query<(Entity, &Destination), With<Building>>,
//     mut q_source: Single<&mut WyRand>,
// ) {
//     let available_homes: Vec<Entity> = available_homes.iter().filter(|(_, destination)| destination.0 == DestinationType::HOME).map(|item| item.0).collect();
//     let name: String = Name(EN).fake();
//     for event in reader.read() {
//         let pos = Vec3::new(q_source.random(), 5., q_source.random());
//         commands.spawn(CitizenBundle {
//             citizen: Citizen,
//             alias: Alias(name.clone()),
//             lives_in: LivesIn(
//                 *available_homes
//                     .get(q_source.random_range(0..available_homes.len()))
//                     .unwrap(),
//             ),
//             happiness: Happiness(100.),
//             asset_root: WorldAssetRoot(scene_assets.citizens.get(0).unwrap().clone()),
//             transform: Transform {
//                 translation: 40. * pos,
//                 ..default()
//             },
//         });
//     }
// }
fn update_citizens() {

}
pub struct PopulationPlugin;

impl Plugin for PopulationPlugin {
    fn build(&self, app: &mut App) {
        info!("Initializing population");
        app.add_message::<CitizenSpawnRequested>();
        // app.configure_sets(PostStartup, (spawn_initial_citizens.in_set(AfterBuildingSpawn)));
        app.add_systems(PostStartup, spawn_initial_citizens.after(AfterBuildingSpawn).run_if(in_state(GameStage::Playing)));
        // app.add_systems(Update, (spawn_citizen, ));
        app.add_systems(FixedUpdate, update_citizens.run_if(in_state(GameStage::Playing)));
        app.insert_resource(Time::<Virtual>::from_max_delta(Duration::from_secs(10)));
    }
}
