//! Bevy Plugins - registers systems with the app.
//! Thin wiring layer - rarely changes after setup.

use bevy::prelude::*;
use game_core::{DragState, FpsCounter, GameTime, UiSettings};
use systems::*;

// ============================================================================
// MAIN GAME PLUGIN
// ============================================================================

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Core Bevy plugins with minimal features
            .add_plugins(
                DefaultPlugins
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: "Fast Bevy Template".into(),
                            resolution: (800.0, 600.0).into(),
                            present_mode: bevy::window::PresentMode::AutoNoVsync,
                            ..default()
                        }),
                        ..default()
                    })
                    // Disable asset processing for faster startup
                    .set(AssetPlugin {
                        watch_for_changes_override: Some(false),
                        ..default()
                    }),
            )
            // Diagnostics for performance tracking
            .add_plugins((
                bevy::diagnostic::FrameTimeDiagnosticsPlugin,
                bevy::diagnostic::EntityCountDiagnosticsPlugin,
            ))
            // Resources
            .init_resource::<GameTime>()
            .init_resource::<FpsCounter>()
            .init_resource::<UiSettings>()
            .init_resource::<DragState>()
            // Sub-plugins
            .add_plugins((CoreSystemsPlugin, InputPlugin, UiPlugin, InteractionPlugin));
    }
}

// ============================================================================
// SUB-PLUGINS - Organize by feature
// ============================================================================

struct CoreSystemsPlugin;

impl Plugin for CoreSystemsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, (
                setup_camera,
                setup_lighting,
                setup_scene,
            ))
            .add_systems(
                Update,
                (
                    // Camera control systems
                    camera_orbit_system,
                    camera_zoom_system,
                    camera_reset_system,
                    camera_update_transform_system,
                    // Other systems
                    update_game_time,
                    fps_counter_system,
                ),
            );
    }
}

struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, _app: &mut App) {
        // Input handling is integrated into other systems
    }
}

struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_performance_ui)
            .add_systems(Update, (
                position_ui_text,
                update_performance_ui,
                toggle_performance_ui,
            ));
    }
}

struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            drag_start_system,
            drag_move_system,
            drag_end_system,
            reset_cube_system,
        ));
    }
}
