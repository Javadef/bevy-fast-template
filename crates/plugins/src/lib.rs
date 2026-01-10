//! Bevy Plugins - registers systems with the app.
//! Thin wiring layer - rarely changes after setup.

use bevy::prelude::*;
use game_core::{FpsCounter, GameTime};
use systems::*;

// ============================================================================
// MAIN GAME PLUGIN
// ============================================================================

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Core Bevy plugins with minimal features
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
            // Resources
            .init_resource::<GameTime>()
            .init_resource::<FpsCounter>()
            // Sub-plugins
            .add_plugins((CoreSystemsPlugin, InputPlugin));
    }
}

// ============================================================================
// SUB-PLUGINS - Organize by feature
// ============================================================================

struct CoreSystemsPlugin;

impl Plugin for CoreSystemsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, (setup_camera, spawn_player))
            .add_systems(
                Update,
                (
                    movement_system,
                    update_game_time,
                    fps_counter_system,
                ),
            );
    }
}

struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, keyboard_input);
    }
}
