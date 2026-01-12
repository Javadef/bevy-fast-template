//! Render passes - each visual effect as a separate module
//! 
//! Pass execution order:
//! 1. ssao - Screen-space ambient occlusion
//! 2. shadows - Soft shadow sampling (PCSS)
//! 3. outline - Screen-space edge detection
//! 4. atmosphere - Fog, sky, volumetrics
//! 5. post_process - Color grading, bloom, vignette, painterly

pub mod ssao;
pub mod shadows;
pub mod outline;
pub mod atmosphere;
pub mod post_process;

// Re-export pass plugins
pub use ssao::SsaoPlugin;
pub use shadows::SoftShadowPlugin;
pub use outline::OutlinePlugin;
pub use atmosphere::AtmospherePlugin;
pub use post_process::PostProcessPlugin;
