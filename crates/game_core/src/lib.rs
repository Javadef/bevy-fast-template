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
    pub min_fps: f32,
    pub max_fps: f32,
    pub avg_frame_time_ms: f32,
}

impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            fps: 0.0,
            frame_count: 0,
            timer: 0.0,
            min_fps: f32::MAX,
            max_fps: 0.0,
            avg_frame_time_ms: 0.0,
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
// 3D CAMERA COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub radius: f32,
    pub pitch: f32,  // Rotation around X axis (up/down)
    pub yaw: f32,    // Rotation around Y axis (left/right)
    // Target values for smooth interpolation
    pub target_focus: Vec3,
    pub target_radius: f32,
    pub target_pitch: f32,
    pub target_yaw: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        let focus = Vec3::ZERO;
        let radius = 15.0;
        let pitch = 0.6;
        let yaw = 0.785; // 45 degrees
        Self {
            focus,
            radius,
            pitch,
            yaw,
            target_focus: focus,
            target_radius: radius,
            target_pitch: pitch,
            target_yaw: yaw,
        }
    }
}

#[derive(Component)]
pub struct CameraController {
    pub pan_speed: f32,
    pub orbit_speed: f32,
    pub zoom_speed: f32,
    pub keyboard_pan_speed: f32,
    pub smoothing: f32, // Interpolation factor (0-1)
    pub min_radius: f32,
    pub max_radius: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            pan_speed: 0.02,
            orbit_speed: 0.005,
            zoom_speed: 0.5,
            keyboard_pan_speed: 8.0,
            smoothing: 0.15,
            min_radius: 5.0,
            max_radius: 50.0,
            min_pitch: 0.1,
            max_pitch: 1.5,
        }
    }
}

// ============================================================================
// TERRAIN & BUILDING COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct Terrain;

#[derive(Component)]
pub struct Building {
    pub building_type: BuildingType,
}

#[derive(Clone, Copy, PartialEq)]
pub enum BuildingType {
    Wall,
    Tower,
    House,
}

#[derive(Component)]
pub struct Selectable;

#[derive(Component)]
pub struct Selected;

// ============================================================================
// INTERACTION COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct Draggable;

#[derive(Component)]
pub struct Dragging {
    pub offset: Vec3,
}

#[derive(Resource, Default)]
pub struct DragState {
    pub is_dragging: bool,
}

// ============================================================================
// UI COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct PerformanceOverlay;

#[derive(Resource)]
pub struct UiSettings {
    pub show_performance: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            show_performance: true,
        }
    }
}
