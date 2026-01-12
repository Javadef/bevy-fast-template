//! Screen-Space Outline Detection
//! 
//! Creates painterly outlines using multiple edge detection methods:
//! - Depth discontinuities (silhouettes)
//! - Normal discontinuities (creases)
//! - Color discontinuities (material boundaries)

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use crate::settings::OutlineSettings;

/// Outline render pass plugin
pub struct OutlinePlugin;

impl Plugin for OutlinePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OutlineSettings>();
    }
}

/// Outline uniform buffer data
#[derive(Clone, Copy, ShaderType)]
pub struct OutlineUniforms {
    /// Outline color (RGBA)
    pub color: Vec4,
    /// Outline thickness in pixels
    pub thickness: f32,
    /// Depth edge threshold
    pub depth_threshold: f32,
    /// Normal edge threshold
    pub normal_threshold: f32,
    /// Color edge threshold
    pub color_threshold: f32,
    /// Screen dimensions
    pub screen_size: Vec2,
    /// Near clip plane
    pub near: f32,
    /// Far clip plane
    pub far: f32,
    /// Light direction (for light-based fading)
    pub light_dir: Vec3,
    /// Enable light-based outline fading
    pub light_fade: u32,
    /// Camera position (for distance fade)
    pub camera_pos: Vec3,
    /// Maximum outline distance
    pub max_distance: f32,
    /// Enable distance-based fading
    pub distance_fade: u32,
    /// Padding
    pub _padding: [f32; 3],
}

impl Default for OutlineUniforms {
    fn default() -> Self {
        Self {
            color: Vec4::new(0.15, 0.12, 0.1, 0.8),
            thickness: 1.5,
            depth_threshold: 0.1,
            normal_threshold: 0.5,
            color_threshold: 0.1,
            screen_size: Vec2::new(1920.0, 1080.0),
            near: 0.1,
            far: 1000.0,
            light_dir: Vec3::new(0.5, 1.0, 0.3).normalize(),
            light_fade: 1,
            camera_pos: Vec3::ZERO,
            max_distance: 50.0,
            distance_fade: 1,
            _padding: [0.0; 3],
        }
    }
}

impl OutlineUniforms {
    pub fn from_settings(settings: &OutlineSettings, view: &GlobalTransform, light_dir: Vec3) -> Self {
        Self {
            color: settings.color.to_linear().to_vec4(),
            thickness: settings.thickness,
            depth_threshold: settings.depth_threshold,
            normal_threshold: settings.normal_threshold,
            color_threshold: settings.color_threshold,
            light_dir: light_dir.normalize(),
            light_fade: if settings.light_fade { 1 } else { 0 },
            camera_pos: view.translation(),
            max_distance: settings.max_distance,
            distance_fade: if settings.distance_fade { 1 } else { 0 },
            ..Default::default()
        }
    }
}

/// Sobel edge detection kernels
pub mod kernels {
    /// Sobel X kernel (horizontal edges)
    pub const SOBEL_X: [[f32; 3]; 3] = [
        [-1.0, 0.0, 1.0],
        [-2.0, 0.0, 2.0],
        [-1.0, 0.0, 1.0],
    ];
    
    /// Sobel Y kernel (vertical edges)
    pub const SOBEL_Y: [[f32; 3]; 3] = [
        [-1.0, -2.0, -1.0],
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 1.0],
    ];
    
    /// Roberts cross X
    pub const ROBERTS_X: [[f32; 2]; 2] = [
        [1.0, 0.0],
        [0.0, -1.0],
    ];
    
    /// Roberts cross Y
    pub const ROBERTS_Y: [[f32; 2]; 2] = [
        [0.0, 1.0],
        [-1.0, 0.0],
    ];
}
