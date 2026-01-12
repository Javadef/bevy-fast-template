//! Shader loading and common shader code
//! 
//! Shared shader utilities and constants.

/// Embedded shader source strings for fallback
pub mod embedded {
    /// Common shader utilities (noise, math, etc.)
    pub const COMMON: &str = include_str!("../../../assets/shaders/renderer/common.wgsl");
}

/// Shader asset paths
pub mod paths {
    pub const SSAO: &str = "shaders/renderer/ssao.wgsl";
    pub const SSAO_BLUR: &str = "shaders/renderer/ssao_blur.wgsl";
    pub const SOFT_SHADOWS: &str = "shaders/renderer/soft_shadows.wgsl";
    pub const OUTLINE: &str = "shaders/renderer/outline.wgsl";
    pub const ATMOSPHERE: &str = "shaders/renderer/atmosphere.wgsl";
    pub const POST_PROCESS: &str = "shaders/renderer/post_process.wgsl";
    pub const BLOOM: &str = "shaders/renderer/bloom.wgsl";
    pub const KUWAHARA: &str = "shaders/renderer/kuwahara.wgsl";
    pub const COMMON: &str = "shaders/renderer/common.wgsl";
}
