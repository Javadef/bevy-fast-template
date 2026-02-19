//! Bevy Plugins - For Custom Vulkan Renderer
//! 
//! Provides Bevy plugin that manages the Vulkan renderer lifecycle.

use bevy::prelude::*;
use bevy::window::RawHandleWrapperHolder;
use game_core::CameraController;
use vulkan_renderer::VulkanRenderer;

// ============================================================================
// MAIN GAME PLUGIN
// ============================================================================

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Windowing plugin
            .add_plugins(bevy::winit::WinitPlugin::<bevy::winit::WakeUp>::default())
            .add_plugins(bevy::window::WindowPlugin {
                primary_window: Some(Window {
                    title: "Tiny Glade Style - Custom Vulkan Renderer".into(),
                    resolution: (1280.0, 720.0).into(),
                    ..default()
                }),
                ..default()
            })
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins(bevy::time::TimePlugin)
            .add_plugins(bevy::a11y::AccessibilityPlugin)
            // Our custom renderer
            .init_resource::<VulkanRendererResource>()
            // Systems
            .add_systems(Startup, setup_scene)
            .add_systems(PreUpdate, init_vulkan_renderer)
            .add_systems(Update, (
                camera_keyboard_system,
                camera_mouse_system,
            ))
            .add_systems(PostUpdate, render_frame);
    }
}

// ============================================================================
// VULKAN RENDERER RESOURCE
// ============================================================================

#[derive(Resource, Default)]
pub struct VulkanRendererResource {
    renderer: Option<VulkanRenderer>,
    initialized: bool,
}

fn init_vulkan_renderer(
    mut renderer_res: ResMut<VulkanRendererResource>,
    windows: Query<&Window>,
    raw_handles: Query<&RawHandleWrapperHolder>,
) {
    if renderer_res.initialized {
        return;
    }
    
    // Get the primary window
    let Some(window) = windows.iter().next() else { return };
    let Some(raw_handle) = raw_handles.iter().next() else { return };
    
    // Initialize renderer
    let mut renderer = VulkanRenderer::new();
    
    let width = window.physical_width();
    let height = window.physical_height();
    
    // Get raw window handle safely - use get_handle which returns ThreadLockedRawWindowHandleWrapper
    let wrapper_arc = &raw_handle.0;
    if let Ok(guard) = wrapper_arc.lock() {
        if let Some(ref wrapper) = *guard {
            // SAFETY: get_handle is unsafe because it returns a handle that must only be used
            // on the thread where the window was created. We're in a Bevy system on the main thread.
            let thread_locked = unsafe { wrapper.get_handle() };
            
            match renderer.init(&thread_locked, width, height) {
                Ok(_) => {
                    info!("Vulkan renderer initialized successfully!");
                    renderer_res.renderer = Some(renderer);
                    renderer_res.initialized = true;
                }
                Err(e) => {
                    error!("Failed to initialize Vulkan renderer: {:?}", e);
                }
            }
        }
    }
}

fn render_frame(
    mut renderer_res: ResMut<VulkanRendererResource>,
    windows: Query<&Window>,
) {
    let Some(ref mut renderer) = renderer_res.renderer else { return };
    
    // Handle resize if needed
    if let Some(window) = windows.iter().next() {
        let width = window.physical_width();
        let height = window.physical_height();
        
        if width > 0 && height > 0 {
            let _ = renderer.resize(width, height);
        }
    }
    
    // Handle resize
    if let Err(e) = renderer.handle_resize_if_needed() {
        error!("Resize error: {:?}", e);
    }
    
    // Render
    if let Err(e) = renderer.render() {
        error!("Render error: {:?}", e);
    }
}

// ============================================================================
// SCENE SETUP
// ============================================================================

fn setup_scene(mut commands: Commands) {
    // Spawn camera with controller
    commands.spawn((
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        CameraController::default(),
    ));
    
    info!("Scene setup complete - waiting for Vulkan renderer...");
}

// ============================================================================
// CAMERA SYSTEMS
// ============================================================================

fn camera_keyboard_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut CameraController, &mut Transform)>,
) {
    for (mut controller, mut transform) in &mut query {
        let dt = time.delta_secs();
        let speed = controller.keyboard_orbit_speed;
        
        // Arrow key rotation
        if keyboard.pressed(KeyCode::ArrowLeft) {
            controller.yaw += speed * dt;
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            controller.yaw -= speed * dt;
        }
        if keyboard.pressed(KeyCode::ArrowUp) {
            controller.pitch = (controller.pitch - speed * dt * 0.5)
                .clamp(-1.5, 1.5);
        }
        if keyboard.pressed(KeyCode::ArrowDown) {
            controller.pitch = (controller.pitch + speed * dt * 0.5)
                .clamp(-1.5, 1.5);
        }
        
        // Zoom with Q/E
        if keyboard.pressed(KeyCode::KeyQ) {
            controller.distance = (controller.distance + controller.zoom_speed * dt * 5.0)
                .clamp(controller.min_distance, controller.max_distance);
        }
        if keyboard.pressed(KeyCode::KeyE) {
            controller.distance = (controller.distance - controller.zoom_speed * dt * 5.0)
                .clamp(controller.min_distance, controller.max_distance);
        }
        
        // Reset with R
        if keyboard.just_pressed(KeyCode::KeyR) {
            *controller = CameraController::default();
        }
        
        // Update transform
        *transform = controller.compute_transform();
    }
}

fn camera_mouse_system(
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<bevy::input::mouse::MouseMotion>,
    mut scroll: EventReader<bevy::input::mouse::MouseWheel>,
    mut query: Query<(&mut CameraController, &mut Transform)>,
) {
    for (mut controller, mut transform) in &mut query {
        // Orbit with right mouse button
        if buttons.pressed(MouseButton::Right) {
            for ev in motion.read() {
                // Clamp deltas for remote desktop
                let dx = ev.delta.x.clamp(-30.0, 30.0);
                let dy = ev.delta.y.clamp(-15.0, 15.0);
                
                controller.yaw -= dx * controller.orbit_speed;
                controller.pitch = (controller.pitch - dy * controller.orbit_speed * 0.5)
                    .clamp(-1.5, 1.5);
            }
        } else {
            motion.clear();
        }
        
        // Zoom with scroll wheel
        for ev in scroll.read() {
            controller.distance = (controller.distance - ev.y * controller.zoom_speed)
                .clamp(controller.min_distance, controller.max_distance);
        }
        
        // Update transform
        *transform = controller.compute_transform();
    }
}
