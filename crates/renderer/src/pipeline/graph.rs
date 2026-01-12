//! Custom render graph labels and ordering
//! 
//! Defines the render pass execution order:
//! 1. Depth Prepass (Bevy built-in)
//! 2. Shadow Maps (Bevy built-in, we modify sampling)
//! 3. GBuffer / Main Pass (geometry + base lighting)
//! 4. SSAO Pass (screen-space ambient occlusion)
//! 5. Lighting Composite (combine lighting with SSAO)
//! 6. Outline Pass (edge detection)
//! 7. Atmosphere Pass (fog, sky)
//! 8. Post Process Pass (color grading, bloom, vignette)
//! 9. Final Output

use bevy::render::render_graph::RenderLabel;

/// Labels for our custom render passes
#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
pub enum StylizedPassLabel {
    /// Screen-space ambient occlusion
    Ssao,
    /// SSAO blur passes
    SsaoBlur,
    /// Soft shadow sampling (modifies shadow lookup)
    SoftShadow,
    /// Screen-space outline detection
    Outline,
    /// Atmospheric effects (fog, sky)
    Atmosphere,
    /// Post-processing (color grade, bloom, vignette)
    PostProcess,
    /// Painterly filter (optional)
    Painterly,
    /// Final composite
    Composite,
}

/// Render pass ordering constraints
pub struct PassOrdering;

impl PassOrdering {
    /// SSAO runs after depth prepass, before main lighting
    pub const SSAO_ORDER: f32 = 0.1;
    /// Soft shadows modify shadow sampling during main pass
    pub const SHADOW_ORDER: f32 = 0.15;
    /// Outlines run after main pass
    pub const OUTLINE_ORDER: f32 = 0.5;
    /// Atmosphere after outlines
    pub const ATMOSPHERE_ORDER: f32 = 0.6;
    /// Post-process last before final output
    pub const POST_PROCESS_ORDER: f32 = 0.9;
}
