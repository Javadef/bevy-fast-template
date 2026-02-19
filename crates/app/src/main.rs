//! Minimal binary entry point.
//! Keep this file tiny - it rarely needs changes.

use bevy::prelude::*;
use game_core::GameSettings;
use plugins::GamePlugin;

fn main() {
    // Load settings
    let settings = GameSettings::load_or_default();
    
    // We're using custom Vulkan renderer now, no need for WGPU_BACKEND
    let _ = settings; // Settings will be used later for renderer configuration
    
    App::new()
        .add_plugins(GamePlugin)
        .run();
}
