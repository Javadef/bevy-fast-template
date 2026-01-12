//! XeGTAO Integration Module
//! 
//! Intel's Ground Truth Ambient Occlusion - high quality, efficient SSAO
//! Based on: https://github.com/GameTechDev/XeGTAO

use bevy::prelude::*;
use bytemuck::{Pod, Zeroable};

/// XeGTAO Plugin - Adds Intel's GTAO to the render pipeline
pub struct XeGTAOPlugin;

impl Plugin for XeGTAOPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<XeGTAOSettings>()
            .add_systems(Startup, setup_xegtao)
            .add_systems(Update, update_xegtao_uniforms);
    }
}

/// Quality levels for XeGTAO
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum XeGTAOQuality {
    /// 1 slice, 2 steps - Fast, lower quality
    Low,
    /// 2 slices, 2 steps - Good balance
    #[default]
    Medium,
    /// 3 slices, 3 steps - High quality
    High,
    /// 9 slices, 3 steps - Maximum quality
    Ultra,
}

impl XeGTAOQuality {
    pub fn slice_count(&self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
            Self::Ultra => 9,
        }
    }
    
    pub fn steps_per_slice(&self) -> u32 {
        match self {
            Self::Low | Self::Medium => 2,
            Self::High | Self::Ultra => 3,
        }
    }
}

/// XeGTAO configuration settings
#[derive(Resource, Debug, Clone)]
pub struct XeGTAOSettings {
    /// Enable/disable XeGTAO
    pub enabled: bool,
    
    /// Quality preset
    pub quality: XeGTAOQuality,
    
    /// Number of spatial denoise passes (0-3)
    pub denoise_passes: u32,
    
    /// World-space AO radius
    pub radius: f32,
    
    /// Effect intensity multiplier
    pub radius_multiplier: f32,
    
    /// Distance falloff range
    pub falloff_range: f32,
    
    /// Sample distribution power (affects sampling density)
    pub sample_distribution_power: f32,
    
    /// Compensation for thin occluders
    pub thin_occluder_compensation: f32,
    
    /// Final value power curve
    pub final_value_power: f32,
    
    /// Depth mip sampling offset
    pub depth_mip_sampling_offset: f32,
}

impl Default for XeGTAOSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            quality: XeGTAOQuality::Medium,
            denoise_passes: 2,
            radius: 0.5,
            radius_multiplier: 1.0,
            falloff_range: 0.615,
            sample_distribution_power: 2.0,
            thin_occluder_compensation: 0.0,
            final_value_power: 2.2,
            depth_mip_sampling_offset: 3.3,
        }
    }
}

impl XeGTAOSettings {
    /// Low quality preset - Fast, suitable for low-end hardware
    pub fn low() -> Self {
        Self {
            quality: XeGTAOQuality::Low,
            denoise_passes: 1,
            radius: 0.4,
            ..Default::default()
        }
    }
    
    /// Medium quality preset - Good balance
    pub fn medium() -> Self {
        Self::default()
    }
    
    /// High quality preset - Better quality, more expensive
    pub fn high() -> Self {
        Self {
            quality: XeGTAOQuality::High,
            denoise_passes: 2,
            radius: 0.5,
            ..Default::default()
        }
    }
    
    /// Ultra quality preset - Maximum quality
    pub fn ultra() -> Self {
        Self {
            quality: XeGTAOQuality::Ultra,
            denoise_passes: 3,
            radius: 0.6,
            final_value_power: 2.0,
            ..Default::default()
        }
    }
}

/// GPU uniform buffer for XeGTAO shader
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct XeGTAOUniforms {
    // Quality settings
    pub quality_level: u32,
    pub denoise_passes: u32,
    pub _pad0: [u32; 2],
    
    // Radius settings
    pub radius: f32,
    pub radius_multiplier: f32,
    pub falloff_range: f32,
    pub sample_distribution_power: f32,
    
    pub thin_occluder_compensation: f32,
    pub final_value_power: f32,
    pub depth_mip_sampling_offset: f32,
    pub _pad1: f32,
    
    // Viewport
    pub viewport_size: [f32; 2],
    pub viewport_pixel_size: [f32; 2],
    
    // NDC to view
    pub ndc_to_view_mul: [f32; 2],
    pub ndc_to_view_add: [f32; 2],
    
    // Matrices (column-major)
    pub view_matrix: [[f32; 4]; 4],
    pub proj_matrix: [[f32; 4]; 4],
}

fn setup_xegtao(mut _commands: Commands) {
    info!("XeGTAO initialized");
}

fn update_xegtao_uniforms(
    settings: Res<XeGTAOSettings>,
    _cameras: Query<&Camera>,
) {
    if !settings.is_changed() {
        return;
    }
    
    // Uniforms would be updated here when render node is wired
    // This is placeholder for the actual implementation
}

/// Convert settings to GPU uniforms
pub fn settings_to_uniforms(
    settings: &XeGTAOSettings,
    viewport_size: Vec2,
    view_matrix: Mat4,
    proj_matrix: Mat4,
) -> XeGTAOUniforms {
    let pixel_size = 1.0 / viewport_size;
    
    // Calculate NDC to view space conversion constants
    let inv_proj = proj_matrix.inverse();
    let ndc_to_view_mul = Vec2::new(inv_proj.x_axis.x, inv_proj.y_axis.y);
    let ndc_to_view_add = Vec2::new(inv_proj.w_axis.x, inv_proj.w_axis.y);
    
    XeGTAOUniforms {
        quality_level: settings.quality as u32,
        denoise_passes: settings.denoise_passes,
        _pad0: [0; 2],
        
        radius: settings.radius,
        radius_multiplier: settings.radius_multiplier,
        falloff_range: settings.falloff_range,
        sample_distribution_power: settings.sample_distribution_power,
        
        thin_occluder_compensation: settings.thin_occluder_compensation,
        final_value_power: settings.final_value_power,
        depth_mip_sampling_offset: settings.depth_mip_sampling_offset,
        _pad1: 0.0,
        
        viewport_size: viewport_size.to_array(),
        viewport_pixel_size: pixel_size.to_array(),
        
        ndc_to_view_mul: ndc_to_view_mul.to_array(),
        ndc_to_view_add: ndc_to_view_add.to_array(),
        
        view_matrix: view_matrix.to_cols_array_2d(),
        proj_matrix: proj_matrix.to_cols_array_2d(),
    }
}
