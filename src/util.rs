use bevy::prelude::*;

use crate::world::Ground;

// things that don't really have a specific use but are still neeced
#[derive(Component, Reflect)]
pub struct Alias(pub String);

pub fn get_distance_to_cursor(window: &Single<&Window>, camera_query: &Single<(&Camera, &GlobalTransform)>,     ground: &Single<&GlobalTransform, With<Ground>>,) -> Option<Vec3> {
    let cursor_position = window.cursor_position()?;
    let camera = camera_query.0;
    let camera_transform = camera_query.1;
    let ray = camera.viewport_to_world(camera_transform, cursor_position).ok()?;
    let distance = ray.intersect_plane(ground.translation(), InfinitePlane3d::new(ground.up()))?;
    // dbg!("Cursor Distance:", distance);
    Some(ray.get_point(distance))
}
