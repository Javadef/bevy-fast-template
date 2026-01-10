//! Minimal binary entry point.
//! Keep this file tiny - it rarely needs changes.

use bevy::prelude::*;
use plugins::GamePlugin;

fn main() {
    App::new()
        .add_plugins(GamePlugin)
        .run();
}
