use bevy::{color::palettes::css::RED, prelude::*};
use fake::{Fake, faker::address::en::StreetName};

use crate::{asset_loader::SceneAssets, building::Building, ui::GridMarker, util::Alias};

pub struct PathsPlugin;

impl Plugin for PathsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_materials);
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
pub struct SetPathBoundary(pub Vec2);

#[derive(Bundle)]
pub struct RoadBundle {
    mesh: WorldAssetRoot,
    alias: Alias,
    road: Road,
    routable: Routable,
    transform: Transform,
}

fn redraw_potential_road(
    mut road_start_message: MessageReader<SetPathBoundary>,
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut prev_road_boundary: Local<Option<Vec2>>,
) {
    if let Some(boundary) = road_start_message.read().next() {
        // TODO: check here if placing the road is possible before putting it
        let placing_road_possible: bool = true;
        if prev_road_boundary.is_some() {
            dbg!("Spawning at: ", *prev_road_boundary, boundary);
            commands.spawn(RoadBundle {
                mesh: WorldAssetRoot(scene_assets.road.clone()),
                alias: Alias(StreetName().fake()),
                road: Road,
                routable: Routable,
                transform: Transform {
                    translation: Vec3::new(boundary.0.x, boundary.0.y, 0.0),
                    ..default()
                },
            });
            *prev_road_boundary = None;
        } else {
            // probably not the most efficient code.
            *prev_road_boundary = Some(boundary.0);
        }
    }
}
