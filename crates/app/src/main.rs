//! Minimal binary entry point.
//! Keep this file tiny - it rarely needs changes.

use bevy::prelude::*;
use game_core::GameSettings;
use plugins::GamePlugin;

fn main() {
    // Load settings and set graphics backend before app starts
    let settings = GameSettings::load();
    std::env::set_var("WGPU_BACKEND", settings.graphics_backend.env_value());
    
    App::new()
        .add_plugins(GamePlugin)
        .run();
}
