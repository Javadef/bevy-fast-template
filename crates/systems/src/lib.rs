//! ECS Systems - the code you iterate on most.
//! Isolated crate = only this + app recompile on changes.

use bevy::prelude::*;
use game_core::{CameraController, DragState, Draggable, Dragging, FpsCounter, GameTime, OrbitCamera, PerformanceOverlay, UiSettings};

// ============================================================================
// SETUP SYSTEMS
// ============================================================================

pub fn setup_camera(mut commands: Commands) {
    // 3D camera for scene
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 8.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        OrbitCamera::default(),
        CameraController::default(),
    ));
    
    // 2D camera for UI text overlay
    commands.spawn((
        Camera2d,
        Transform::from_xyz(0.0, 0.0, 1000.0),
        Camera {
            order: 1, // Render after 3D
            clear_color: ClearColorConfig::None,
            ..default()
        },
    ));
}

pub fn setup_lighting(mut commands: Commands) {
    // Directional light (sun)
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.9),
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.5, 0.0)),
    ));

    // Ambient light
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.7, 0.8, 1.0),
        brightness: 0.3,
    });
}

pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::new(20.0, 20.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.4, 0.7, 0.3),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Example building cube (draggable)
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 3.0, 2.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.8, 0.7),
            perceptual_roughness: 0.8,
            ..default()
        })),
        Transform::from_xyz(0.0, 1.5, 0.0),
        Draggable,
    ));
}

pub fn setup_performance_ui(mut commands: Commands) {
    // FPS text - positioned by update system
    commands.spawn((
        Text2d::new("FPS: 0"),
        TextFont {
            font_size: 22.0,
            ..default()
        },
        TextColor(Color::srgb(0.0, 1.0, 0.0)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        bevy::sprite::Anchor::TopLeft,
        PerformanceOverlay,
    ));
    
    // Help text at bottom
    commands.spawn((
        Text2d::new("RMB: Orbit | Scroll: Zoom | LMB: Drag cube | R: Reset"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 0.0)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        bevy::sprite::Anchor::BottomCenter,
        HelpText,
    ));
}

#[derive(Component)]
pub struct HelpText;

/// Position UI text based on window size (runs every frame)
pub fn position_ui_text(
    windows: Query<&Window>,
    mut fps_query: Query<&mut Transform, (With<PerformanceOverlay>, Without<HelpText>)>,
    mut help_query: Query<&mut Transform, (With<HelpText>, Without<PerformanceOverlay>)>,
) {
    let window = windows.single();
    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;
    
    // Position FPS in top-left corner
    for mut transform in &mut fps_query {
        transform.translation.x = -half_w + 15.0;
        transform.translation.y = half_h - 15.0;
    }
    
    // Position help text at bottom center
    for mut transform in &mut help_query {
        transform.translation.x = 0.0;
        transform.translation.y = -half_h + 25.0;
    }
}

// ============================================================================
// CAMERA CONTROL SYSTEMS
// ============================================================================

/// Handles orbit rotation with right mouse button
pub fn camera_orbit_system(
    mut query: Query<(&mut OrbitCamera, &CameraController)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<bevy::input::mouse::MouseMotion>,
    drag_state: Res<DragState>,
) {
    // Don't orbit while dragging objects
    if drag_state.is_dragging {
        mouse_motion.clear();
        return;
    }
    
    let (mut orbit, controller) = query.single_mut();
    
    if mouse_buttons.pressed(MouseButton::Right) {
        for motion in mouse_motion.read() {
            orbit.target_yaw -= motion.delta.x * controller.orbit_speed;
            orbit.target_pitch += motion.delta.y * controller.orbit_speed;
            orbit.target_pitch = orbit.target_pitch.clamp(controller.min_pitch, controller.max_pitch);
        }
    }
}

/// Handles zoom with mouse wheel
pub fn camera_zoom_system(
    mut query: Query<(&mut OrbitCamera, &CameraController)>,
    mut scroll_events: EventReader<bevy::input::mouse::MouseWheel>,
) {
    let (mut orbit, controller) = query.single_mut();
    
    for event in scroll_events.read() {
        orbit.target_radius -= event.y * controller.zoom_speed;
        orbit.target_radius = orbit.target_radius.clamp(controller.min_radius, controller.max_radius);
    }
}

/// Smoothly interpolates camera to target values and updates transform
pub fn camera_update_transform_system(
    mut query: Query<(&mut OrbitCamera, &mut Transform, &CameraController)>,
    time: Res<Time>,
) {
    let (mut orbit, mut transform, controller) = query.single_mut();
    
    // Smooth interpolation
    let factor = 1.0 - (1.0 - controller.smoothing).powf(time.delta_secs() * 60.0);
    
    orbit.focus = orbit.focus.lerp(orbit.target_focus, factor);
    orbit.radius = orbit.radius + (orbit.target_radius - orbit.radius) * factor;
    orbit.pitch = orbit.pitch + (orbit.target_pitch - orbit.pitch) * factor;
    orbit.yaw = orbit.yaw + (orbit.target_yaw - orbit.yaw) * factor;
    
    // Calculate camera position from spherical coordinates
    let camera_pos = orbit.focus + Vec3::new(
        orbit.radius * orbit.pitch.cos() * orbit.yaw.sin(),
        orbit.radius * orbit.pitch.sin(),
        orbit.radius * orbit.pitch.cos() * orbit.yaw.cos(),
    );
    
    transform.translation = camera_pos;
    transform.look_at(orbit.focus, Vec3::Y);
}

/// Focus camera on a specific point (can be called from other systems)
#[allow(dead_code)]
pub fn focus_camera_on(orbit: &mut OrbitCamera, target: Vec3) {
    orbit.target_focus = target;
}

/// Reset camera with Home key
pub fn camera_reset_system(
    mut query: Query<&mut OrbitCamera>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    let mut orbit = query.single_mut();
    
    if keyboard.just_pressed(KeyCode::Home) {
        orbit.target_focus = Vec3::ZERO;
        orbit.target_radius = 15.0;
        orbit.target_pitch = 0.6;
        orbit.target_yaw = 0.785;
    }
}

// ============================================================================
// UPDATE SYSTEMS
// ============================================================================

/// Tracks elapsed game time
pub fn update_game_time(time: Res<Time>, mut game_time: ResMut<GameTime>) {
    game_time.elapsed += time.delta_secs();
}

/// Calculates and prints FPS every second
pub fn fps_counter_system(time: Res<Time>, mut fps: ResMut<FpsCounter>) {
    fps.frame_count += 1;
    fps.timer += time.delta_secs();

    if fps.timer >= 1.0 {
        fps.fps = fps.frame_count as f32 / fps.timer;
        fps.avg_frame_time_ms = (fps.timer / fps.frame_count as f32) * 1000.0;
        fps.min_fps = fps.min_fps.min(fps.fps);
        fps.max_fps = fps.max_fps.max(fps.fps);
        fps.frame_count = 0;
        fps.timer = 0.0;
    }
}

/// Updates performance overlay UI
pub fn update_performance_ui(
    fps: Res<FpsCounter>,
    mut query: Query<&mut Text2d, With<PerformanceOverlay>>,
) {
    for mut text in &mut query {
        let min = if fps.min_fps == f32::MAX { fps.fps } else { fps.min_fps };
        **text = format!(
            "FPS: {:.0} | {:.1}ms | Min:{:.0} Max:{:.0}",
            fps.fps,
            fps.avg_frame_time_ms,
            min,
            fps.max_fps,
        );
    }
}

/// Toggle performance UI with F3
pub fn toggle_performance_ui(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut ui_settings: ResMut<UiSettings>,
) {
    if keyboard.just_pressed(KeyCode::F3) {
        ui_settings.show_performance = !ui_settings.show_performance;
    }
}

// ============================================================================
// INTERACTION SYSTEMS
// ============================================================================

/// Start dragging a cube with left click
pub fn drag_start_system(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    draggables: Query<(Entity, &Transform), (With<Draggable>, Without<Dragging>)>,
    mut drag_state: ResMut<DragState>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }
    
    let window = windows.single();
    let Some(cursor_pos) = window.cursor_position() else { return };
    let Ok((camera, camera_transform)) = cameras.get_single() else { return };
    
    // Cast ray from cursor
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else { return };
    
    // Check intersection with draggables (simple distance check)
    for (entity, transform) in &draggables {
        let to_cube = transform.translation - ray.origin;
        let proj = to_cube.dot(*ray.direction);
        if proj < 0.0 { continue; }
        
        let closest_point = ray.origin + *ray.direction * proj;
        let distance = (closest_point - transform.translation).length();
        
        // If close enough to cube center (rough bounding sphere)
        if distance < 2.5 {
            commands.entity(entity).insert(Dragging {
                offset: transform.translation - closest_point,
            });
            drag_state.is_dragging = true;
            break;
        }
    }
}

/// Move dragged object with mouse
pub fn drag_move_system(
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut dragging: Query<(&mut Transform, &Dragging), With<Draggable>>,
) {
    let window = windows.single();
    let Some(cursor_pos) = window.cursor_position() else { return };
    let Ok((camera, camera_transform)) = cameras.get_single() else { return };
    
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else { return };
    
    for (mut transform, dragging) in &mut dragging {
        // Intersect ray with Y=1.5 plane (cube height)
        let t = (1.5 - ray.origin.y) / ray.direction.y;
        if t > 0.0 {
            let hit_point = ray.origin + *ray.direction * t;
            transform.translation = hit_point + dragging.offset;
            transform.translation.y = 1.5; // Keep at fixed height
        }
    }
}

/// Stop dragging on mouse release
pub fn drag_end_system(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    dragging: Query<Entity, With<Dragging>>,
    mut drag_state: ResMut<DragState>,
) {
    if mouse_buttons.just_released(MouseButton::Left) {
        for entity in &dragging {
            commands.entity(entity).remove::<Dragging>();
        }
        drag_state.is_dragging = false;
    }
}

/// Reset cube position with R key
pub fn reset_cube_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cubes: Query<&mut Transform, With<Draggable>>,
) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        for mut transform in &mut cubes {
            transform.translation = Vec3::new(0.0, 1.5, 0.0);
        }
    }
}
