//! # Stylized Renderer - Tiny Glade Style
//! 
//! A custom render pipeline featuring:
//! - **SSAO** - Screen-space ambient occlusion for contact shadows
//! - **XeGTAO** - Intel's Ground Truth AO (optional, high quality)
//! - **CACAO** - AMD's Combined Adaptive Compute AO (optional)
//! - **PCSS** - Percentage-closer soft shadows with contact hardening  
//! - **Outlines** - Screen-space edge detection for painterly look
//! - **Stylized Post** - Color grading, bloom, painterly effects
//! - **Atmosphere** - Distance fog, sky gradients, god rays
//! - **FSR** - AMD FidelityFX Super Resolution upscaling (optional)

use bevy::prelude::*;

pub mod pipeline;
pub mod passes;
pub mod shaders;
pub mod settings;

// Optional advanced AO/upscaling features
#[cfg(feature = "xegtao")]
pub mod xegtao;
#[cfg(feature = "fidelityfx")]
pub mod fidelityfx;

pub use pipeline::*;
pub use passes::*;
pub use settings::*;

#[cfg(feature = "xegtao")]
pub use xegtao::*;
#[cfg(feature = "fidelityfx")]
pub use fidelityfx::*;

// ============================================================================
// MAIN PLUGIN
// ============================================================================

/// Main renderer plugin - adds all custom rendering features
pub struct StylizedRendererPlugin;

impl Plugin for StylizedRendererPlugin {
    fn build(&self, app: &mut App) {
        app
            // Render settings resource
            .init_resource::<RenderSettings>()
            
            // Sub-plugins for each render feature
            .add_plugins((
                pipeline::RenderPipelinePlugin,
                passes::ssao::SsaoPlugin,
                passes::shadows::SoftShadowPlugin,
                passes::outline::OutlinePlugin,
                passes::post_process::PostProcessPlugin,
                passes::atmosphere::AtmospherePlugin,
            ));
        
        // Optional: XeGTAO (Intel's high-quality SSAO)
        #[cfg(feature = "xegtao")]
        app.add_plugins(xegtao::XeGTAOPlugin);
        
        // Optional: FidelityFX (AMD's FSR + CACAO)
        #[cfg(feature = "fidelityfx")]
        app.add_plugins(fidelityfx::FidelityFXPlugin);
    }
}

// Re-export commonly used types
pub mod prelude {
    pub use crate::{
        StylizedRendererPlugin,
        RenderSettings,
        SsaoSettings,
        ShadowSettings,
        OutlineSettings,
        PostProcessSettings,
        AtmosphereSettings,
    };
}
