//! Bevy Plugins - SIMPLIFIED for getting stylized rendering working.
//! 
//! Goal: ONE cel-shaded cube rendering correctly.

use bevy::prelude::*;
use game_core::{
    DragState, FpsCounter, GameTime, PendingSettings, UiSettings,
    StylizedMaterial,
};
use systems::*;

// ============================================================================
// MAIN GAME PLUGIN - MINIMAL VERSION
// ============================================================================

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Core Bevy plugins
            .add_plugins(
                DefaultPlugins
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: "Stylized Renderer - Step 1: Cel-Shaded Cube".into(),
                            resolution: (1280.0, 720.0).into(),
                            present_mode: bevy::window::PresentMode::AutoVsync,
                            ..default()
                        }),
                        ..default()
                    })
                    .set(AssetPlugin {
                        watch_for_changes_override: Some(true), // Enable hot reload for shaders
                        ..default()
                    }),
            )
            // CRITICAL: Register our custom stylized material
            .add_plugins(MaterialPlugin::<StylizedMaterial>::default())
            // Minimal resources
            .init_resource::<GameTime>()
            .init_resource::<FpsCounter>()
            .init_resource::<UiSettings>()
            .init_resource::<DragState>()
            .init_resource::<PendingSettings>()
            // Minimal systems - just camera and scene
            .add_systems(Startup, (
                setup_camera,
                setup_lighting,
                setup_stylized_scene,
            ))
            .add_systems(Update, (
                camera_orbit_system,
                camera_zoom_system,
                camera_reset_system,
                camera_update_transform_system,
                update_game_time,
                fps_counter_system,
            ));
    }
}
