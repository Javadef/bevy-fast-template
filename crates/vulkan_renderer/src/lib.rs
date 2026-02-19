//! # Vulkan Renderer - Tiny Glade Style
//!
//! Custom Vulkan renderer using ash, following Tiny Glade's architecture:
//! - Raw Vulkan via ash (no wgpu abstraction)
//! - HLSL shaders compiled to SPIR-V
//! - GPU-driven rendering
//! - Software ray tracing via BVH

mod commands;
mod context;
mod error;
mod memory;
mod pipeline;
mod shaders;
mod swapchain;

pub use commands::{CommandSystem, FrameSync};
pub use context::VulkanContext;
pub use error::RenderError;
pub use memory::{AllocatedBuffer, AllocatedImage, GpuAllocator};
pub use pipeline::GraphicsPipeline;
pub use shaders::{stylized_shaders, ShaderCompiler};
pub use swapchain::Swapchain;

use ash::vk;
use raw_window_handle::HasWindowHandle;

pub type Result<T> = std::result::Result<T, RenderError>;

/// Main renderer - owns all Vulkan resources
pub struct VulkanRenderer {
    context: Option<VulkanContext>,
    swapchain: Option<Swapchain>,
    pipeline: Option<GraphicsPipeline>,
    commands: Option<CommandSystem>,
    allocator: Option<GpuAllocator>,
    compiler: Option<ShaderCompiler>,

    // State
    needs_resize: bool,
    width: u32,
    height: u32,
}

impl VulkanRenderer {
    pub fn new() -> Self {
        Self {
            context: None,
            swapchain: None,
            pipeline: None,
            commands: None,
            allocator: None,
            compiler: None,
            needs_resize: false,
            width: 0,
            height: 0,
        }
    }

    /// Initialize with window
    pub fn init(&mut self, window: &impl HasWindowHandle, width: u32, height: u32) -> Result<()> {
        log::info!("Initializing Vulkan renderer...");

        // Create context
        let context = VulkanContext::new(window)?;

        // Create allocator
        let allocator = GpuAllocator::new(&context)?;

        // Create shader compiler
        let compiler = ShaderCompiler::new()?;

        // Create swapchain
        let swapchain = Swapchain::new(&context, width, height)?;

        // Create pipeline
        let pipeline = GraphicsPipeline::new(&context, &swapchain, &compiler)?;

        // Create command system
        let commands = CommandSystem::new(&context, swapchain.images.len())?;

        self.context = Some(context);
        self.allocator = Some(allocator);
        self.compiler = Some(compiler);
        self.swapchain = Some(swapchain);
        self.pipeline = Some(pipeline);
        self.commands = Some(commands);
        self.width = width;
        self.height = height;

        log::info!("Vulkan renderer initialized!");

        Ok(())
    }

    /// Main render loop
    pub fn render(&mut self) -> Result<()> {
        let context = self.context.as_ref().ok_or(RenderError::NotInitialized)?;
        let swapchain = self.swapchain.as_ref().ok_or(RenderError::NotInitialized)?;
        let pipeline = self.pipeline.as_ref().ok_or(RenderError::NotInitialized)?;
        let commands = self.commands.as_ref().ok_or(RenderError::NotInitialized)?;

        // Wait for previous frame
        commands.wait_for_fence(&context.device)?;

        // Acquire swapchain image
        let (image_index, suboptimal) =
            match swapchain.acquire_next_image(commands.current_sync().image_available) {
                Ok((idx, sub)) => (idx, sub),
                Err(RenderError::SwapchainOutOfDate) => {
                    self.needs_resize = true;
                    return Ok(());
                }
                Err(e) => return Err(e),
            };

        if suboptimal {
            self.needs_resize = true;
        }

        commands.reset_fence(&context.device)?;

        // Record command buffer
        let cmd = commands.begin_recording(&context.device)?;

        unsafe {
            // Begin render pass
            let clear_values = [vk::ClearValue {
                color: vk::ClearColorValue {
                    float32: [0.1, 0.1, 0.15, 1.0], // Dark blue-gray background
                },
            }];

            let render_pass_info = vk::RenderPassBeginInfo::default()
                .render_pass(pipeline.render_pass)
                .framebuffer(pipeline.framebuffers[image_index as usize])
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D::default(),
                    extent: swapchain.extent,
                })
                .clear_values(&clear_values);

            context
                .device
                .cmd_begin_render_pass(cmd, &render_pass_info, vk::SubpassContents::INLINE);

            // Bind pipeline
            context
                .device
                .cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline.pipeline);

            // Set dynamic viewport/scissor
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: swapchain.extent.width as f32,
                height: swapchain.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            context.device.cmd_set_viewport(cmd, 0, &[viewport]);

            let scissor = vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: swapchain.extent,
            };
            context.device.cmd_set_scissor(cmd, 0, &[scissor]);

            // TODO: Bind vertex/index buffers and draw geometry
            // For now, just clear the screen

            context.device.cmd_end_render_pass(cmd);
        }

        // Submit
        commands.end_and_submit(&context.device, context.graphics_queue)?;

        // Present
        let need_recreate = swapchain.present(
            context.present_queue,
            image_index,
            commands.current_sync().render_finished,
        )?;

        if need_recreate {
            self.needs_resize = true;
        }

        // Advance frame
        if let Some(ref mut cmds) = self.commands {
            cmds.next_frame();
        }

        Ok(())
    }

    /// Handle resize
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        if width == 0 || height == 0 {
            return Ok(()); // Minimized
        }

        self.width = width;
        self.height = height;
        self.needs_resize = true;

        Ok(())
    }

    /// Actually perform the resize
    fn do_resize(&mut self) -> Result<()> {
        let context = self.context.as_ref().ok_or(RenderError::NotInitialized)?;

        unsafe {
            context.device.device_wait_idle()?;
        }

        // Recreate swapchain
        if let Some(ref mut swapchain) = self.swapchain {
            swapchain.recreate(context, self.width, self.height)?;
        }

        // Recreate framebuffers
        if let (Some(ref swapchain), Some(ref mut pipeline)) = (&self.swapchain, &mut self.pipeline)
        {
            pipeline.recreate_framebuffers(&context.device, swapchain)?;
        }

        self.needs_resize = false;

        log::info!("Resized to {}x{}", self.width, self.height);

        Ok(())
    }

    /// Check if resize is needed and perform it
    pub fn handle_resize_if_needed(&mut self) -> Result<()> {
        if self.needs_resize {
            self.do_resize()?;
        }
        Ok(())
    }
}

impl Default for VulkanRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VulkanRenderer {
    fn drop(&mut self) {
        if let Some(ref context) = self.context {
            unsafe {
                context.device.device_wait_idle().ok();
            }

            if let Some(ref commands) = self.commands {
                commands.destroy(&context.device);
            }

            if let Some(ref pipeline) = self.pipeline {
                pipeline.destroy(&context.device);
            }

            if let Some(ref mut swapchain) = self.swapchain {
                swapchain.destroy(&context.device);
            }
        }
        // Context drops itself
    }
}
