use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy_svg::prelude::Svg;
use serde::Deserialize;

use crate::{AssetLoadingStatus, GameStage, ui::{LoadingState, LoadingStateChange, NotificationEmitted}};

#[derive(Resource, Debug, Default)]
pub struct SceneAssets {
    pub citizen_archetypes: Handle<CitizenArchetypeFile>,
    pub citizens: Vec<Handle<WorldAsset>>,
    pub roads: Vec<Handle<WorldAsset>>,
    pub buildings: Vec<Handle<WorldAsset>>,
    pub loading_spinner: Handle<WorldAsset>,
    pub logo: Handle<Svg>,
    _road_manifest: Handle<AssetListManifest>,
    _building_manifest: Handle<AssetListManifest>
}
pub struct AssetLoaderPlugin;
impl Plugin for AssetLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneAssets>()
            .add_systems(Startup, load_asset_manifests)
            .add_systems(Update, (check_manifest_status, check_when_assets_changed));
    }
}


fn check_when_assets_changed(
    mut assets: Res<Assets<WorldAsset>>,
    mut ev_asset: MessageReader<AssetEvent<WorldAsset>>,
    mut state: ResMut<NextState<GameStage>>,
    mut asset_loading_status: ResMut<AssetLoadingStatus>,
    mut notification_writer: MessageWriter<NotificationEmitted>,
    // mut world: World
) {
    for ev in ev_asset.read() {
        if let AssetEvent::LoadedWithDependencies { id } = ev {
            info!("Loaded dynamic asset: {}", id);
            
            *asset_loading_status.get_mut(id).unwrap() = true;
            if asset_loading_status.iter().find(|item| !*item.1).is_none() {
                state.set(GameStage::InMenu);
                notification_writer.write(NotificationEmitted(String::from("Loaded asset")));
                // world.trigger(LoadingStateChange(LoadingState::AssetsLoaded));
            }
        }
    }
}
fn check_manifest_status(
    mut ev_asset: MessageReader<AssetEvent<AssetListManifest>>,
    mut assets: ResMut<Assets<AssetListManifest>>,
    mut scene_assets: ResMut<SceneAssets>,
    mut asset_loading_status: ResMut<AssetLoadingStatus>,
    asset_server: Res<AssetServer>,
) {
    for ev in ev_asset.read() {
        if let AssetEvent::LoadedWithDependencies { id } = ev {
            assets.iter().for_each(|item| println!("{} {:?}", item.0, item.1));
            let Some(manifest) = assets.get(*id) else {
                continue;
            };
            match manifest.title.to_lowercase().as_str() {
                "roads" => {
                    manifest.items.iter().for_each(|item| {
                        info!("Attempting to load: {}", item.name);
                        let mut asset_id = asset_server.load(item.model.clone());
                        scene_assets
                            .roads
                            .push(asset_id.clone());
                        asset_loading_status.insert(asset_id.id(), false);
                    });
                }
                "buildings" => {
                    manifest.items.iter().for_each(|item| {
                        info!("Attempting to load: {}", item.name);
                        scene_assets
                            .buildings
                            .push(asset_server.load(item.model.clone()));
                    });
                }
                // should never pop up
                manifest_type => {
                    error!("Unknown manifest type {} ", manifest_type);
                }
            }
        }
    }
}
fn load_asset_manifests(mut scene_assets: ResMut<SceneAssets>, asset_server: Res<AssetServer>) {
    let citizen_archetypes: Handle<CitizenArchetypeFile> =
        asset_server.load("citizen.archetype.toml");
    let _road_manifest: Handle<AssetListManifest> = asset_server.load("roads.asset.toml");
    let _building_manifest: Handle<AssetListManifest> = asset_server.load("buildings.asset.toml");
    let mut citizens = Vec::new();
    let mut buildings = Vec::new();
    let mut roads = Vec::new();
    let mut logo = asset_server.load("logo.svg");
    *scene_assets = SceneAssets {
        logo,
        loading_spinner: scene_assets.loading_spinner.clone(),
        buildings,
        citizens,
        roads,
        citizen_archetypes,
        _road_manifest,
        _building_manifest
    };
    info!("Finished queuing up loading of asset manifests");
}
#[derive(Deserialize, Asset, Reflect, Debug)]
pub struct AssetListManifest {
    title: String,
    items: Vec<AssetListing>,
}
#[derive(Deserialize, Reflect, Debug)]
pub struct AssetListing {
    name: String,
    model: String,
}
#[derive(Deserialize, Asset, Reflect, Debug)]
pub struct CitizenArchetypeFile {}
