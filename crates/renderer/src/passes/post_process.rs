//! Stylized Post-Processing
//! 
//! Final image adjustments for the painterly look:
//! - Color grading (shadows/midtones/highlights)
//! - Bloom with artistic falloff
//! - Vignette
//! - Optional painterly filter (Kuwahara-style)

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use crate::settings::PostProcessSettings;

/// Post-processing render pass plugin
pub struct PostProcessPlugin;

impl Plugin for PostProcessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PostProcessSettings>();
    }
}

/// Post-process uniform buffer data
#[derive(Clone, Copy, ShaderType)]
pub struct PostProcessUniforms {
    // Color grading
    /// Shadows tint (RGB) + shadow threshold (A)
    pub shadows: Vec4,
    /// Midtones tint (RGB) + unused (A)
    pub midtones: Vec4,
    /// Highlights tint (RGB) + highlight threshold (A)
    pub highlights: Vec4,
    /// Saturation multiplier
    pub saturation: f32,
    /// Contrast
    pub contrast: f32,
    /// Brightness
    pub brightness: f32,
    
    // Bloom
    /// Bloom intensity
    pub bloom_intensity: f32,
    /// Bloom threshold
    pub bloom_threshold: f32,
    /// Bloom softness
    pub bloom_softness: f32,
    /// Bloom enabled
    pub bloom_enabled: u32,
    
    // Vignette
    /// Vignette intensity
    pub vignette_intensity: f32,
    /// Vignette smoothness
    pub vignette_smoothness: f32,
    /// Vignette enabled
    pub vignette_enabled: u32,
    
    // Painterly
    /// Painterly filter radius
    pub painterly_radius: f32,
    /// Painterly enabled
    pub painterly_enabled: u32,
    
    // Screen
    /// Screen dimensions
    pub screen_size: Vec2,
    /// Time for animated effects
    pub time: f32,
    
    pub _padding: f32,
}

impl Default for PostProcessUniforms {
    fn default() -> Self {
        Self {
            shadows: Vec4::new(0.7, 0.75, 0.9, 0.2),
            midtones: Vec4::new(1.0, 0.98, 0.95, 0.5),
            highlights: Vec4::new(1.0, 0.95, 0.85, 0.8),
            saturation: 1.15,
            contrast: 1.05,
            brightness: 1.0,
            
            bloom_intensity: 0.15,
            bloom_threshold: 0.8,
            bloom_softness: 0.5,
            bloom_enabled: 1,
            
            vignette_intensity: 0.25,
            vignette_smoothness: 0.4,
            vignette_enabled: 1,
            
            painterly_radius: 3.0,
            painterly_enabled: 0,
            
            screen_size: Vec2::new(1920.0, 1080.0),
            time: 0.0,
            _padding: 0.0,
        }
    }
}

impl PostProcessUniforms {
    pub fn from_settings(settings: &PostProcessSettings, screen_size: Vec2, time: f32) -> Self {
        Self {
            shadows: settings.shadows_tint.to_linear().to_vec4(),
            midtones: settings.midtones_tint.to_linear().to_vec4(),
            highlights: settings.highlights_tint.to_linear().to_vec4(),
            saturation: settings.saturation,
            contrast: settings.contrast,
            brightness: settings.brightness,
            
            bloom_intensity: settings.bloom_intensity,
            bloom_threshold: settings.bloom_threshold,
            bloom_softness: settings.bloom_softness,
            bloom_enabled: if settings.bloom_enabled { 1 } else { 0 },
            
            vignette_intensity: settings.vignette_intensity,
            vignette_smoothness: settings.vignette_smoothness,
            vignette_enabled: if settings.vignette_enabled { 1 } else { 0 },
            
            painterly_radius: settings.painterly_radius,
            painterly_enabled: if settings.painterly_enabled { 1 } else { 0 },
            
            screen_size,
            time,
            _padding: 0.0,
        }
    }
}

/// Color grading utilities
pub mod color {
    use bevy::prelude::*;
    
    /// Apply 3-way color balance (shadows/mids/highlights)
    pub fn color_grade(
        color: Vec3,
        shadows: Vec3,
        midtones: Vec3,
        highlights: Vec3,
    ) -> Vec3 {
        let luminance = color.dot(Vec3::new(0.299, 0.587, 0.114));
        
        // Soft transitions between zones
        let shadow_weight = (1.0 - luminance * 2.0).clamp(0.0, 1.0);
        let highlight_weight = ((luminance - 0.5) * 2.0).clamp(0.0, 1.0);
        let midtone_weight = 1.0 - shadow_weight - highlight_weight;
        
        let tint = shadows * shadow_weight 
            + midtones * midtone_weight 
            + highlights * highlight_weight;
        
        color * tint
    }
    
    /// Apply saturation adjustment
    pub fn adjust_saturation(color: Vec3, saturation: f32) -> Vec3 {
        let luminance = color.dot(Vec3::new(0.299, 0.587, 0.114));
        Vec3::splat(luminance).lerp(color, saturation)
    }
    
    /// Apply contrast adjustment
    pub fn adjust_contrast(color: Vec3, contrast: f32) -> Vec3 {
        (color - 0.5) * contrast + 0.5
    }
    
    /// Apply brightness adjustment
    pub fn adjust_brightness(color: Vec3, brightness: f32) -> Vec3 {
        color * brightness
    }
    
    /// Soft tone mapping (Reinhard variant)
    pub fn tonemap_reinhard(color: Vec3) -> Vec3 {
        color / (color + Vec3::ONE)
    }
    
    /// ACES filmic tone mapping
    pub fn tonemap_aces(color: Vec3) -> Vec3 {
        let a = 2.51;
        let b = 0.03;
        let c = 2.43;
        let d = 0.59;
        let e = 0.14;
        
        ((color * (a * color + b)) / (color * (c * color + d) + e)).clamp(Vec3::ZERO, Vec3::ONE)
    }
}

/// Bloom calculation utilities
pub mod bloom {
    use bevy::prelude::*;
    
    /// Extract bright pixels for bloom
    pub fn threshold(color: Vec3, threshold: f32, softness: f32) -> Vec3 {
        let luminance = color.dot(Vec3::new(0.299, 0.587, 0.114));
        let soft_threshold = threshold - softness;
        
        if luminance <= soft_threshold {
            Vec3::ZERO
        } else if luminance >= threshold {
            color
        } else {
            let t = (luminance - soft_threshold) / softness;
            color * t * t
        }
    }
    
    /// Gaussian blur weights for N samples
    pub fn gaussian_weights(samples: usize, sigma: f32) -> Vec<f32> {
        let mut weights = Vec::with_capacity(samples);
        let mut sum = 0.0;
        
        for i in 0..samples {
            let x = i as f32 - (samples as f32 - 1.0) / 2.0;
            let w = (-x * x / (2.0 * sigma * sigma)).exp();
            weights.push(w);
            sum += w;
        }
        
        // Normalize
        for w in &mut weights {
            *w /= sum;
        }
        
        weights
    }
}

/// Vignette calculation
pub fn calculate_vignette(uv: Vec2, intensity: f32, smoothness: f32) -> f32 {
    let center = Vec2::new(0.5, 0.5);
    let dist = (uv - center).length();
    let vignette = 1.0 - smoothstep(0.3, 0.7 + smoothness, dist);
    1.0 - (1.0 - vignette) * intensity
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
