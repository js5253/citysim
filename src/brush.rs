use std::any::Any;

use crate::{
    GameState,
    asset_loader::SceneAssets,
    building::Building,
    paths::{Road, RoadGrid, SetPathBoundary},
    ui::GridMarker,
    world::Ground,
};
use bevy::{input::mouse::MouseButtonInput, picking::window, prelude::*};
#[derive(Clone, PartialEq, Reflect)]
pub enum BrushType {
    Road,
    Building,
    Zone,
}

#[derive(Message)]
pub struct BrushChanged(pub BrushType);

pub struct BrushPlugin;
#[derive(Component, Reflect)]
pub struct Brush(BrushType);

fn spawn_brush(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<GameState>,
    scene_assets: Res<SceneAssets>,
) {
    // let's try to use local state as much as possible
    commands.spawn((
        Brush(BrushType::Road),
        Transform::default(),
        WorldAssetRoot(scene_assets.road.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::LinearRgba(LinearRgba {
                red: 0.8,
                green: 0.2,
                blue: 0.4,
                alpha: 0.7,
            }),
            ..default()
        })),
    ));
}
fn on_brush_change(
    scene_assets: Res<SceneAssets>,
    mut commands: Commands,
    mut reader: MessageReader<BrushChanged>,
    mut state: ResMut<GameState>,
    mut brush: Single<Entity, With<Brush>>,
) {
    for event in reader.read() {
        // this code SUCKS. but oh well.
        commands
            .entity(*brush)
            .insert(WorldAssetRoot(scene_assets.road.clone()));
        state.brush_type = event.0.clone();
    }
}
fn update_brush_position(
    mut position: Single<&mut Transform, With<Brush>>,
    windows: Query<&Window>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
    ground: Single<&GlobalTransform, With<Ground>>,
) {
}
fn handle_brush_press(
    mouse: Res<ButtonInput<MouseButton>>,
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
    window: Single<&Window>,
    ground: Single<&GlobalTransform, With<Ground>>,
    camera_query: Single<(&Camera, &GlobalTransform)>,
    state: Res<GameState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut road_boundary_writer: MessageWriter<SetPathBoundary>,
) {
    let Some(cursor_position) = window.cursor_position() else {
        return;
    };
    let (camera, camera_transform) = *camera_query;

    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else {
        return;
    };
    let Some(distance) =
        ray.intersect_plane(ground.translation(), InfinitePlane3d::new(ground.up()))
    else {
        return;
    };
    let point = ray.get_point(distance);
    if state.brush_enabled && mouse.just_pressed(MouseButton::Left) {
        match state.brush_type {
            BrushType::Road => {
                road_boundary_writer.write(SetPathBoundary(point.xy()));

                commands.spawn((
                    WorldAssetRoot(scene_assets.road.clone()),
                    Building,
                    Transform {
                        translation: Vec3::new(point.x, point.y, 0.0),
                        ..default()
                    },
                ));

                // here, write code for previewing the road - can be similar to actual paths.rs code,
                // just with a PathPreviewMarker and less visual prominence
            }
            BrushType::Building => {}
            _ => {}
        }
    }
}
fn move_brush(
    camera_query: Single<(&Camera, &GlobalTransform)>,
    ground: Single<&GlobalTransform, With<Ground>>,
    windows: Query<&Window>,
    mut gizmos: Gizmos,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut evr_cursor: MessageReader<CursorMoved>,
) {
    for evt in evr_cursor.read() {}
}

impl Plugin for BrushPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Brush>();
        app.add_systems(Startup, spawn_brush);
        app.add_systems(
            Update,
            (
                move_brush,
                handle_brush_press,
                on_brush_change,
                update_brush_position,
            ),
        );
    }
}
