//! Core game types - Resources, Components, States.
//! NO SYSTEMS HERE - keeps compilation isolated.

use bevy::prelude::*;

// ============================================================================
// GAME STATES
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
}

// ============================================================================
// RESOURCES
// ============================================================================

#[derive(Resource, Default)]
pub struct GameTime {
    pub elapsed: f32,
}

#[derive(Resource)]
pub struct FpsCounter {
    pub fps: f32,
    pub frame_count: u32,
    pub timer: f32,
}

impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            fps: 0.0,
            frame_count: 0,
            timer: 0.0,
        }
    }
}

// ============================================================================
// COMPONENTS - Plain structs, no derive macros beyond Component
// ============================================================================

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

impl Velocity {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Component)]
pub struct Speed(pub f32);

// ============================================================================
// BUNDLES - Group components for spawning
// ============================================================================

#[derive(Bundle)]
pub struct PlayerBundle {
    pub player: Player,
    pub velocity: Velocity,
    pub speed: Speed,
    pub sprite: Sprite,
    pub transform: Transform,
}

impl Default for PlayerBundle {
    fn default() -> Self {
        Self {
            player: Player,
            velocity: Velocity::new(100.0, 80.0),
            speed: Speed(200.0),
            sprite: Sprite {
                color: Color::srgb(0.2, 0.7, 1.0),
                custom_size: Some(Vec2::new(50.0, 50.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
        }
    }
}
