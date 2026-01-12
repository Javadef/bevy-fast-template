//! ECS Systems - the code you iterate on most.
//! Isolated crate = only this + app recompile on changes.

use bevy::prelude::*;
use game_core::{
    CameraController, DragState, Draggable, Dragging, FpsCounter, GameTime,
    OrbitCamera, PendingSettings, PerformanceOverlay, SettingType,
    SettingsButton, SettingsMenu, UiSettings, StylizedMaterial, stylized_with_params,
    StylizedGroundMaterial, stylized_ground,
    DockContainer, DockButton, DockTool, ActiveTool,
    SunDirectionWidget, SunDirectionDial, SunDirectionHandle, SunDirection,
    TimeOfDayWidget, TimeOfDayDial, TimeOfDayHandle, TimeText, TimeOfDay,
};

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

pub fn setup_lighting(mut commands: Commands, pending: Res<PendingSettings>) {
    // Directional light (sun) - Tiny Glade style warm lighting
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.85),  // Warm golden sun
            illuminance: 12000.0,  // Slightly softer
            shadows_enabled: pending.settings.shadows_enabled,
            shadow_depth_bias: 0.02,  // Reduce shadow acne
            shadow_normal_bias: 1.8,  // Softer shadow edges
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.4, 0.0)),
    ));

    // Warm ambient light - Tiny Glade cozy feel
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.95, 0.90, 0.80),  // Warm cream ambient
        brightness: 0.35,  // Higher ambient reduces harsh shadows
    });
    
    // Fill light from opposite side (softens shadows)
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.7, 0.8, 0.95),  // Cool blue fill
            illuminance: 2500.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.3, 2.5, 0.0)),
    ));
}

pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stylized_materials: ResMut<Assets<StylizedMaterial>>,
    mut ground_materials: ResMut<Assets<StylizedGroundMaterial>>,
) {
    // Ground plane - stylized procedural grass (Tiny Glade style)
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::new(25.0, 25.0)))),
        MeshMaterial3d(ground_materials.add(stylized_ground())),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Sphere - shows cel-shading bands clearly on curved surface
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.2).mesh().ico(5).unwrap())),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.95, 0.3, 0.4, 1.0],     // Bold red-pink
            3.0, 2.5, 0.9, 1.2,        // 3 bands, strong rim & SSS
            [1.0, 0.3, 0.5], 0.6,      // Pink SSS glow
        ))),
        Transform::from_xyz(-4.0, 1.2, -1.0),
        Draggable,
    ));

    // Main building cube - VERY dramatic Arcane style
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 3.0, 2.0))),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.95, 0.55, 0.3, 1.0],    // Warm orange-brick
            3.0, 2.0, 1.0, 1.3,        // 3 bands, STRONG rim & SSS
            [1.0, 0.5, 0.25], 0.8,     // Intense warm SSS
        ))),
        Transform::from_xyz(0.0, 1.5, 0.0),
        Draggable,
    ));
    
    // Secondary smaller cube - cool purple/blue Arcane style
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.2, 2.0, 1.2))),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.55, 0.4, 0.85, 1.0],    // Purple-blue
            3.0, 2.0, 0.9, 1.1,        // 3 bands, STRONG rim & SSS
            [0.7, 0.5, 1.0], 0.7,      // Blue-purple SSS
        ))),
        Transform::from_xyz(4.0, 1.0, 2.0),
        Draggable,
    ));
    
    // Third cube - cyan accent
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.5, 1.5, 1.5))),
        MeshMaterial3d(stylized_materials.add(stylized_with_params(
            [0.3, 0.75, 0.85, 1.0],    // Cyan
            3.0, 2.5, 0.85, 1.0,       // Strong stylization
            [0.3, 0.9, 1.0], 0.6,      // Cyan SSS glow
        ))),
        Transform::from_xyz(-3.0, 0.75, 3.0),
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
}

// ============================================================================
// MAC-LIKE DOCK UI
// ============================================================================

pub fn setup_dock(mut commands: Commands) {
    // Dock container at bottom center - use transform for true centering
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(20.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                height: Val::Px(70.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::End,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .with_children(|wrapper| {
            // Inner dock with background
            wrapper.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::End,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(6.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.15, 0.12, 0.1, 0.85)),
                BorderRadius::all(Val::Px(16.0)),
                DockContainer,
            ))
            .with_children(|parent| {
                for tool in DockTool::all() {
                    spawn_dock_button(parent, *tool);
                }
            });
        });
}

fn spawn_dock_button(parent: &mut ChildBuilder, tool: DockTool) {
    parent.spawn((
        Node {
            width: Val::Px(50.0),
            height: Val::Px(50.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(tool.color().with_alpha(0.9)),
        BorderRadius::all(Val::Px(10.0)),
        Button,
        DockButton {
            tool,
            base_scale: 1.0,
            target_scale: 1.0,
            current_scale: 1.0,
        },
    )).with_children(|btn| {
        btn.spawn((
            Text::new(tool.icon()),
            TextFont {
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::srgba(0.1, 0.08, 0.05, 0.9)),
        ));
    });
}

/// Animate dock buttons on hover with smooth scaling
pub fn dock_hover_animation(
    mut interaction_query: Query<
        (&Interaction, &mut DockButton, &mut BackgroundColor),
        Changed<Interaction>,
    >,
    active_tool: Res<ActiveTool>,
) {
    for (interaction, mut dock_btn, mut bg) in &mut interaction_query {
        match *interaction {
            Interaction::Hovered => {
                dock_btn.target_scale = 1.35;
                // Brighten on hover
                let color = dock_btn.tool.color();
                *bg = BackgroundColor(color.lighter(0.15));
            }
            Interaction::Pressed => {
                dock_btn.target_scale = 1.2;
            }
            Interaction::None => {
                dock_btn.target_scale = 1.0;
                let base_color = dock_btn.tool.color();
                // Highlight active tool
                if dock_btn.tool == active_tool.0 {
                    *bg = BackgroundColor(base_color.lighter(0.1));
                } else {
                    *bg = BackgroundColor(base_color.with_alpha(0.9));
                }
            }
        }
    }
}

/// Smooth animation for dock button scaling
pub fn dock_scale_animation(
    time: Res<Time>,
    mut buttons: Query<(&mut DockButton, &mut Node)>,
) {
    let dt = time.delta_secs();
    let lerp_speed = 12.0;
    
    for (mut btn, mut node) in &mut buttons {
        // Smooth interpolation toward target scale
        btn.current_scale += (btn.target_scale - btn.current_scale) * lerp_speed * dt;
        
        // Apply scale to node size
        let size = 50.0 * btn.current_scale;
        node.width = Val::Px(size);
        node.height = Val::Px(size);
    }
}

/// Handle dock button clicks to select tools
pub fn dock_button_click(
    interaction_query: Query<(&Interaction, &DockButton), Changed<Interaction>>,
    mut active_tool: ResMut<ActiveTool>,
    mut ui_settings: ResMut<UiSettings>,
    mut menu_query: Query<&mut Visibility, With<SettingsMenu>>,
) {
    for (interaction, dock_btn) in &interaction_query {
        if *interaction == Interaction::Pressed {
            if dock_btn.tool == DockTool::Settings {
                // Toggle settings menu
                ui_settings.show_settings = !ui_settings.show_settings;
                for mut vis in &mut menu_query {
                    *vis = if ui_settings.show_settings {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                }
            } else {
                active_tool.0 = dock_btn.tool;
            }
        }
    }
}

// ============================================================================
// SUN DIRECTION DIAL (Azimuth - like Tiny Glade top dial)
// ============================================================================

pub fn setup_sun_direction_dial(mut commands: Commands) {
    // Sun direction widget - top right
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                right: Val::Px(20.0),
                width: Val::Px(80.0),
                height: Val::Px(80.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            SunDirectionWidget,
        ))
        .with_children(|parent| {
            // Frosted glass background
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(80.0),
                    height: Val::Px(80.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 0.95, 0.98, 0.85)),
                BorderRadius::all(Val::Px(40.0)),
            ));
            
            // Outer ring (clickable)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(80.0),
                    height: Val::Px(80.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.7, 0.7, 0.75, 0.9)),
                BorderRadius::all(Val::Px(40.0)),
                SunDirectionDial,
                Button,
            ));
            
            // Inner track ring (where handle moves)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(64.0),
                    height: Val::Px(64.0),
                    left: Val::Px(8.0),
                    top: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.5, 0.5, 0.55, 0.4)),
                BorderRadius::all(Val::Px(32.0)),
            ));
            
            // Sun icon - center circle
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(16.0),
                    height: Val::Px(16.0),
                    left: Val::Px(32.0),
                    top: Val::Px(32.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.4, 0.4, 0.45, 0.8)),
                BorderRadius::all(Val::Px(8.0)),
            ));
            
            // Sun rays (8 lines radiating from center)
            for i in 0..8 {
                let angle = (i as f32) * std::f32::consts::PI / 4.0;
                let cx = 40.0;
                let cy = 40.0;
                let inner_r = 14.0;
                let outer_r = 22.0;
                
                // Inner point of ray
                let x1 = cx + angle.cos() * inner_r;
                let y1 = cy - angle.sin() * inner_r;
                
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(2.0),
                        height: Val::Px(8.0),
                        left: Val::Px(x1 - 1.0),
                        top: Val::Px(y1 - 4.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.4, 0.4, 0.45, 0.6)),
                    BorderRadius::all(Val::Px(1.0)),
                    Transform::from_rotation(Quat::from_rotation_z(-angle)),
                ));
            }
            
            // Direction handle (draggable dot on outer ring)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    left: Val::Px(34.0),
                    top: Val::Px(2.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.3, 0.35, 0.4, 1.0)),
                BorderColor(Color::srgba(1.0, 1.0, 1.0, 1.0)),
                BorderRadius::all(Val::Px(6.0)),
                SunDirectionHandle,
            ));
        });
}

/// Handle sun direction dial interaction
pub fn sun_direction_interaction(
    mut sun_dir: ResMut<SunDirection>,
    dial_query: Query<(&Interaction, &GlobalTransform), (With<SunDirectionDial>, Changed<Interaction>)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    // Start dragging when clicked
    for (interaction, _) in &dial_query {
        if *interaction == Interaction::Pressed {
            sun_dir.is_dragging = true;
        }
    }
    
    // Stop dragging on release
    if mouse_buttons.just_released(MouseButton::Left) {
        sun_dir.is_dragging = false;
    }
    
    // Update azimuth from mouse position while dragging
    if sun_dir.is_dragging {
        if let Ok(window) = windows.get_single() {
            if let Some(cursor_pos) = window.cursor_position() {
                // Widget is at top-right, 20px from edges, 80x80
                let widget_center = Vec2::new(
                    window.width() - 20.0 - 40.0,
                    20.0 + 40.0,
                );
                let delta = cursor_pos - widget_center;
                // Angle from center (0 = right, CCW positive)
                sun_dir.azimuth = (-delta.y).atan2(delta.x);
            }
        }
    }
}

/// Update sun direction handle position
pub fn update_sun_direction_handle(
    sun_dir: Res<SunDirection>,
    mut handle_query: Query<&mut Node, With<SunDirectionHandle>>,
) {
    let radius = 28.0; // On the track ring
    let cx = 40.0;
    let cy = 40.0;
    
    for mut node in &mut handle_query {
        let x = cx + sun_dir.azimuth.cos() * radius - 6.0;
        let y = cy - sun_dir.azimuth.sin() * radius - 6.0;
        node.left = Val::Px(x);
        node.top = Val::Px(y);
    }
}

// ============================================================================
// TIME OF DAY DIAL (Elevation - like Tiny Glade bottom dial)
// ============================================================================

pub fn setup_time_of_day_dial(mut commands: Commands) {
    // Time of day widget - below sun direction
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(115.0),
                right: Val::Px(20.0),
                width: Val::Px(80.0),
                height: Val::Px(100.0), // Extra height for time text
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            TimeOfDayWidget,
        ))
        .with_children(|parent| {
            // Frosted glass background
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(80.0),
                    height: Val::Px(80.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 0.95, 0.98, 0.85)),
                BorderRadius::all(Val::Px(40.0)),
            ));
            
            // Outer ring (clickable)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(80.0),
                    height: Val::Px(80.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.7, 0.7, 0.75, 0.9)),
                BorderRadius::all(Val::Px(40.0)),
                TimeOfDayDial,
                Button,
            ));
            
            // Inner track ring
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(64.0),
                    height: Val::Px(64.0),
                    left: Val::Px(8.0),
                    top: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.5, 0.5, 0.55, 0.4)),
                BorderRadius::all(Val::Px(32.0)),
            ));
            
            // Clock/compass icon - vertical line (12 o'clock marker)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(2.0),
                    height: Val::Px(12.0),
                    left: Val::Px(39.0),
                    top: Val::Px(22.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.4, 0.4, 0.45, 0.8)),
                BorderRadius::all(Val::Px(1.0)),
            ));
            
            // Center dot
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(8.0),
                    height: Val::Px(8.0),
                    left: Val::Px(36.0),
                    top: Val::Px(36.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.4, 0.4, 0.45, 0.9)),
                BorderRadius::all(Val::Px(4.0)),
            ));
            
            // Hour markers (12 dots around the edge)
            for i in 0..12 {
                let angle = (i as f32) * std::f32::consts::PI / 6.0 - std::f32::consts::FRAC_PI_2;
                let cx = 40.0;
                let cy = 40.0;
                let r = 24.0;
                
                let x = cx + angle.cos() * r - 1.5;
                let y = cy + angle.sin() * r - 1.5;
                
                let size = if i % 3 == 0 { 4.0 } else { 3.0 };
                let alpha = if i % 3 == 0 { 0.7 } else { 0.4 };
                
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(size),
                        height: Val::Px(size),
                        left: Val::Px(x - (size - 3.0) / 2.0),
                        top: Val::Px(y - (size - 3.0) / 2.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.4, 0.4, 0.45, alpha)),
                    BorderRadius::all(Val::Px(size / 2.0)),
                ));
            }
            
            // Time handle (draggable dot - golden/orange for sun)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    left: Val::Px(62.0),
                    top: Val::Px(34.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 0.7, 0.2, 1.0)),
                BorderColor(Color::srgba(1.0, 1.0, 1.0, 1.0)),
                BorderRadius::all(Val::Px(6.0)),
                TimeOfDayHandle,
            ));
            
            // Time text below dial
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(80.0),
                    height: Val::Px(16.0),
                    left: Val::Px(0.0),
                    top: Val::Px(82.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Text::new("10:00"),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgba(0.3, 0.3, 0.35, 0.9)),
                TimeText,
            ));
        });
}

/// Handle time of day dial interaction
pub fn time_of_day_interaction(
    mut time_of_day: ResMut<TimeOfDay>,
    dial_query: Query<&Interaction, (With<TimeOfDayDial>, Changed<Interaction>)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    // Start dragging when clicked
    for interaction in &dial_query {
        if *interaction == Interaction::Pressed {
            time_of_day.is_dragging = true;
        }
    }
    
    // Stop dragging on release
    if mouse_buttons.just_released(MouseButton::Left) {
        time_of_day.is_dragging = false;
    }
    
    // Update time from mouse position while dragging
    if time_of_day.is_dragging {
        if let Ok(window) = windows.get_single() {
            if let Some(cursor_pos) = window.cursor_position() {
                // Widget is at top-right, 80x80, 115px from top
                let widget_center = Vec2::new(
                    window.width() - 20.0 - 40.0,
                    115.0 + 40.0,
                );
                let delta = cursor_pos - widget_center;
                let angle = delta.y.atan2(delta.x);
                
                // Map angle to time: top=-PI/2=12PM, right=0=3PM, bottom=PI/2=6PM, left=PI=9PM
                // Full circle = 12 hours (AM or PM depending on half)
                let normalized = (angle + std::f32::consts::FRAC_PI_2) / (2.0 * std::f32::consts::PI);
                time_of_day.time = (normalized * 24.0 + 24.0) % 24.0;
            }
        }
    }
}

/// Update time of day handle and text
pub fn update_time_of_day_display(
    mut time_of_day: ResMut<TimeOfDay>,
    mut handle_query: Query<&mut Node, With<TimeOfDayHandle>>,
    mut text_query: Query<&mut Text, With<TimeText>>,
) {
    time_of_day.update_from_time();
    
    let radius = 28.0;
    let cx = 40.0;
    let cy = 40.0;
    
    // Angle from time (12:00 = top, 3:00 = right, 6:00 = bottom, 9:00 = left)
    let angle = (time_of_day.time / 24.0) * 2.0 * std::f32::consts::PI - std::f32::consts::FRAC_PI_2;
    
    for mut node in &mut handle_query {
        let x = cx + angle.cos() * radius - 6.0;
        let y = cy + angle.sin() * radius - 6.0;
        node.left = Val::Px(x);
        node.top = Val::Px(y);
    }
    
    // Update time text
    let hours = time_of_day.time.floor() as u32 % 24;
    let minutes = ((time_of_day.time.fract()) * 60.0) as u32;
    for mut text in &mut text_query {
        **text = format!("{:02}:{:02}", hours, minutes);
    }
}

/// Update DirectionalLight based on both sun direction and time of day
pub fn update_sun_light(
    sun_dir: Res<SunDirection>,
    time_of_day: Res<TimeOfDay>,
    mut lights: Query<(&mut DirectionalLight, &mut Transform)>,
) {
    for (mut light, mut transform) in &mut lights {
        // Elevation from time of day (0 at horizon, PI/2 at zenith)
        let elevation = time_of_day.sun_elevation.sin().max(0.0) * std::f32::consts::FRAC_PI_2;
        
        // Build sun direction vector from azimuth and elevation
        let sun_dir_vec = Vec3::new(
            sun_dir.azimuth.cos() * elevation.cos(),
            elevation.sin() + 0.1, // Add small offset so it's never fully horizontal
            sun_dir.azimuth.sin() * elevation.cos(),
        ).normalize();
        
        // Point light in opposite direction (light comes FROM sun)
        *transform = Transform::from_translation(Vec3::ZERO).looking_to(-sun_dir_vec, Vec3::Y);
        
        // Color based on sun height (warm at sunrise/sunset, white at noon)
        let height = elevation.sin();
        let warmth = 1.0 - height;
        light.color = Color::srgb(
            1.0,
            0.95 - warmth * 0.15,
            0.9 - warmth * 0.35,
        );
        light.illuminance = 15000.0 * time_of_day.sun_intensity.max(0.3);
    }
}

// Keep HelpText for compatibility but remove from setup

#[derive(Component)]
pub struct HelpText;

/// Position UI text based on window size (runs every frame)
pub fn position_ui_text(
    windows: Query<&Window>,
    mut fps_query: Query<&mut Transform, With<PerformanceOverlay>>,
) {
    let Ok(window) = windows.get_single() else { return };
    let half_w = window.width() / 2.0;
    let half_h = window.height() / 2.0;
    
    // Position FPS in top-left corner
    for mut transform in &mut fps_query {
        transform.translation.x = -half_w + 15.0;
        transform.translation.y = half_h - 15.0;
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
        
        // Print to console
        let min = if fps.min_fps == f32::MAX { fps.fps } else { fps.min_fps };
        println!(
            "[Performance] FPS: {:.0} | Frame: {:.2}ms | Min: {:.0} | Max: {:.0}",
            fps.fps, fps.avg_frame_time_ms, min, fps.max_fps
        );
        
        fps.frame_count = 0;
        fps.timer = 0.0;
    }
}

/// Updates performance overlay UI - only when FPS changes (every second)
pub fn update_performance_ui(
    fps: Res<FpsCounter>,
    mut query: Query<&mut Text2d, With<PerformanceOverlay>>,
) {
    // Only update when fps_counter_system resets (once per second)
    if !fps.is_changed() {
        return;
    }
    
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

// ============================================================================
// SETTINGS UI SYSTEMS
// ============================================================================

#[derive(Component)]
pub struct SettingValueText(pub SettingType);

/// Setup settings menu UI
pub fn setup_settings_menu(mut commands: Commands, pending: Res<PendingSettings>) {
    // Root container for settings menu (hidden by default)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(320.0),
                height: Val::Auto,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(20.0)),
                row_gap: Val::Px(12.0),
                margin: UiRect {
                    left: Val::Px(-160.0),
                    top: Val::Px(-120.0),
                    ..default()
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.95)),
            Visibility::Hidden,
            SettingsMenu,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("SETTINGS"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            
            // Graphics Backend row
            spawn_setting_row(parent, "Backend", &pending.settings.graphics_backend.name(), SettingType::Backend);
            
            // Shadows toggle
            let shadows_text = if pending.settings.shadows_enabled { "ON" } else { "OFF" };
            spawn_setting_row(parent, "Shadows", shadows_text, SettingType::Shadows);
            
            // VSync toggle
            let vsync_text = if pending.settings.vsync { "ON" } else { "OFF" };
            spawn_setting_row(parent, "VSync", vsync_text, SettingType::VSync);
            
            // Apply button
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.5, 0.3)),
                Button,
                SettingsButton { setting: SettingType::Apply },
            )).with_children(|btn| {
                btn.spawn((
                    Text::new("Apply and Restart"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
            
            // Hint text
            parent.spawn((
                Text::new("[ESC] Close"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.5, 0.5, 0.5)),
            ));
        });
}

fn spawn_setting_row(parent: &mut ChildBuilder, label: &str, value: &str, setting: SettingType) {
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(36.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
        Button,
        SettingsButton { setting },
    )).with_children(|btn| {
        btn.spawn((
            Text::new(label),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(0.8, 0.8, 0.8)),
        ));
        btn.spawn((
            Text::new(format!("< {} >", value)),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(0.3, 0.7, 1.0)),
            SettingValueText(setting),
        ));
    });
}

/// Toggle settings menu with ESC
pub fn toggle_settings_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut ui_settings: ResMut<UiSettings>,
    mut menu_query: Query<&mut Visibility, With<SettingsMenu>>,
    mut pending: ResMut<PendingSettings>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        ui_settings.show_settings = !ui_settings.show_settings;
        for mut vis in &mut menu_query {
            *vis = if ui_settings.show_settings {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
    
    // Delete key = reset all settings to defaults and restart
    if keyboard.just_pressed(KeyCode::Delete) {
        pending.settings = game_core::GameSettings::default();
        pending.settings.save();
        std::process::exit(0);
    }
}

/// Handle settings button interactions
pub fn settings_button_system(
    mut interaction_query: Query<
        (&Interaction, &SettingsButton, &mut BackgroundColor),
        Changed<Interaction>,
    >,
    mut pending: ResMut<PendingSettings>,
) {
    for (interaction, button, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                match button.setting {
                    SettingType::Backend => {
                        pending.settings.graphics_backend = pending.settings.graphics_backend.next();
                        pending.needs_restart = true;
                    }
                    SettingType::Shadows => {
                        pending.settings.shadows_enabled = !pending.settings.shadows_enabled;
                    }
                    SettingType::VSync => {
                        pending.settings.vsync = !pending.settings.vsync;
                    }
                    SettingType::Apply => {
                        // Save settings and exit
                        pending.settings.save();
                        std::process::exit(0);
                    }
                }
            }
            Interaction::Hovered => {
                *bg_color = if button.setting == SettingType::Apply {
                    BackgroundColor(Color::srgb(0.25, 0.6, 0.35))
                } else {
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.28))
                };
            }
            Interaction::None => {
                *bg_color = if button.setting == SettingType::Apply {
                    BackgroundColor(Color::srgb(0.2, 0.5, 0.3))
                } else {
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.2))
                };
            }
        }
    }
}

/// Update setting value text when pending settings change
pub fn update_settings_text(
    pending: Res<PendingSettings>,
    mut text_query: Query<(&mut Text, &SettingValueText)>,
) {
    if !pending.is_changed() {
        return;
    }
    
    for (mut text, setting_type) in &mut text_query {
        let value = match setting_type.0 {
            SettingType::Backend => pending.settings.graphics_backend.name().to_string(),
            SettingType::Shadows => if pending.settings.shadows_enabled { "ON" } else { "OFF" }.to_string(),
            SettingType::VSync => if pending.settings.vsync { "ON" } else { "OFF" }.to_string(),
            SettingType::Apply => continue,
        };
        **text = format!("< {} >", value);
    }
}

/// Apply shadow settings to lights in real-time
pub fn apply_shadow_settings(
    pending: Res<PendingSettings>,
    mut lights: Query<&mut DirectionalLight>,
) {
    if !pending.is_changed() {
        return;
    }
    
    for mut light in &mut lights {
        light.shadows_enabled = pending.settings.shadows_enabled;
    }
}
