use bevy::prelude::*;
use serde::Deserialize;

use crate::GameStage;

#[derive(Resource, Debug, Default)]
pub struct SceneAssets {
    pub citizen_archetypes: Handle<CitizenArchetypeFile>,
    pub citizens: Vec<Handle<WorldAsset>>,
    pub roads: Vec<Handle<WorldAsset>>,
    pub buildings: Vec<Handle<WorldAsset>>,
    pub loading_spinner: Handle<WorldAsset>,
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
    mut ev_asset: MessageReader<AssetEvent<WorldAsset>>,
    mut state: ResMut<NextState<GameStage>>,
) {
    for ev in ev_asset.read() {
        if let AssetEvent::LoadedWithDependencies { id } = ev {
            info!("Loaded dynamic asset: {}", id);
            state.set(GameStage::InMenu);
        }
    }
}
fn check_manifest_status(
    mut ev_asset: MessageReader<AssetEvent<AssetListManifest>>,
    mut assets: ResMut<Assets<AssetListManifest>>,
    mut scene_assets: ResMut<SceneAssets>,
    asset_server: Res<AssetServer>,
) {
    for ev in ev_asset.read() {
        info!("{:?}", ev);
        if let AssetEvent::LoadedWithDependencies { id } = ev {
            assets.iter().for_each(|item| println!("{} {:?}", item.0, item.1));
            let Some(manifest) = assets.get(*id) else {
                continue;
            };

            match manifest.title.to_lowercase().as_str() {
                "roads" => {
                    manifest.items.iter().for_each(|item| {
                        info!("Attempting to load: {}", item.name);
                        scene_assets
                            .roads
                            .push(asset_server.load(item.model.clone()));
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
                    info!("Unknown manifest type {} ", manifest_type);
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

    *scene_assets = SceneAssets {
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
