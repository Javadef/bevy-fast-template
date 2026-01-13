//! ECS Systems - SIMPLIFIED for getting stylized rendering working.
//!
//! Goal: Minimal systems to render ONE cel-shaded cube.

use bevy::prelude::*;
use bevy::core_pipeline::tonemapping::Tonemapping;
use game_core::{
    CameraController, DragState, FpsCounter, GameTime,
    OrbitCamera, StylizedMaterial, stylized_with_params,
};

// ============================================================================
// SETUP SYSTEMS
// ============================================================================

pub fn setup_camera(mut commands: Commands) {
    // 3D camera for scene
    commands.spawn((
        Camera3d::default(),
        Tonemapping::AcesFitted, // Use ACES (no extra feature needed)
        Transform::from_xyz(0.0, 8.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        OrbitCamera::default(),
        CameraController::default(),
    ));
}

pub fn setup_lighting(mut commands: Commands) {
    // Main directional light (sun)
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.85),
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.4, 0.0)),
    ));

    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.9, 0.85, 0.8),
        brightness: 300.0,
    });
}

/// THE KEY SYSTEM: Setup scene with StylizedMaterial
pub fn setup_stylized_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stylized_materials: ResMut<Assets<StylizedMaterial>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground plane (standard material - just for reference)
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::new(20.0, 20.0)))),
        MeshMaterial3d(standard_materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.5, 0.25),
            perceptual_roughness: 0.9,
            ..default()
        })),
    ));

    // =========================================================================
    // STYLIZED CUBE - This is the test!
    // If this renders with cel-shading, the material system works.
    // =========================================================================
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 2.0, 2.0))),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.85, 0.35, 0.3, 1.0],  // Terracotta red
            4.0,                      // 4 cel-shading bands
            3.0,                      // rim power
            0.5,                      // rim intensity
            0.6,                      // SSS intensity
            [1.0, 0.5, 0.3],         // SSS color (warm)
            0.5,                      // AO strength
        ))),
        Transform::from_xyz(0.0, 1.0, 0.0),
    ));

    // Second cube to compare
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.5, 1.5, 1.5))),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.3, 0.5, 0.8, 1.0],    // Blue
            3.0,                      // 3 cel-shading bands
            2.0,                      // rim power
            0.4,                      // rim intensity
            0.3,                      // SSS intensity
            [0.4, 0.6, 1.0],         // SSS color (cool)
            0.4,                      // AO strength
        ))),
        Transform::from_xyz(3.0, 0.75, 2.0),
    ));

    // Sphere for comparison
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.0).mesh().ico(4).unwrap())),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.9, 0.8, 0.3, 1.0],    // Yellow/gold
            5.0,                      // 5 cel-shading bands
            2.5,                      // rim power
            0.6,                      // rim intensity
            0.7,                      // SSS intensity
            [1.0, 0.9, 0.5],         // SSS color
            0.3,                      // AO strength
        ))),
        Transform::from_xyz(-3.0, 1.0, 1.0),
    ));

    println!("✅ Stylized scene setup complete!");
    println!("   Look for cel-shaded objects with visible bands.");
    println!("   If you see flat colors, the shader isn't working.");
}

// ============================================================================
// CAMERA SYSTEMS
// ============================================================================

pub fn camera_orbit_system(
    mut query: Query<(&mut OrbitCamera, &CameraController)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<bevy::input::mouse::MouseMotion>,
    drag_state: Res<DragState>,
) {
    if drag_state.is_dragging {
        mouse_motion.clear();
        return;
    }
    
    let Ok((mut orbit, controller)) = query.get_single_mut() else { return };
    
    if mouse_buttons.pressed(MouseButton::Right) {
        for motion in mouse_motion.read() {
            orbit.target_yaw -= motion.delta.x * controller.orbit_speed;
            orbit.target_pitch += motion.delta.y * controller.orbit_speed;
            orbit.target_pitch = orbit.target_pitch.clamp(controller.min_pitch, controller.max_pitch);
        }
    }
}

pub fn camera_zoom_system(
    mut query: Query<(&mut OrbitCamera, &CameraController)>,
    mut scroll_events: EventReader<bevy::input::mouse::MouseWheel>,
) {
    let Ok((mut orbit, controller)) = query.get_single_mut() else { return };
    
    for event in scroll_events.read() {
        orbit.target_radius -= event.y * controller.zoom_speed;
        orbit.target_radius = orbit.target_radius.clamp(controller.min_radius, controller.max_radius);
    }
}

pub fn camera_update_transform_system(
    mut query: Query<(&mut OrbitCamera, &mut Transform, &CameraController)>,
    time: Res<Time>,
) {
    let Ok((mut orbit, mut transform, controller)) = query.get_single_mut() else { return };
    
    let factor = 1.0 - (1.0 - controller.smoothing).powf(time.delta_secs() * 60.0);
    
    orbit.focus = orbit.focus.lerp(orbit.target_focus, factor);
    orbit.radius = orbit.radius + (orbit.target_radius - orbit.radius) * factor;
    orbit.pitch = orbit.pitch + (orbit.target_pitch - orbit.pitch) * factor;
    orbit.yaw = orbit.yaw + (orbit.target_yaw - orbit.yaw) * factor;
    
    let camera_pos = orbit.focus + Vec3::new(
        orbit.radius * orbit.pitch.cos() * orbit.yaw.sin(),
        orbit.radius * orbit.pitch.sin(),
        orbit.radius * orbit.pitch.cos() * orbit.yaw.cos(),
    );
    
    transform.translation = camera_pos;
    transform.look_at(orbit.focus, Vec3::Y);
}

pub fn camera_reset_system(
    mut query: Query<&mut OrbitCamera>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    let Ok(mut orbit) = query.get_single_mut() else { return };
    
    if keyboard.just_pressed(KeyCode::Home) {
        orbit.target_focus = Vec3::ZERO;
        orbit.target_radius = 15.0;
        orbit.target_pitch = 0.6;
        orbit.target_yaw = 0.785;
    }
}

// ============================================================================
// UTILITY SYSTEMS
// ============================================================================

pub fn update_game_time(time: Res<Time>, mut game_time: ResMut<GameTime>) {
    game_time.elapsed += time.delta_secs();
}

pub fn fps_counter_system(time: Res<Time>, mut fps: ResMut<FpsCounter>) {
    fps.frame_count += 1;
    fps.timer += time.delta_secs();

    if fps.timer >= 1.0 {
        fps.fps = fps.frame_count as f32 / fps.timer;
        fps.avg_frame_time_ms = (fps.timer / fps.frame_count as f32) * 1000.0;
        
        println!("FPS: {:.0} | Frame: {:.2}ms", fps.fps, fps.avg_frame_time_ms);
        
        fps.frame_count = 0;
        fps.timer = 0.0;
    }
}
