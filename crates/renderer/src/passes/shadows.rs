//! Percentage-Closer Soft Shadows (PCSS)
//! 
//! Implements soft shadows with contact hardening:
//! - Shadows are sharp near contact points
//! - Shadows soften with distance from occluder
//! - Much more realistic than uniform PCF

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use crate::settings::ShadowSettings;

/// Soft shadow plugin
pub struct SoftShadowPlugin;

impl Plugin for SoftShadowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShadowSettings>();
    }
}

/// Soft shadow uniform data (injected into lighting shaders)
#[derive(Clone, Copy, ShaderType)]
pub struct SoftShadowUniforms {
    /// Light source size (larger = softer shadows)
    pub light_size: f32,
    /// Number of blocker search samples
    pub blocker_samples: u32,
    /// Number of PCF filter samples
    pub pcf_samples: u32,
    /// Maximum penumbra width
    pub max_penumbra: f32,
    /// Shadow bias
    pub bias: f32,
    /// Normal-based bias
    pub normal_bias: f32,
    /// Enable contact hardening
    pub contact_hardening: u32,
    /// Padding for alignment
    pub _padding: f32,
}

impl Default for SoftShadowUniforms {
    fn default() -> Self {
        Self {
            light_size: 0.02,
            blocker_samples: 16,
            pcf_samples: 32,
            max_penumbra: 0.1,
            bias: 0.001,
            normal_bias: 0.5,
            contact_hardening: 1,
            _padding: 0.0,
        }
    }
}

impl From<&ShadowSettings> for SoftShadowUniforms {
    fn from(settings: &ShadowSettings) -> Self {
        Self {
            light_size: settings.light_size,
            blocker_samples: settings.blocker_samples,
            pcf_samples: settings.pcf_samples,
            max_penumbra: settings.max_penumbra,
            bias: settings.bias,
            normal_bias: settings.normal_bias,
            contact_hardening: if settings.contact_hardening { 1 } else { 0 },
            _padding: 0.0,
        }
    }
}

/// Poisson disk samples for shadow filtering
/// Pre-computed for consistent quality
pub const POISSON_DISK_16: [Vec2; 16] = [
    Vec2::new(-0.94201624, -0.39906216),
    Vec2::new(0.94558609, -0.76890725),
    Vec2::new(-0.094184101, -0.92938870),
    Vec2::new(0.34495938, 0.29387760),
    Vec2::new(-0.91588581, 0.45771432),
    Vec2::new(-0.81544232, -0.87912464),
    Vec2::new(-0.38277543, 0.27676845),
    Vec2::new(0.97484398, 0.75648379),
    Vec2::new(0.44323325, -0.97511554),
    Vec2::new(0.53742981, -0.47373420),
    Vec2::new(-0.26496911, -0.41893023),
    Vec2::new(0.79197514, 0.19090188),
    Vec2::new(-0.24188840, 0.99706507),
    Vec2::new(-0.81409955, 0.91437590),
    Vec2::new(0.19984126, 0.78641367),
    Vec2::new(0.14383161, -0.14100790),
];

/// Generate rotated Poisson disk for per-pixel variation
pub fn rotate_poisson_disk(samples: &[Vec2], angle: f32) -> Vec<Vec2> {
    let sin_a = angle.sin();
    let cos_a = angle.cos();
    
    samples.iter().map(|s| {
        Vec2::new(
            s.x * cos_a - s.y * sin_a,
            s.x * sin_a + s.y * cos_a,
        )
    }).collect()
}
