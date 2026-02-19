//! Memory allocation via gpu-allocator
//!
//! Uses the same pattern as Tiny Glade for efficient GPU memory management.

use ash::vk;
use gpu_allocator::{
    vulkan::{Allocator, AllocatorCreateDesc, Allocation, AllocationCreateDesc, AllocationScheme},
    MemoryLocation,
};
use std::sync::{Arc, Mutex};
use crate::{VulkanContext, Result, RenderError};

/// GPU memory allocator wrapper
pub struct GpuAllocator {
    allocator: Arc<Mutex<Allocator>>,
}

impl GpuAllocator {
    pub fn new(context: &VulkanContext) -> Result<Self> {
        let allocator = Allocator::new(&AllocatorCreateDesc {
            instance: context.instance.clone(),
            device: context.device.clone(),
            physical_device: context.physical_device,
            debug_settings: gpu_allocator::AllocatorDebugSettings {
                log_memory_information: cfg!(debug_assertions),
                log_leaks_on_shutdown: true,
                store_stack_traces: false,
                log_allocations: cfg!(debug_assertions),
                log_frees: cfg!(debug_assertions),
                log_stack_traces: false,
            },
            buffer_device_address: false,  // Enable if needed for ray tracing
            allocation_sizes: Default::default(),
        }).map_err(|e| RenderError::AllocationError(e.to_string()))?;
        
        Ok(Self {
            allocator: Arc::new(Mutex::new(allocator)),
        })
    }
    
    /// Allocate memory for a buffer
    pub fn allocate_buffer(
        &self,
        device: &ash::Device,
        size: vk::DeviceSize,
        usage: vk::BufferUsageFlags,
        location: MemoryLocation,
        name: &str,
    ) -> Result<AllocatedBuffer> {
        let buffer_info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        
        let buffer = unsafe { device.create_buffer(&buffer_info, None)? };
        let requirements = unsafe { device.get_buffer_memory_requirements(buffer) };
        
        let allocation = self.allocator
            .lock()
            .unwrap()
            .allocate(&AllocationCreateDesc {
                name,
                requirements,
                location,
                linear: true,
                allocation_scheme: AllocationScheme::GpuAllocatorManaged,
            })
            .map_err(|e| RenderError::AllocationError(e.to_string()))?;
        
        unsafe {
            device.bind_buffer_memory(buffer, allocation.memory(), allocation.offset())?;
        }
        
        Ok(AllocatedBuffer {
            buffer,
            allocation: Some(allocation),
            size,
        })
    }
    
    /// Allocate memory for an image
    pub fn allocate_image(
        &self,
        device: &ash::Device,
        create_info: &vk::ImageCreateInfo,
        location: MemoryLocation,
        name: &str,
    ) -> Result<AllocatedImage> {
        let image = unsafe { device.create_image(create_info, None)? };
        let requirements = unsafe { device.get_image_memory_requirements(image) };
        
        let allocation = self.allocator
            .lock()
            .unwrap()
            .allocate(&AllocationCreateDesc {
                name,
                requirements,
                location,
                linear: false,
                allocation_scheme: AllocationScheme::GpuAllocatorManaged,
            })
            .map_err(|e| RenderError::AllocationError(e.to_string()))?;
        
        unsafe {
            device.bind_image_memory(image, allocation.memory(), allocation.offset())?;
        }
        
        Ok(AllocatedImage {
            image,
            allocation: Some(allocation),
            format: create_info.format,
            extent: create_info.extent,
        })
    }
    
    /// Free buffer
    pub fn free_buffer(&self, device: &ash::Device, buffer: &mut AllocatedBuffer) {
        if let Some(allocation) = buffer.allocation.take() {
            self.allocator.lock().unwrap().free(allocation).ok();
        }
        unsafe { device.destroy_buffer(buffer.buffer, None); }
    }
    
    /// Free image
    pub fn free_image(&self, device: &ash::Device, image: &mut AllocatedImage) {
        if let Some(allocation) = image.allocation.take() {
            self.allocator.lock().unwrap().free(allocation).ok();
        }
        unsafe { device.destroy_image(image.image, None); }
    }
}

/// Allocated buffer with memory
pub struct AllocatedBuffer {
    pub buffer: vk::Buffer,
    pub allocation: Option<Allocation>,
    pub size: vk::DeviceSize,
}

impl AllocatedBuffer {
    /// Map buffer memory and write data
    pub fn write<T: Copy>(&self, data: &[T]) -> Result<()> {
        if let Some(ref allocation) = self.allocation {
            let ptr = allocation.mapped_ptr()
                .ok_or_else(|| RenderError::AllocationError("Buffer not mappable".into()))?;
            
            unsafe {
                let dst = ptr.as_ptr() as *mut T;
                std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
            }
        }
        Ok(())
    }
}

/// Allocated image with memory
pub struct AllocatedImage {
    pub image: vk::Image,
    pub allocation: Option<Allocation>,
    pub format: vk::Format,
    pub extent: vk::Extent3D,
}
