use bevy::{
    input::{
        keyboard::KeyboardInput,
        mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    }, prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::GameStage;

pub struct CameraPlugin;

const CAMERA_DELTA_MULTIPLIER: f32 = 0.05;

//TODO: add another camera so it can be used as a layer

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera2d::default(),
        Camera {
            order: 1,
            ..Default::default()
        },
        Transform::from_xyz(15.0, 20.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
fn handle_keyboard(
    mut camera_transform: Single<&mut Transform, With<Camera3d>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    time: Res<Time>,
) {
    //TODO scale by delta time
    let camera_speed = 0.25 * time.delta_secs();
    // camera_transform.translation.x += if (keyboard.pressed(KeyCode::ArrowUp)): camera_speed else 0.;
    camera_transform.translation.x += if keyboard.pressed(KeyCode::ArrowUp) {
        -time.delta_secs() * 20.
    } else {
        0.
    };
    camera_transform.translation.x += if keyboard.pressed(KeyCode::ArrowDown) {
        time.delta_secs() * 20.
    } else {
        0.
    };
    camera_transform.translation.z += if keyboard.pressed(KeyCode::ArrowRight) {
        -time.delta_secs() * 20.
    } else {
        0.
    };
    camera_transform.translation.z += if keyboard.pressed(KeyCode::ArrowLeft) {
        time.delta_secs() * 20.
    } else {
        0.
    };
    let max_translation = 40. * Vec3::ONE;
    camera_transform.translation = (camera_transform.translation + 0.5 * max_translation)
        .clamp(Vec3::ZERO, max_translation)
        - 0.5 * max_translation;

    // for mouse_wheel_event in mouse_wheel_events.read() {
    //     let cursor_position = windows.single().unwrap().cursor_position();

    //     if let Some(mut pos) = cursor_position {
    //         // brush_position.translation = Vec3::new(pos.x, pos.y, 0.);
    //         if mouse_wheel_event.y.is_sign_negative() {
    //         camera_transform.translation.x += (camera_transform.translation.x - pos.x);
    //         camera_transform.translation.y += (camera_transform.translation.y - pos.y);

    //         } else {
    //         camera_transform.translation.x -= (camera_transform.translation.x / pos.x) * 10.0;
    //         camera_transform.translation.y -= (camera_transform.translation.y / pos.y) * 10.0;

    //         }
    //     }

    // }
}
fn handle_mouse(
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    mut evr_cursor: MessageReader<CursorMoved>,
    mut mouse_button_events: Res<ButtonInput<MouseButton>>,
    mut camera_transform: Single<&mut Transform, With<Camera3d>>,
    mut time: Res<Time>,
    mut cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if mouse_button_events.pressed(MouseButton::Middle) {
        cursor_options.grab_mode = CursorGrabMode::Confined;
        for evt in evr_cursor.read() {
            if let Some(delta) = evt.delta {
                camera_transform.rotate_y(delta.x * CAMERA_DELTA_MULTIPLIER);
                camera_transform.rotate_z(delta.x * CAMERA_DELTA_MULTIPLIER);
                camera_transform.rotate_x(delta.y * CAMERA_DELTA_MULTIPLIER);
                info!("{:?}", delta);
            }
        }
    }
    if mouse_button_events.just_released(MouseButton::Middle) {
        cursor_options.grab_mode = CursorGrabMode::None;
    }
    for evt in mouse_wheel_events.read() {
        
        match evt.unit {
            MouseScrollUnit::Line => match (evt.y.is_sign_positive()) {
                true => camera_transform.translation.y += 2.,
                false => {
                    camera_transform.translation.y = f32::clamp(camera_transform.translation.y - 2., 4., camera_transform.translation.y + 400.);
                }
            },
            ///TODO: customize this value for laptop trackpads to have a better experience.
            MouseScrollUnit::Pixel => match (evt.y.is_sign_positive()) {
                true => camera_transform.translation.y += 3.,
                false => camera_transform.translation.y -= 3.,
            },
        }
    }
}
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera);
        app.add_systems(Update, (handle_keyboard, handle_mouse).run_if(in_state(GameStage::Playing)));
    }
}
