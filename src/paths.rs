use bevy::prelude::*;

use crate::ui::GridMarker;

pub struct RoadPlugin;

impl Plugin for RoadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, recalculate_paths);
    }
}

fn recalculate_paths() {

}

// fn setup() {}#[derive(Component)]
#[derive(Component)]
pub struct Road;

#[derive(Component)]
pub struct Routable;


#[derive(Bundle)]
pub struct RoadGrid {
    pub mesh: Mesh2d,
    pub material: MeshMaterial2d<ColorMaterial>,
    pub marker: GridMarker

}

