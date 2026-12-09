use std::any::Any;

use crate::{
    GameConfig, GameStage,
    asset_loader::SceneAssets,
    building::Building,
    paths::{Road, RoadGrid, SetPathBoundary},
    util::get_distance_to_cursor,
    world::Ground,
};
use bevy::{
    color::palettes::css::RED, input::mouse::MouseButtonInput, picking::window, prelude::*,
};
#[derive(Clone, PartialEq, Reflect)]
pub enum BrushType {
    Road,
    Building,
    Zone,
}
#[derive(Component)]
pub struct PreviewMarker;
#[derive(Component)]
pub struct BrushBoundary(Vec2);

#[derive(Message)]
pub struct BrushChanged(pub BrushType);

pub struct BrushPlugin;
#[derive(Component, Reflect)]
pub struct Brush(BrushType);

fn spawn_brush(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<GameConfig>,
    scene_assets: Res<SceneAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    // let's try to use local state as much as possible
    commands.spawn((
        Brush(BrushType::Road),
        Transform::default(),
        WorldAssetRoot(scene_assets.roads.get(0).unwrap().clone()),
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
    commands.spawn((
        // WorldAssetRoot(scene_assets.road.clone()),
        PreviewMarker,
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: RED.into(),
            ..Default::default()
        })),
        Building,
        Visibility::Hidden,
        Transform {
            translation: Vec3::new(0., 0., 0.0),
            ..default()
        },
    ));
}
fn on_brush_change(
    scene_assets: Res<SceneAssets>,
    mut commands: Commands,
    mut reader: MessageReader<BrushChanged>,
    mut state: ResMut<GameConfig>,
    mut brush: Single<Entity, With<Brush>>,
) {
    for event in reader.read() {
        // this code SUCKS. but oh well.
        commands
            .entity(*brush)
            .insert(WorldAssetRoot(scene_assets.roads.get(0).unwrap().clone()));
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
    state: Res<GameConfig>,
    mut road_boundary_writer: MessageWriter<SetPathBoundary>,
    mut item: Single<(&Mesh3d, &mut Transform, &mut Visibility), With<PreviewMarker>>,
) {
    if let Some(dist) = get_distance_to_cursor(&window, &camera_query, &ground)
        && state.brush_enabled
        && mouse.just_pressed(MouseButton::Left)
    {
        match state.brush_type {
            BrushType::Road => {
                item.1.translation.x = 3.0;
                let Some(dist) = get_distance_to_cursor(&window, &camera_query, &ground) else {
                    return;
                };
                road_boundary_writer.write(SetPathBoundary(dist.xz()));
                if (*item.2 == Visibility::Visible) {
                    *item.2 = Visibility::Hidden;
                } else {
                    *item.2 = Visibility::Visible;
                }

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
    window: Single<&Window>,
    mut gizmos: Gizmos,
    mut item: Single<(&Mesh3d, &mut Transform), With<PreviewMarker>>,
    mut evr_cursor: MessageReader<CursorMoved>,
) {
    for evt in evr_cursor.read() {
        // dbg!(evt);
        let Some(dist) = get_distance_to_cursor(&window, &camera_query, &ground) else {
            return;
        };
        item.1.scale.x = dist.x.abs();
    }
}

impl Plugin for BrushPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Brush>();
        app.add_systems(Startup, spawn_brush.run_if(in_state(GameStage::Playing)));
        app.add_systems(
            Update,
            (
                move_brush,
                handle_brush_press,
                on_brush_change,
                update_brush_position,
            )
                .run_if(in_state(GameStage::Playing)),
        );
    }
}
