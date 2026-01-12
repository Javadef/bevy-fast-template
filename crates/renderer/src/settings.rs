//! Renderer configuration settings
//! 
//! All render features can be configured at runtime.

use bevy::prelude::*;

/// Master render settings - controls all stylized rendering features
#[derive(Resource, Clone, Debug)]
pub struct RenderSettings {
    pub ssao: SsaoSettings,
    pub shadows: ShadowSettings,
    pub outline: OutlineSettings,
    pub post_process: PostProcessSettings,
    pub atmosphere: AtmosphereSettings,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            ssao: SsaoSettings::default(),
            shadows: ShadowSettings::default(),
            outline: OutlineSettings::default(),
            post_process: PostProcessSettings::default(),
            atmosphere: AtmosphereSettings::default(),
        }
    }
}

// ============================================================================
// SSAO SETTINGS
// ============================================================================

/// Screen-Space Ambient Occlusion configuration
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct SsaoSettings {
    /// Enable/disable SSAO
    pub enabled: bool,
    /// Number of samples per pixel (higher = better quality, slower)
    pub samples: u32,
    /// Radius of occlusion sampling in world units
    pub radius: f32,
    /// Intensity of the darkening effect
    pub intensity: f32,
    /// Bias to prevent self-occlusion artifacts
    pub bias: f32,
    /// Power curve for falloff
    pub power: f32,
    /// Enable temporal filtering (reduces noise)
    pub temporal_filter: bool,
    /// Blur passes for smoothing
    pub blur_passes: u32,
}

impl Default for SsaoSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            samples: 16,
            radius: 0.5,
            intensity: 1.5,
            bias: 0.025,
            power: 2.0,
            temporal_filter: true,
            blur_passes: 2,
        }
    }
}

// ============================================================================
// SOFT SHADOW SETTINGS
// ============================================================================

/// Percentage-Closer Soft Shadows configuration
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct ShadowSettings {
    /// Enable soft shadows (falls back to hard if disabled)
    pub soft_shadows: bool,
    /// Number of blocker search samples
    pub blocker_samples: u32,
    /// Number of PCF filter samples
    pub pcf_samples: u32,
    /// Light size for penumbra calculation (larger = softer)
    pub light_size: f32,
    /// Maximum penumbra size
    pub max_penumbra: f32,
    /// Enable contact hardening (shadows sharper near contact)
    pub contact_hardening: bool,
    /// Bias to prevent shadow acne
    pub bias: f32,
    /// Normal bias for curved surfaces
    pub normal_bias: f32,
}

impl Default for ShadowSettings {
    fn default() -> Self {
        Self {
            soft_shadows: true,
            blocker_samples: 16,
            pcf_samples: 32,
            light_size: 0.02,
            max_penumbra: 0.1,
            contact_hardening: true,
            bias: 0.001,
            normal_bias: 0.5,
        }
    }
}

// ============================================================================
// OUTLINE SETTINGS
// ============================================================================

/// Screen-space outline/edge detection configuration
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct OutlineSettings {
    /// Enable outline rendering
    pub enabled: bool,
    /// Outline color
    pub color: Color,
    /// Base outline thickness in pixels
    pub thickness: f32,
    /// Depth edge detection threshold
    pub depth_threshold: f32,
    /// Normal edge detection threshold
    pub normal_threshold: f32,
    /// Color edge detection threshold
    pub color_threshold: f32,
    /// Outline fades on lit edges
    pub light_fade: bool,
    /// Distance-based thickness scaling
    pub distance_fade: bool,
    /// Maximum distance for outlines
    pub max_distance: f32,
}

impl Default for OutlineSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            color: Color::srgba(0.15, 0.12, 0.1, 0.8),
            thickness: 1.5,
            depth_threshold: 0.1,
            normal_threshold: 0.5,
            color_threshold: 0.1,
            light_fade: true,
            distance_fade: true,
            max_distance: 50.0,
        }
    }
}

// ============================================================================
// POST-PROCESS SETTINGS  
// ============================================================================

/// Stylized post-processing configuration
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct PostProcessSettings {
    /// Enable all post-processing
    pub enabled: bool,
    
    // Color grading
    /// Shadows tint color (cool colors typical)
    pub shadows_tint: Color,
    /// Midtones tint color
    pub midtones_tint: Color,
    /// Highlights tint color (warm colors typical)
    pub highlights_tint: Color,
    /// Overall saturation multiplier
    pub saturation: f32,
    /// Contrast adjustment
    pub contrast: f32,
    /// Brightness adjustment
    pub brightness: f32,
    
    // Bloom
    /// Enable bloom effect
    pub bloom_enabled: bool,
    /// Bloom intensity
    pub bloom_intensity: f32,
    /// Bloom threshold (luminance cutoff)
    pub bloom_threshold: f32,
    /// Bloom softness/spread
    pub bloom_softness: f32,
    
    // Vignette
    /// Enable vignette
    pub vignette_enabled: bool,
    /// Vignette intensity (0-1)
    pub vignette_intensity: f32,
    /// Vignette smoothness
    pub vignette_smoothness: f32,
    
    // Painterly effects
    /// Enable painterly filter (Kuwahara-style)
    pub painterly_enabled: bool,
    /// Painterly filter radius
    pub painterly_radius: f32,
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            
            // Tiny Glade-style color grading: cool shadows, warm highlights
            shadows_tint: Color::srgb(0.7, 0.75, 0.9),
            midtones_tint: Color::srgb(1.0, 0.98, 0.95),
            highlights_tint: Color::srgb(1.0, 0.95, 0.85),
            saturation: 1.15,
            contrast: 1.05,
            brightness: 1.0,
            
            bloom_enabled: true,
            bloom_intensity: 0.15,
            bloom_threshold: 0.8,
            bloom_softness: 0.5,
            
            vignette_enabled: true,
            vignette_intensity: 0.25,
            vignette_smoothness: 0.4,
            
            painterly_enabled: false, // Optional, can be heavy
            painterly_radius: 3.0,
        }
    }
}

// ============================================================================
// ATMOSPHERE SETTINGS
// ============================================================================

/// Atmospheric effects configuration
#[derive(Clone, Debug, bevy::prelude::Resource)]
pub struct AtmosphereSettings {
    /// Enable atmospheric effects
    pub enabled: bool,
    
    // Distance fog
    /// Enable distance-based fog
    pub fog_enabled: bool,
    /// Fog color at max distance
    pub fog_color: Color,
    /// Fog start distance
    pub fog_start: f32,
    /// Fog end distance (fully fogged)
    pub fog_end: f32,
    /// Fog density curve (1.0 = linear, 2.0 = quadratic)
    pub fog_density: f32,
    
    // Height fog
    /// Enable height-based fog (valleys hazier)
    pub height_fog_enabled: bool,
    /// Height fog base level
    pub height_fog_base: f32,
    /// Height fog falloff rate
    pub height_fog_falloff: f32,
    
    // Sky
    /// Sky zenith color (top)
    pub sky_zenith: Color,
    /// Sky horizon color
    pub sky_horizon: Color,
    /// Ground color (below horizon)
    pub ground_color: Color,
    
    // Sun
    /// Sun disk color
    pub sun_color: Color,
    /// Sun disk size
    pub sun_size: f32,
    /// Sun halo/glow intensity
    pub sun_halo: f32,
}

impl Default for AtmosphereSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            
            fog_enabled: true,
            fog_color: Color::srgb(0.8, 0.85, 0.95),
            fog_start: 20.0,
            fog_end: 100.0,
            fog_density: 1.5,
            
            height_fog_enabled: true,
            height_fog_base: 0.0,
            height_fog_falloff: 0.1,
            
            sky_zenith: Color::srgb(0.4, 0.6, 0.9),
            sky_horizon: Color::srgb(0.8, 0.85, 0.95),
            ground_color: Color::srgb(0.3, 0.35, 0.3),
            
            sun_color: Color::srgb(1.0, 0.95, 0.8),
            sun_size: 0.05,
            sun_halo: 0.3,
        }
    }
}

// ============================================================================
// QUALITY PRESETS
// ============================================================================

impl RenderSettings {
    /// Low quality preset - for weaker hardware
    pub fn low() -> Self {
        Self {
            ssao: SsaoSettings {
                enabled: true,
                samples: 8,
                blur_passes: 1,
                temporal_filter: false,
                ..Default::default()
            },
            shadows: ShadowSettings {
                soft_shadows: false,
                ..Default::default()
            },
            outline: OutlineSettings::default(),
            post_process: PostProcessSettings {
                bloom_enabled: false,
                painterly_enabled: false,
                ..Default::default()
            },
            atmosphere: AtmosphereSettings {
                height_fog_enabled: false,
                ..Default::default()
            },
        }
    }
    
    /// Medium quality preset - balanced
    pub fn medium() -> Self {
        Self {
            ssao: SsaoSettings {
                samples: 16,
                ..Default::default()
            },
            shadows: ShadowSettings {
                blocker_samples: 16,
                pcf_samples: 16,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    
    /// High quality preset - full features
    pub fn high() -> Self {
        Self {
            ssao: SsaoSettings {
                samples: 32,
                blur_passes: 3,
                ..Default::default()
            },
            shadows: ShadowSettings {
                blocker_samples: 32,
                pcf_samples: 64,
                ..Default::default()
            },
            post_process: PostProcessSettings {
                painterly_enabled: true,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    
    /// Ultra quality preset - maximum visual fidelity
    pub fn ultra() -> Self {
        Self {
            ssao: SsaoSettings {
                samples: 64,
                blur_passes: 4,
                ..Default::default()
            },
            shadows: ShadowSettings {
                blocker_samples: 64,
                pcf_samples: 128,
                ..Default::default()
            },
            post_process: PostProcessSettings {
                painterly_enabled: true,
                painterly_radius: 4.0,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}
