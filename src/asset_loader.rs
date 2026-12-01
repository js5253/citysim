use bevy::prelude::*;

#[derive(Resource, Debug, Default)]
pub struct SceneAssets {
    pub building_one: Handle<WorldAsset>,
    pub citizen_archetypes: Handle<WorldAsset>,
    pub citizen_one: Handle<WorldAsset>,
    pub road: Handle<WorldAsset>,
    pub loading_spinner: Handle<WorldAsset>

}
pub struct AssetLoaderPlugin;
impl Plugin for AssetLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneAssets>()
        .add_systems(Startup, load_assets);
    }
}
fn load_assets(mut scene_assets: ResMut<SceneAssets>, asset_server: Res<AssetServer>) {
    *scene_assets = SceneAssets {
        loading_spinner: asset_server.load("tube-spinner.svg"),
        citizen_archetypes: asset_server.load("citizen_archetypes.toml"),
        citizen_one: asset_server.load("Player.glb#Scene0"),
        building_one: asset_server.load("Building.glb#Scene0"),
        road: asset_server.load("Road.glb#Scene0"),

    }
}