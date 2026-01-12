//! Core game types - Resources, Components, States.
//! NO SYSTEMS HERE - keeps compilation isolated.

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
    pub fn name(&self) -> &'static str {
        match self {
            GraphicsBackend::Vulkan => "Vulkan",
            GraphicsBackend::DirectX12 => "DirectX 12",
        }
    }
    
    pub fn env_value(&self) -> &'static str {
        match self {
            GraphicsBackend::Vulkan => "vulkan",
            GraphicsBackend::DirectX12 => "dx12",
        }
    }
    
    pub fn next(&self) -> Self {
        match self {
            GraphicsBackend::Vulkan => GraphicsBackend::DirectX12,
            GraphicsBackend::DirectX12 => GraphicsBackend::Vulkan,
        }
    }
}

// ============================================================================
// SETTINGS CONFIG
// ============================================================================

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GameSettings {
    pub graphics_backend: GraphicsBackend,
    pub shadows_enabled: bool,
    pub vsync: bool,
    pub resolution: (u32, u32),
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            graphics_backend: GraphicsBackend::Vulkan,
            shadows_enabled: false,
            vsync: false,
            resolution: (800, 600),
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
    
    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

// ============================================================================
// GAME STATES
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Playing,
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
    pub min_fps: f32,
    pub max_fps: f32,
    pub avg_frame_time_ms: f32,
}

impl Default for FpsCounter {
    fn default() -> Self {
        Self {
            fps: 0.0,
            frame_count: 0,
            timer: 0.0,
            min_fps: f32::MAX,
            max_fps: 0.0,
            avg_frame_time_ms: 0.0,
        }
    }
}

// ============================================================================
// COMPONENTS - Plain structs, no derive macros beyond Component
// ============================================================================

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

impl Velocity {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Component)]
pub struct Speed(pub f32);

// ============================================================================
// 3D CAMERA COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub radius: f32,
    pub pitch: f32,  // Rotation around X axis (up/down)
    pub yaw: f32,    // Rotation around Y axis (left/right)
    // Target values for smooth interpolation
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
        let yaw = 0.785; // 45 degrees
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
    pub pan_speed: f32,
    pub orbit_speed: f32,
    pub zoom_speed: f32,
    pub keyboard_pan_speed: f32,
    pub smoothing: f32, // Interpolation factor (0-1)
    pub min_radius: f32,
    pub max_radius: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            pan_speed: 0.02,
            orbit_speed: 0.005,
            zoom_speed: 0.5,
            keyboard_pan_speed: 8.0,
            smoothing: 0.15,
            min_radius: 5.0,
            max_radius: 50.0,
            min_pitch: 0.1,
            max_pitch: 1.5,
        }
    }
}

// ============================================================================
// TERRAIN & BUILDING COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct Terrain;

#[derive(Component)]
pub struct Building {
    pub building_type: BuildingType,
}

#[derive(Clone, Copy, PartialEq)]
pub enum BuildingType {
    Wall,
    Tower,
    House,
}

#[derive(Component)]
pub struct Selectable;

#[derive(Component)]
pub struct Selected;

// ============================================================================
// INTERACTION COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct Draggable;

#[derive(Component)]
pub struct Dragging {
    pub offset: Vec3,
}

#[derive(Resource, Default)]
pub struct DragState {
    pub is_dragging: bool,
}

// ============================================================================
// UI COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct PerformanceOverlay;

#[derive(Component)]
pub struct SettingsMenu;

#[derive(Component)]
pub struct SettingsButton {
    pub setting: SettingType,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SettingType {
    Backend,
    Shadows,
    VSync,
    Apply,
}

#[derive(Resource)]
pub struct UiSettings {
    pub show_performance: bool,
    pub show_settings: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            show_performance: true,
            show_settings: false,
        }
    }
}

#[derive(Resource)]
pub struct PendingSettings {
    pub settings: GameSettings,
    pub needs_restart: bool,
}

impl Default for PendingSettings {
    fn default() -> Self {
        Self {
            settings: GameSettings::load(),
            needs_restart: false,
        }
    }
}

// ============================================================================
// STYLIZED MATERIAL - Arcane-style look built on top of StandardMaterial
// (keeps Bevy PBR lighting + shadows)
// ============================================================================

use bevy::pbr::{ExtendedMaterial, MaterialExtension, StandardMaterial};
use bevy::render::render_resource::ShaderType;

pub const STYLIZED_PBR_SHADER_PATH: &str = "shaders/stylized_pbr.wgsl";

/// GPU-side uniform data for the stylized extension.
///
/// Note: we bind starting at slot 100 to avoid conflicts with `StandardMaterial` bindings.
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct StylizedParams {
    pub style_params: Vec4,   // cel_bands, rim_power, rim_intensity, sss_intensity
    pub sss_params: Vec4,     // sss_r, sss_g, sss_b, ao_strength
    pub outline_params: Vec4, // edge_strength, unused, saturation, unused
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
                style_params: Vec4::new(4.0, 3.0, 0.4, 0.6),  // cel bands, rim power, rim intensity, sss intensity
                sss_params: Vec4::new(1.0, 0.6, 0.4, 0.5),    // sss color rgb, ao_strength
                outline_params: Vec4::new(0.3, 0.0, 1.25, 0.0), // edge strength, -, saturation, -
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

pub type StylizedMaterial = ExtendedMaterial<StandardMaterial, StylizedExtension>;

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

// ============================================================================
// TIME/SUN CONTROLLER
// ============================================================================

// Stylized Ground Material - procedural grass shader
pub const STYLIZED_GROUND_SHADER_PATH: &str = "shaders/stylized_ground.wgsl";

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct StylizedGroundExtension {}

impl MaterialExtension for StylizedGroundExtension {
    fn fragment_shader() -> ShaderRef {
        STYLIZED_GROUND_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        STYLIZED_GROUND_SHADER_PATH.into()
    }
}

pub type StylizedGroundMaterial = ExtendedMaterial<StandardMaterial, StylizedGroundExtension>;

pub fn stylized_ground() -> StylizedGroundMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.3, 0.5, 0.2), // Fallback color
            perceptual_roughness: 0.95,
            metallic: 0.0,
            reflectance: 0.1,
            ..Default::default()
        },
        extension: StylizedGroundExtension {},
    }
}

/// Sun Direction Controller (azimuth - horizontal angle)
#[derive(Resource)]
pub struct SunDirection {
    pub azimuth: f32,           // 0 to 2*PI radians (compass direction)
    pub is_dragging: bool,
}

impl Default for SunDirection {
    fn default() -> Self {
        Self {
            azimuth: std::f32::consts::FRAC_PI_4, // 45 degrees (NE)
            is_dragging: false,
        }
    }
}

/// Time of Day Controller (elevation/intensity)
#[derive(Resource)]
pub struct TimeOfDay {
    pub time: f32,              // 0.0 to 24.0 hours
    pub sun_elevation: f32,     // Calculated from time
    pub sun_intensity: f32,     // Calculated from elevation
    pub is_dragging: bool,
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self {
            time: 10.0,         // 10 AM
            sun_elevation: 0.0,
            sun_intensity: 1.0,
            is_dragging: false,
        }
    }
}

impl TimeOfDay {
    pub fn update_from_time(&mut self) {
        // Convert time to sun elevation (6AM = sunrise, 12 = zenith, 18 = sunset)
        let normalized = (self.time - 6.0) / 12.0;
        self.sun_elevation = normalized * std::f32::consts::PI;
        
        // Intensity based on sun height
        let height = self.sun_elevation.sin();
        self.sun_intensity = height.max(0.1);
    }
}

// Keep old name for compatibility during transition
pub type SunController = TimeOfDay;

// ============================================================================
// COMPASS
// ============================================================================

#[derive(Resource, Default)]
pub struct CompassState {
    pub camera_yaw: f32,       // Current camera rotation
    pub target_yaw: f32,       // For smooth animation
}

// ============================================================================
// DOCK UI COMPONENTS
// ============================================================================

#[derive(Component)]
pub struct DockContainer;

#[derive(Component)]
pub struct DockButton {
    pub tool: DockTool,
    pub base_scale: f32,
    pub target_scale: f32,
    pub current_scale: f32,
}

impl Default for DockButton {
    fn default() -> Self {
        Self {
            tool: DockTool::Build,
            base_scale: 1.0,
            target_scale: 1.0,
            current_scale: 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DockTool {
    #[default]
    Build,
    Path,
    Terrain,
    Paint,
    Roof,
    Foliage,
    Grass,
    Trees,
    Water,
    Effects,
    Camera,
    Settings,
}

impl DockTool {
    pub fn icon(&self) -> &'static str {
        match self {
            DockTool::Build => "B",
            DockTool::Path => "~",
            DockTool::Terrain => "T",
            DockTool::Paint => "P",
            DockTool::Roof => "R",
            DockTool::Foliage => "F",
            DockTool::Grass => "G",
            DockTool::Trees => "Tr",
            DockTool::Water => "W",
            DockTool::Effects => "E",
            DockTool::Camera => "C",
            DockTool::Settings => "S",
        }
    }
    
    pub fn color(&self) -> Color {
        match self {
            DockTool::Build => Color::srgb(0.9, 0.7, 0.4),
            DockTool::Path => Color::srgb(0.8, 0.7, 0.3),
            DockTool::Terrain => Color::srgb(0.6, 0.8, 0.5),
            DockTool::Paint => Color::srgb(0.8, 0.5, 0.6),
            DockTool::Roof => Color::srgb(0.7, 0.8, 0.7),
            DockTool::Foliage => Color::srgb(0.5, 0.8, 0.6),
            DockTool::Grass => Color::srgb(0.6, 0.9, 0.5),
            DockTool::Trees => Color::srgb(0.4, 0.7, 0.5),
            DockTool::Water => Color::srgb(0.5, 0.7, 0.9),
            DockTool::Effects => Color::srgb(0.9, 0.6, 0.8),
            DockTool::Camera => Color::srgb(0.7, 0.7, 0.8),
            DockTool::Settings => Color::srgb(0.8, 0.8, 0.8),
        }
    }
    
    pub fn all() -> &'static [DockTool] {
        &[
            DockTool::Build,
            DockTool::Path,
            DockTool::Terrain,
            DockTool::Paint,
            DockTool::Roof,
            DockTool::Foliage,
            DockTool::Grass,
            DockTool::Trees,
            DockTool::Water,
            DockTool::Effects,
            DockTool::Camera,
            DockTool::Settings,
        ]
    }
}

#[derive(Resource, Default)]
pub struct ActiveTool(pub DockTool);

// Compass UI components
#[derive(Component)]
pub struct CompassWidget;

#[derive(Component)]
pub struct CompassNeedle;

#[derive(Component)]
pub struct CompassRing;

// Sun Direction dial components (azimuth control)
#[derive(Component)]
pub struct SunDirectionWidget;

#[derive(Component)]
pub struct SunDirectionDial;

#[derive(Component)]
pub struct SunDirectionHandle;

// Time of Day dial components (elevation control)
#[derive(Component)]
pub struct TimeOfDayWidget;

#[derive(Component)]
pub struct TimeOfDayDial;

#[derive(Component)]
pub struct TimeOfDayHandle;

#[derive(Component)]
pub struct TimeText;

// Old names for compatibility
pub type TimeControllerWidget = TimeOfDayWidget;
pub type SunDial = TimeOfDayDial;
pub type SunHandle = TimeOfDayHandle;
