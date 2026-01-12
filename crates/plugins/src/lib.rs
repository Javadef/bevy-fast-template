//! Bevy Plugins - registers systems with the app.
//! Thin wiring layer - rarely changes after setup.

use bevy::prelude::*;
use game_core::{
    DragState, FpsCounter, GameTime, PendingSettings, UiSettings,
    StylizedMaterial, StylizedGroundMaterial, ActiveTool, SunDirection, TimeOfDay,
};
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
                            title: "Stylized Builder - Arcane Style".into(),
                            resolution: (1280.0, 720.0).into(),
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
            // Register custom materials
            .add_plugins(MaterialPlugin::<StylizedMaterial>::default())
            .add_plugins(MaterialPlugin::<StylizedGroundMaterial>::default())
            // Resources (no diagnostics plugin - saves overhead)
            .init_resource::<GameTime>()
            .init_resource::<FpsCounter>()
            .init_resource::<UiSettings>()
            .init_resource::<DragState>()
            .init_resource::<PendingSettings>()
            .init_resource::<ActiveTool>()
            .init_resource::<SunDirection>()
            .init_resource::<TimeOfDay>()
            // Sub-plugins
            .add_plugins((
                CoreSystemsPlugin, 
                InputPlugin, 
                UiPlugin, 
                InteractionPlugin, 
                SettingsPlugin,
                DockPlugin,
                SunDirectionPlugin,
                TimeOfDayPlugin,
            ));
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

struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_settings_menu)
            .add_systems(Update, (
                toggle_settings_menu,
                settings_button_system,
                update_settings_text,
                apply_shadow_settings,
            ));
    }
}

// ============================================================================
// NEW UI PLUGINS
// ============================================================================

struct DockPlugin;

impl Plugin for DockPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_dock)
            .add_systems(Update, (
                dock_hover_animation,
                dock_scale_animation,
                dock_button_click,
            ));
    }
}

struct SunDirectionPlugin;

impl Plugin for SunDirectionPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_sun_direction_dial)
            .add_systems(Update, (
                sun_direction_interaction,
                update_sun_direction_handle,
                update_sun_light,
            ));
    }
}

struct TimeOfDayPlugin;

impl Plugin for TimeOfDayPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_time_of_day_dial)
            .add_systems(Update, (
                time_of_day_interaction,
                update_time_of_day_display,
            ));
    }
}
