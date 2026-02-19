//! Test Bevy ECS - Minimal window test
//! 
//! Simple test for Bevy windowing without rendering.

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup() {
    println!("Bevy ECS is running!");
    println!("This is just a test - no rendering here.");
    println!("Use the main app with vulkan_renderer for actual rendering.");
}
