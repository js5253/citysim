use bevy::prelude::*;

use crate::{asset_loader::SceneAssets, building::Building, ui::GridMarker};

pub struct RoadPlugin;

impl Plugin for RoadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, redraw_potential_road);
    }
}

fn recalculate_paths() {}

// fn setup() {}#[derive(Component)]
#[derive(Component)]
pub struct Road;

#[derive(Component)]
pub struct Routable;

#[derive(Bundle)]
pub struct RoadGrid {
    pub mesh: Mesh2d,
    pub material: MeshMaterial2d<ColorMaterial>,
    pub marker: GridMarker,
}

#[derive(Message, Debug)]
pub struct SetRoadBoundary(pub Vec2);

fn redraw_potential_road(
    mut road_start_message: MessageReader<SetRoadBoundary>,
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
) {
    let mut prev: Option<Vec2> = None;
    if let Some(boundary) = road_start_message.read().next() {
        // TODO: check here if placing the road is possible before putting it
        let placing_road_possible: bool = true;
        if prev != None {
            println!("{:?} - {:?}", prev, boundary);
            commands.spawn((
                WorldAssetRoot(scene_assets.building_one.clone()),
                Building,
                Transform {
                    translation: Vec3::new(boundary.0.x, boundary.0.y, 0.0),
                    ..default()
                },
            ));
        }
        prev = Some(boundary.0);
    }
}
