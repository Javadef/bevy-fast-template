//! Core game types - For Custom Vulkan Renderer
//! 
//! Simple ECS components and settings. Rendering handled by vulkan_renderer.

use bevy::prelude::*;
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
            .unwrap_or_else(|_| PathBuf::from("."))
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
            .join("settings.json")
    }
    
    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str(&content) {
                    return settings;
                }
            }
        }
        
        let settings = Self::default();
        settings.save();
        settings
    }
    
    pub fn save(&self) {
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::config_path(), content);
        }
    }
}

// ============================================================================
// CAMERA CONTROLLER
// ============================================================================

#[derive(Component, Debug)]
pub struct CameraController {
    pub orbit_center: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub orbit_speed: f32,
    pub zoom_speed: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub keyboard_orbit_speed: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            orbit_center: Vec3::ZERO,
            distance: 10.0,
            yaw: 0.0,
            pitch: 0.3,
            orbit_speed: 0.001,
            zoom_speed: 0.5,
            min_distance: 1.0,
            max_distance: 50.0,
            keyboard_orbit_speed: 1.5,
        }
    }
}

impl CameraController {
    pub fn compute_transform(&self) -> Transform {
        let rotation = Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0);
        let offset = rotation * Vec3::new(0.0, 0.0, self.distance);
        let position = self.orbit_center + offset;
        
        Transform::from_translation(position).looking_at(self.orbit_center, Vec3::Y)
    }
}

// ============================================================================
// STYLIZED MATERIAL DATA
// ============================================================================

/// Material parameters for cel-shading (CPU-side data for Vulkan renderer)
#[derive(Debug, Clone, Copy)]
pub struct StylizedMaterialData {
    pub base_color: [f32; 4],
    pub shadow_color: [f32; 4],
    pub shadow_threshold: f32,
    pub shadow_smoothness: f32,
    pub rim_power: f32,
    pub rim_intensity: f32,
}

impl Default for StylizedMaterialData {
    fn default() -> Self {
        Self {
            base_color: [0.8, 0.6, 0.4, 1.0],      // Warm beige
            shadow_color: [0.3, 0.25, 0.35, 1.0],  // Cool purple-gray
            shadow_threshold: 0.3,
            shadow_smoothness: 0.1,
            rim_power: 3.0,
            rim_intensity: 0.4,
        }
    }
}

// ============================================================================
// MESH DATA
// ============================================================================

/// Simple vertex format for the Vulkan renderer
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

/// Simple mesh data
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    /// Create a simple cube mesh
    pub fn cube(size: f32) -> Self {
        let h = size * 0.5;
        
        // Vertices with positions, normals, and UVs
        let vertices = vec![
            // Front face
            Vertex { position: [-h, -h,  h], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] },
            Vertex { position: [ h, -h,  h], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0] },
            Vertex { position: [ h,  h,  h], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0] },
            Vertex { position: [-h,  h,  h], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0] },
            // Back face
            Vertex { position: [ h, -h, -h], normal: [0.0, 0.0, -1.0], uv: [0.0, 0.0] },
            Vertex { position: [-h, -h, -h], normal: [0.0, 0.0, -1.0], uv: [1.0, 0.0] },
            Vertex { position: [-h,  h, -h], normal: [0.0, 0.0, -1.0], uv: [1.0, 1.0] },
            Vertex { position: [ h,  h, -h], normal: [0.0, 0.0, -1.0], uv: [0.0, 1.0] },
            // Top face
            Vertex { position: [-h,  h,  h], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [ h,  h,  h], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ h,  h, -h], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-h,  h, -h], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
            // Bottom face
            Vertex { position: [-h, -h, -h], normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [ h, -h, -h], normal: [0.0, -1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ h, -h,  h], normal: [0.0, -1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-h, -h,  h], normal: [0.0, -1.0, 0.0], uv: [0.0, 1.0] },
            // Right face
            Vertex { position: [ h, -h,  h], normal: [1.0, 0.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [ h, -h, -h], normal: [1.0, 0.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ h,  h, -h], normal: [1.0, 0.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [ h,  h,  h], normal: [1.0, 0.0, 0.0], uv: [0.0, 1.0] },
            // Left face
            Vertex { position: [-h, -h, -h], normal: [-1.0, 0.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [-h, -h,  h], normal: [-1.0, 0.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [-h,  h,  h], normal: [-1.0, 0.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-h,  h, -h], normal: [-1.0, 0.0, 0.0], uv: [0.0, 1.0] },
        ];
        
        let indices = vec![
            0, 1, 2, 2, 3, 0,       // front
            4, 5, 6, 6, 7, 4,       // back
            8, 9, 10, 10, 11, 8,    // top
            12, 13, 14, 14, 15, 12, // bottom
            16, 17, 18, 18, 19, 16, // right
            20, 21, 22, 22, 23, 20, // left
        ];
        
        Self { vertices, indices }
    }
    
    /// Create a ground plane
    pub fn plane(size: f32) -> Self {
        let h = size * 0.5;
        
        let vertices = vec![
            Vertex { position: [-h, 0.0, -h], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
            Vertex { position: [ h, 0.0, -h], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
            Vertex { position: [ h, 0.0,  h], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
            Vertex { position: [-h, 0.0,  h], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
        ];
        
        let indices = vec![0, 1, 2, 2, 3, 0];
        
        Self { vertices, indices }
    }
}

// ============================================================================
// SCENE OBJECT (for Vulkan renderer)
// ============================================================================

/// An object in the scene to be rendered
#[derive(Component)]
pub struct SceneObject {
    pub mesh_data: MeshData,
    pub material: StylizedMaterialData,
    pub transform: Transform,
}
