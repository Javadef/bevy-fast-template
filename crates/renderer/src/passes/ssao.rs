//! Screen-Space Ambient Occlusion (SSAO)
//! 
//! Adds contact shadows and cavity darkening for a grounded feel.
//! Uses horizon-based ambient occlusion (HBAO) variant for quality.

use bevy::prelude::*;
use bevy::render::render_resource::*;
use bevy::render::extract_component::ExtractComponent;

use crate::settings::SsaoSettings;

/// SSAO render pass plugin
pub struct SsaoPlugin;

impl Plugin for SsaoPlugin {
    fn build(&self, app: &mut App) {
        // Initialize SSAO resources
        app.init_resource::<SsaoSettings>();
        
        // Shader loading will be done when render nodes are created
        // For now, shaders are embedded or loaded on-demand
    }
}

/// SSAO uniform buffer data
#[derive(Clone, Copy, ShaderType)]
pub struct SsaoUniforms {
    /// Projection matrix for reconstructing positions
    pub projection: Mat4,
    /// Inverse projection for screen->view space
    pub inv_projection: Mat4,
    /// Sample kernel (randomized hemisphere directions)
    pub samples: [Vec4; 64],
    /// Number of active samples
    pub sample_count: u32,
    /// Sampling radius in view space
    pub radius: f32,
    /// Bias to prevent self-occlusion
    pub bias: f32,
    /// Intensity multiplier
    pub intensity: f32,
    /// Power curve for falloff
    pub power: f32,
    /// Screen dimensions
    pub screen_size: Vec2,
    /// Noise scale (for tiling noise texture)
    pub noise_scale: Vec2,
}

impl Default for SsaoUniforms {
    fn default() -> Self {
        Self {
            projection: Mat4::IDENTITY,
            inv_projection: Mat4::IDENTITY,
            samples: [Vec4::ZERO; 64],
            sample_count: 16,
            radius: 0.5,
            bias: 0.025,
            intensity: 1.5,
            power: 2.0,
            screen_size: Vec2::new(1920.0, 1080.0),
            noise_scale: Vec2::new(1920.0 / 4.0, 1080.0 / 4.0),
        }
    }
}

/// Generate hemisphere sample kernel for SSAO
pub fn generate_ssao_kernel(sample_count: u32) -> [Vec4; 64] {
    let mut samples = [Vec4::ZERO; 64];
    
    for i in 0..sample_count.min(64) as usize {
        // Random point in hemisphere
        let xi1 = hash_float(i as u32);
        let xi2 = hash_float(i as u32 + 64);
        let xi3 = hash_float(i as u32 + 128);
        
        // Cosine-weighted hemisphere sampling
        let phi = 2.0 * std::f32::consts::PI * xi1;
        let cos_theta = (1.0 - xi2).sqrt();
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
        
        let mut sample = Vec3::new(
            sin_theta * phi.cos(),
            sin_theta * phi.sin(),
            cos_theta,
        );
        
        // Scale samples to concentrate near origin (closer samples more important)
        let scale = (i as f32 + 1.0) / sample_count as f32;
        let scale = lerp(0.1, 1.0, scale * scale);
        sample *= scale * xi3;
        
        samples[i] = sample.extend(0.0);
    }
    
    samples
}

/// Simple hash function for deterministic "random" values
fn hash_float(seed: u32) -> f32 {
    let mut x = seed;
    x = ((x >> 16) ^ x).wrapping_mul(0x45d9f3b);
    x = ((x >> 16) ^ x).wrapping_mul(0x45d9f3b);
    x = (x >> 16) ^ x;
    (x as f32) / (u32::MAX as f32)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Component to mark cameras that should have SSAO applied
#[derive(Component, Clone, Default)]
pub struct SsaoCamera {
    pub enabled: bool,
}

impl ExtractComponent for SsaoCamera {
    type QueryData = &'static SsaoCamera;
    type QueryFilter = With<Camera>;
    type Out = SsaoCamera;

    fn extract_component(item: bevy::ecs::query::QueryItem<'_, Self::QueryData>) -> Option<Self::Out> {
        Some(item.clone())
    }
}
