//! Error types for the Vulkan renderer

use thiserror::Error;

#[derive(Error, Debug)]
pub enum RenderError {
    #[error("Vulkan error: {0}")]
    Vulkan(#[from] ash::vk::Result),
    
    #[error("No suitable GPU found")]
    NoSuitableGpu,
    
    #[error("No suitable queue family found")]
    NoSuitableQueueFamily,
    
    #[error("Surface creation failed")]
    SurfaceCreation,
    
    #[error("Swapchain out of date")]
    SwapchainOutOfDate,
    
    #[error("Swapchain creation failed: {0}")]
    SwapchainCreation(String),
    
    #[error("Shader compilation failed: {0}")]
    ShaderCompilation(String),
    
    #[error("Pipeline creation failed: {0}")]
    PipelineCreation(String),
    
    #[error("Memory allocation failed: {0}")]
    AllocationError(String),
    
    #[error("Window handle error")]
    WindowHandle,
    
    #[error("Renderer not initialized")]
    NotInitialized,
}

