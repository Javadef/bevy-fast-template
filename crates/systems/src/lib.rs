//! ECS Systems - the code you iterate on most.
//! Isolated crate = only this + app recompile on changes.

use bevy::prelude::*;
use game_core::{FpsCounter, GameTime, Player, PlayerBundle, Velocity};

// ============================================================================
// SETUP SYSTEMS
// ============================================================================

pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

pub fn spawn_player(mut commands: Commands) {
    commands.spawn(PlayerBundle::default());
}

// ============================================================================
// UPDATE SYSTEMS
// ============================================================================

/// Moves entities with Velocity component - bounces off screen edges
pub fn movement_system(
    time: Res<Time>,
    windows: Query<&Window>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let window = windows.single();
    let half_w = window.width() / 2.0 - 25.0;
    let half_h = window.height() / 2.0 - 25.0;

    for (mut transform, mut velocity) in &mut query {
        // Move
        transform.translation.x += velocity.x * time.delta_secs();
        transform.translation.y += velocity.y * time.delta_secs();

        // Bounce off edges
        if transform.translation.x.abs() > half_w {
            velocity.x = -velocity.x;
            transform.translation.x = transform.translation.x.clamp(-half_w, half_w);
        }
        if transform.translation.y.abs() > half_h {
            velocity.y = -velocity.y;
            transform.translation.y = transform.translation.y.clamp(-half_h, half_h);
        }
    }
}

/// Tracks elapsed game time
pub fn update_game_time(time: Res<Time>, mut game_time: ResMut<GameTime>) {
    game_time.elapsed += time.delta_secs();
}

/// Calculates and prints FPS every second
pub fn fps_counter_system(time: Res<Time>, mut fps: ResMut<FpsCounter>) {
    fps.frame_count += 1;
    fps.timer += time.delta_secs();

    if fps.timer >= 1.0 {
        fps.fps = fps.frame_count as f32 / fps.timer;
        println!("FPS: {:.1}", fps.fps);
        fps.frame_count = 0;
        fps.timer = 0.0;
    }
}

// ============================================================================
// INPUT SYSTEMS
// ============================================================================

pub fn keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Velocity, With<Player>>,
) {
    for mut velocity in &mut query {
        if keyboard.just_pressed(KeyCode::Space) {
            // Reverse direction on space
            velocity.x = -velocity.x;
            velocity.y = -velocity.y;
        }
    }
}
