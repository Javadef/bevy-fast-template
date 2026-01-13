//! Core game types - SIMPLIFIED
//! 
//! Only the essentials to get StylizedMaterial working.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};
use bevy::asset::Asset;
use std::fs;
use std::path::PathBuf;

// ============================================================================
// GRAPHICS BACKEND
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum GraphicsBackend {
    #[default]
    Vulkan,
    DirectX12,
}

impl GraphicsBackend {
    pub fn env_value(&self) -> &'static str {
        match self {
            GraphicsBackend::Vulkan => "vulkan",
            GraphicsBackend::DirectX12 => "dx12",
        }
    }
}

// ============================================================================
// SETTINGS CONFIG
// ============================================================================

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GameSettings {
    pub graphics_backend: GraphicsBackend,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            graphics_backend: GraphicsBackend::Vulkan,
        }
    }
}

impl GameSettings {
    pub fn config_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("settings.json")
    }
    
    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        }
    }
}

// ============================================================================
// RESOURCES
// ============================================================================

#[derive(Resource, Default)]
pub struct GameTime {
    pub elapsed: f32,
}

#[derive(Resource)]
pub struct FpsCounter {
    pub fps: f32,
    pub frame_count: u32,
    pub timer: f32,
    pub avg_frame_time_ms: f32,
}

impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            fps: 0.0,
            frame_count: 0,
            timer: 0.0,
            avg_frame_time_ms: 0.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct UiSettings {
    pub show_performance: bool,
}

#[derive(Resource, Default)]
pub struct DragState {
    pub is_dragging: bool,
}

#[derive(Resource)]
pub struct PendingSettings {
    pub settings: GameSettings,
}

impl Default for PendingSettings {
    fn default() -> Self {
        Self {
            settings: GameSettings::load(),
        }
    }
}

// ============================================================================
// CAMERA COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub radius: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub target_focus: Vec3,
    pub target_radius: f32,
    pub target_pitch: f32,
    pub target_yaw: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        let focus = Vec3::ZERO;
        let radius = 15.0;
        let pitch = 0.6;
        let yaw = 0.785;
        Self {
            focus,
            radius,
            pitch,
            yaw,
            target_focus: focus,
            target_radius: radius,
            target_pitch: pitch,
            target_yaw: yaw,
        }
    }
}

#[derive(Component)]
pub struct CameraController {
    pub orbit_speed: f32,
    pub zoom_speed: f32,
    pub smoothing: f32,
    pub min_radius: f32,
    pub max_radius: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            orbit_speed: 0.001,  // Very slow for Parsec
            zoom_speed: 0.15,    // Gentle zoom
            smoothing: 0.12,
            min_radius: 5.0,
            max_radius: 50.0,
            min_pitch: 0.2,     // Prevent looking straight down
            max_pitch: 1.4,     // Prevent looking straight up
        }
    }
}

// ============================================================================
// STYLIZED MATERIAL - THE MAIN FEATURE
// ============================================================================

use bevy::pbr::{ExtendedMaterial, MaterialExtension, StandardMaterial};
use bevy::render::render_resource::ShaderType;

/// Path to the stylized PBR shader
pub const STYLIZED_PBR_SHADER_PATH: &str = "shaders/stylized_pbr.wgsl";

/// GPU uniform data for stylized extension
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct StylizedParams {
    /// x: cel_bands, y: rim_power, z: rim_intensity, w: sss_intensity
    pub style_params: Vec4,
    /// x: sss_r, y: sss_g, z: sss_b, w: ao_strength
    pub sss_params: Vec4,
    /// x: edge_strength, y: unused, z: saturation, w: unused
    pub outline_params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StylizedExtension {
    #[uniform(100)]
    pub params: StylizedParams,
}

impl Default for StylizedExtension {
    fn default() -> Self {
        Self {
            params: StylizedParams {
                style_params: Vec4::new(4.0, 3.0, 0.4, 0.6),
                sss_params: Vec4::new(1.0, 0.6, 0.4, 0.5),
                outline_params: Vec4::new(0.3, 0.0, 1.25, 0.0),
            },
        }
    }
}

impl MaterialExtension for StylizedExtension {
    fn fragment_shader() -> ShaderRef {
        STYLIZED_PBR_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        STYLIZED_PBR_SHADER_PATH.into()
    }
}

/// The main StylizedMaterial type - extends StandardMaterial with cel-shading
pub type StylizedMaterial = ExtendedMaterial<StandardMaterial, StylizedExtension>;

/// Helper function to create a stylized material with custom parameters
pub fn stylized_with_params(
    base_color: [f32; 4],
    cel_bands: f32,
    rim_power: f32,
    rim_intensity: f32,
    sss_intensity: f32,
    sss_color: [f32; 3],
    ao_strength: f32,
) -> StylizedMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(base_color[0], base_color[1], base_color[2], base_color[3]),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            reflectance: 0.25,
            ..Default::default()
        },
        extension: StylizedExtension {
            params: StylizedParams {
                style_params: Vec4::new(cel_bands, rim_power, rim_intensity, sss_intensity),
                sss_params: Vec4::new(sss_color[0], sss_color[1], sss_color[2], ao_strength),
                outline_params: Vec4::new(0.35, 0.0, 1.25, 0.0),
            },
        },
    }
}
