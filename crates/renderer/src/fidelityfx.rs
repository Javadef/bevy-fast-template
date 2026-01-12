//! AMD FidelityFX Integration Module
//! 
//! Includes FSR (Super Resolution) and CACAO (Ambient Occlusion)
//! Based on: https://github.com/GPUOpen-Effects/FidelityFX-FSR
//!           https://github.com/GPUOpen-Effects/FidelityFX-CACAO

use bevy::prelude::*;
use bytemuck::{Pod, Zeroable};

// ============================================================================
// FidelityFX Plugin
// ============================================================================

/// FidelityFX Plugin - Adds AMD's effects to the render pipeline
pub struct FidelityFXPlugin;

impl Plugin for FidelityFXPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FsrSettings>()
            .init_resource::<CacaoSettings>()
            .add_systems(Startup, setup_fidelityfx);
    }
}

fn setup_fidelityfx() {
    info!("FidelityFX initialized (FSR + CACAO)");
}

// ============================================================================
// FSR (FidelityFX Super Resolution) 1.0
// ============================================================================

/// FSR quality presets
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FsrQuality {
    /// Render at 77% resolution (1.3x upscale)
    UltraQuality,
    /// Render at 67% resolution (1.5x upscale)
    #[default]
    Quality,
    /// Render at 59% resolution (1.7x upscale)
    Balanced,
    /// Render at 50% resolution (2.0x upscale)
    Performance,
    /// Render at 33% resolution (3.0x upscale) - Ultra Performance
    UltraPerformance,
}

impl FsrQuality {
    /// Get the render scale factor (0.0 - 1.0)
    pub fn render_scale(&self) -> f32 {
        match self {
            Self::UltraQuality => 0.77,
            Self::Quality => 0.67,
            Self::Balanced => 0.59,
            Self::Performance => 0.50,
            Self::UltraPerformance => 0.33,
        }
    }
    
    /// Get the upscale factor
    pub fn upscale_factor(&self) -> f32 {
        1.0 / self.render_scale()
    }
    
    /// Calculate render resolution from output resolution
    pub fn render_resolution(&self, output: UVec2) -> UVec2 {
        let scale = self.render_scale();
        UVec2::new(
            (output.x as f32 * scale) as u32,
            (output.y as f32 * scale) as u32,
        )
    }
}

/// FSR configuration settings
#[derive(Resource, Debug, Clone)]
pub struct FsrSettings {
    /// Enable/disable FSR
    pub enabled: bool,
    
    /// Quality preset
    pub quality: FsrQuality,
    
    /// RCAS sharpness (0.0 = max sharp, 2.0 = no sharpening)
    pub sharpness: f32,
    
    /// Enable RCAS (Robust Contrast Adaptive Sharpening) pass
    pub enable_rcas: bool,
}

impl Default for FsrSettings {
    fn default() -> Self {
        Self {
            enabled: false, // Off by default, user can enable
            quality: FsrQuality::Quality,
            sharpness: 0.2,
            enable_rcas: true,
        }
    }
}

impl FsrSettings {
    /// Performance preset - Maximum FPS boost
    pub fn performance() -> Self {
        Self {
            enabled: true,
            quality: FsrQuality::Performance,
            sharpness: 0.1,
            enable_rcas: true,
        }
    }
    
    /// Balanced preset - Good balance of quality and performance
    pub fn balanced() -> Self {
        Self {
            enabled: true,
            quality: FsrQuality::Balanced,
            sharpness: 0.2,
            enable_rcas: true,
        }
    }
    
    /// Quality preset - Better quality with some performance gain
    pub fn quality() -> Self {
        Self {
            enabled: true,
            quality: FsrQuality::Quality,
            sharpness: 0.25,
            enable_rcas: true,
        }
    }
    
    /// Ultra Quality preset - Near-native quality
    pub fn ultra_quality() -> Self {
        Self {
            enabled: true,
            quality: FsrQuality::UltraQuality,
            sharpness: 0.3,
            enable_rcas: true,
        }
    }
}

/// GPU uniform buffer for FSR shader
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct FsrUniforms {
    pub input_size: [f32; 2],
    pub output_size: [f32; 2],
    
    pub scale: [f32; 2],
    pub sharpness: f32,
    pub _pad: f32,
    
    // EASU constants
    pub con0: [f32; 4],
    pub con1: [f32; 4],
    pub con2: [f32; 4],
    pub con3: [f32; 4],
}

/// Calculate FSR EASU constants
pub fn calculate_fsr_constants(
    input_size: Vec2,
    output_size: Vec2,
) -> FsrUniforms {
    let scale = output_size / input_size;
    
    // Constants for EASU (simplified - full implementation would be more complex)
    FsrUniforms {
        input_size: input_size.to_array(),
        output_size: output_size.to_array(),
        scale: scale.to_array(),
        sharpness: 0.0,
        _pad: 0.0,
        con0: [input_size.x, input_size.y, 1.0 / input_size.x, 1.0 / input_size.y],
        con1: [1.0 / output_size.x, 1.0 / output_size.y, 0.5 / input_size.x, 0.5 / input_size.y],
        con2: [-1.0 / input_size.x, 2.0 / input_size.y, 1.0 / input_size.x, 2.0 / input_size.y],
        con3: [0.0, 4.0 / input_size.y, 0.0, 0.0],
    }
}

// ============================================================================
// CACAO (Combined Adaptive Compute Ambient Occlusion)
// ============================================================================

/// CACAO quality presets
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CacaoQuality {
    /// 4 samples - Fastest
    Lowest,
    /// 6 samples - Fast
    Low,
    /// 10 samples - Balanced
    #[default]
    Medium,
    /// 16 samples - High quality
    High,
    /// 24 samples - Maximum quality
    Highest,
}

impl CacaoQuality {
    pub fn sample_count(&self) -> u32 {
        match self {
            Self::Lowest => 4,
            Self::Low => 6,
            Self::Medium => 10,
            Self::High => 16,
            Self::Highest => 24,
        }
    }
    
    pub fn blur_passes(&self) -> u32 {
        match self {
            Self::Lowest => 0,
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
            Self::Highest => 4,
        }
    }
}

/// CACAO configuration settings
#[derive(Resource, Debug, Clone)]
pub struct CacaoSettings {
    /// Enable/disable CACAO
    pub enabled: bool,
    
    /// Quality preset
    pub quality: CacaoQuality,
    
    /// World-space AO radius
    pub radius: f32,
    
    /// Shadow intensity multiplier
    pub shadow_multiplier: f32,
    
    /// Shadow power curve
    pub shadow_power: f32,
    
    /// Maximum shadow value (clamped)
    pub shadow_clamp: f32,
    
    /// Horizon angle threshold
    pub horizon_angle_threshold: f32,
    
    /// Fade out start distance
    pub fade_out_from: f32,
    
    /// Fade out end distance
    pub fade_out_to: f32,
    
    /// Sharpness of AO edges
    pub sharpness: f32,
    
    /// Detail shadow strength
    pub detail_shadow_strength: f32,
    
    /// Bilateral filter sigma
    pub bilateral_sigma_squared: f32,
    
    /// Bilateral similarity distance
    pub bilateral_similarity_distance_sigma: f32,
    
    /// Render at half resolution
    pub half_resolution: bool,
}

impl Default for CacaoSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            quality: CacaoQuality::Medium,
            radius: 0.5,
            shadow_multiplier: 1.0,
            shadow_power: 1.5,
            shadow_clamp: 0.98,
            horizon_angle_threshold: 0.06,
            fade_out_from: 50.0,
            fade_out_to: 300.0,
            sharpness: 0.98,
            detail_shadow_strength: 0.5,
            bilateral_sigma_squared: 5.0,
            bilateral_similarity_distance_sigma: 0.01,
            half_resolution: true, // Default to half-res for performance
        }
    }
}

impl CacaoSettings {
    /// Performance preset - Fast AO
    pub fn performance() -> Self {
        Self {
            quality: CacaoQuality::Low,
            half_resolution: true,
            radius: 0.4,
            ..Default::default()
        }
    }
    
    /// Balanced preset
    pub fn balanced() -> Self {
        Self::default()
    }
    
    /// Quality preset
    pub fn high_quality() -> Self {
        Self {
            quality: CacaoQuality::High,
            half_resolution: false,
            radius: 0.6,
            ..Default::default()
        }
    }
}

/// GPU uniform buffer for CACAO shader
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct CacaoUniforms {
    pub quality_level: u32,
    pub _pad0: [u32; 3],
    
    pub radius: f32,
    pub shadow_multiplier: f32,
    pub shadow_power: f32,
    pub shadow_clamp: f32,
    
    pub horizon_angle_threshold: f32,
    pub fade_out_from: f32,
    pub fade_out_to: f32,
    pub sharpness: f32,
    
    pub detail_shadow_strength: f32,
    pub blur_pass_count: u32,
    pub bilateral_sigma_squared: f32,
    pub bilateral_similarity_distance_sigma: f32,
    
    pub viewport_size: [f32; 2],
    pub viewport_pixel_size: [f32; 2],
    
    pub half_viewport_pixel_size: [f32; 2],
    pub depth_unpack_consts: [f32; 2],
    
    pub ndc_to_view_mul: [f32; 2],
    pub ndc_to_view_add: [f32; 2],
    
    pub proj_matrix: [[f32; 4]; 4],
    
    pub frame_index: u32,
    pub _pad1: [u32; 3],
}

/// Convert CACAO settings to GPU uniforms
pub fn cacao_settings_to_uniforms(
    settings: &CacaoSettings,
    viewport_size: Vec2,
    proj_matrix: Mat4,
    frame_index: u32,
) -> CacaoUniforms {
    let pixel_size = 1.0 / viewport_size;
    
    let inv_proj = proj_matrix.inverse();
    let ndc_to_view_mul = Vec2::new(inv_proj.x_axis.x, inv_proj.y_axis.y);
    let ndc_to_view_add = Vec2::new(inv_proj.w_axis.x, inv_proj.w_axis.y);
    
    // Depth linearization constants
    let near = proj_matrix.w_axis.z / (proj_matrix.z_axis.z - 1.0);
    let far = proj_matrix.w_axis.z / (proj_matrix.z_axis.z + 1.0);
    
    CacaoUniforms {
        quality_level: settings.quality as u32,
        _pad0: [0; 3],
        
        radius: settings.radius,
        shadow_multiplier: settings.shadow_multiplier,
        shadow_power: settings.shadow_power,
        shadow_clamp: settings.shadow_clamp,
        
        horizon_angle_threshold: settings.horizon_angle_threshold,
        fade_out_from: settings.fade_out_from,
        fade_out_to: settings.fade_out_to,
        sharpness: settings.sharpness,
        
        detail_shadow_strength: settings.detail_shadow_strength,
        blur_pass_count: settings.quality.blur_passes(),
        bilateral_sigma_squared: settings.bilateral_sigma_squared,
        bilateral_similarity_distance_sigma: settings.bilateral_similarity_distance_sigma,
        
        viewport_size: viewport_size.to_array(),
        viewport_pixel_size: pixel_size.to_array(),
        
        half_viewport_pixel_size: (pixel_size * 0.5).to_array(),
        depth_unpack_consts: [near * far, far - near],
        
        ndc_to_view_mul: ndc_to_view_mul.to_array(),
        ndc_to_view_add: ndc_to_view_add.to_array(),
        
        proj_matrix: proj_matrix.to_cols_array_2d(),
        
        frame_index,
        _pad1: [0; 3],
    }
}
