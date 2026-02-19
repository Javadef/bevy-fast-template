//! Swapchain management - like Tiny Glade's approach
//!
//! Handles presenting to the window, framebuffers, etc.

use ash::{vk, Device};
use ash::khr::swapchain;
use crate::{VulkanContext, Result, RenderError};

/// Swapchain and related resources
pub struct Swapchain {
    pub loader: swapchain::Device,
    pub handle: vk::SwapchainKHR,
    pub images: Vec<vk::Image>,
    pub image_views: Vec<vk::ImageView>,
    pub format: vk::Format,
    pub extent: vk::Extent2D,
}

impl Swapchain {
    /// Create swapchain from context
    pub fn new(context: &VulkanContext, width: u32, height: u32) -> Result<Self> {
        unsafe { Self::create_swapchain(context, width, height, None) }
    }
    
    /// Recreate swapchain (on resize)
    pub fn recreate(&mut self, context: &VulkanContext, width: u32, height: u32) -> Result<()> {
        unsafe {
            context.device.device_wait_idle()?;
            
            // Destroy old views
            for view in &self.image_views {
                context.device.destroy_image_view(*view, None);
            }
            
            let old_swapchain = self.handle;
            
            // Create new swapchain
            let new = Self::create_swapchain(context, width, height, Some(old_swapchain))?;
            
            // Destroy old swapchain
            self.loader.destroy_swapchain(old_swapchain, None);
            
            // Update self
            self.handle = new.handle;
            self.images = new.images;
            self.image_views = new.image_views;
            self.format = new.format;
            self.extent = new.extent;
            
            Ok(())
        }
    }
    
    unsafe fn create_swapchain(
        context: &VulkanContext,
        width: u32,
        height: u32,
        old_swapchain: Option<vk::SwapchainKHR>,
    ) -> Result<Self> {
        let loader = swapchain::Device::new(&context.instance, &context.device);
        
        // Query surface capabilities
        let caps = context.surface_loader
            .get_physical_device_surface_capabilities(context.physical_device, context.surface)?;
        
        let formats = context.surface_loader
            .get_physical_device_surface_formats(context.physical_device, context.surface)?;
        
        let present_modes = context.surface_loader
            .get_physical_device_surface_present_modes(context.physical_device, context.surface)?;
        
        // Choose format (prefer sRGB for stylized rendering)
        let format = formats
            .iter()
            .find(|f| {
                f.format == vk::Format::B8G8R8A8_SRGB &&
                f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
            })
            .unwrap_or(&formats[0]);
        
        // Choose present mode (prefer mailbox for low latency, fall back to FIFO)
        let present_mode = present_modes
            .iter()
            .find(|&&m| m == vk::PresentModeKHR::MAILBOX)
            .copied()
            .unwrap_or(vk::PresentModeKHR::FIFO);
        
        // Choose extent
        let extent = if caps.current_extent.width != u32::MAX {
            caps.current_extent
        } else {
            vk::Extent2D {
                width: width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                height: height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
            }
        };
        
        // Image count (triple buffering if possible)
        let image_count = (caps.min_image_count + 1).min(
            if caps.max_image_count > 0 { caps.max_image_count } else { 3 }
        );
        
        // Create swapchain
        let mut create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(context.surface)
            .min_image_count(image_count)
            .image_format(format.format)
            .image_color_space(format.color_space)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .pre_transform(caps.current_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(present_mode)
            .clipped(true);
        
        let queue_families = [context.graphics_family, context.present_family];
        
        if context.graphics_family != context.present_family {
            create_info = create_info
                .image_sharing_mode(vk::SharingMode::CONCURRENT)
                .queue_family_indices(&queue_families);
        } else {
            create_info = create_info
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE);
        }
        
        if let Some(old) = old_swapchain {
            create_info = create_info.old_swapchain(old);
        }
        
        let handle = loader.create_swapchain(&create_info, None)?;
        
        // Get swapchain images
        let images = loader.get_swapchain_images(handle)?;
        
        // Create image views
        let image_views = images
            .iter()
            .map(|&image| {
                let create_info = vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(format.format)
                    .components(vk::ComponentMapping::default())
                    .subresource_range(vk::ImageSubresourceRange {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        base_mip_level: 0,
                        level_count: 1,
                        base_array_layer: 0,
                        layer_count: 1,
                    });
                
                context.device.create_image_view(&create_info, None)
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        
        log::info!("Swapchain created: {}x{}, {} images, {:?}", 
            extent.width, extent.height, images.len(), format.format);
        
        Ok(Self {
            loader,
            handle,
            images,
            image_views,
            format: format.format,
            extent,
        })
    }
    
    /// Acquire next image (returns image index and whether swapchain needs recreation)
    pub fn acquire_next_image(&self, semaphore: vk::Semaphore) -> Result<(u32, bool)> {
        unsafe {
            match self.loader.acquire_next_image(
                self.handle,
                u64::MAX,
                semaphore,
                vk::Fence::null(),
            ) {
                Ok((index, false)) => Ok((index, false)),
                Ok((index, true)) => Ok((index, true)),  // Suboptimal
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Err(RenderError::SwapchainOutOfDate),
                Err(e) => Err(RenderError::Vulkan(e)),
            }
        }
    }
    
    /// Present image
    pub fn present(&self, queue: vk::Queue, image_index: u32, wait_semaphore: vk::Semaphore) -> Result<bool> {
        let swapchains = [self.handle];
        let indices = [image_index];
        let wait_semaphores = [wait_semaphore];
        
        let present_info = vk::PresentInfoKHR::default()
            .wait_semaphores(&wait_semaphores)
            .swapchains(&swapchains)
            .image_indices(&indices);
        
        unsafe {
            match self.loader.queue_present(queue, &present_info) {
                Ok(false) => Ok(false),
                Ok(true) => Ok(true),  // Suboptimal
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => Ok(true),  // Need recreate
                Err(e) => Err(RenderError::Vulkan(e)),
            }
        }
    }
    
    pub fn destroy(&mut self, device: &Device) {
        unsafe {
            for view in &self.image_views {
                device.destroy_image_view(*view, None);
            }
            self.loader.destroy_swapchain(self.handle, None);
        }
    }
}
