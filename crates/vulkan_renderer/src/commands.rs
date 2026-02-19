//! Command buffers and synchronization

use ash::vk;
use crate::{VulkanContext, Result};

/// Frame synchronization objects
pub struct FrameSync {
    pub image_available: vk::Semaphore,
    pub render_finished: vk::Semaphore,
    pub in_flight: vk::Fence,
}

/// Command pool and buffers
pub struct CommandSystem {
    pub pool: vk::CommandPool,
    pub buffers: Vec<vk::CommandBuffer>,
    pub frame_sync: Vec<FrameSync>,
    pub current_frame: usize,
}

impl CommandSystem {
    const MAX_FRAMES_IN_FLIGHT: usize = 2;
    
    pub fn new(context: &VulkanContext, buffer_count: usize) -> Result<Self> {
        unsafe {
            // Create command pool
            let pool_info = vk::CommandPoolCreateInfo::default()
                .queue_family_index(context.graphics_family)
                .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
            
            let pool = context.device.create_command_pool(&pool_info, None)?;
            
            // Allocate command buffers
            let alloc_info = vk::CommandBufferAllocateInfo::default()
                .command_pool(pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(buffer_count as u32);
            
            let buffers = context.device.allocate_command_buffers(&alloc_info)?;
            
            // Create sync objects
            let mut frame_sync = Vec::with_capacity(Self::MAX_FRAMES_IN_FLIGHT);
            
            for _ in 0..Self::MAX_FRAMES_IN_FLIGHT {
                let semaphore_info = vk::SemaphoreCreateInfo::default();
                let fence_info = vk::FenceCreateInfo::default()
                    .flags(vk::FenceCreateFlags::SIGNALED);
                
                frame_sync.push(FrameSync {
                    image_available: context.device.create_semaphore(&semaphore_info, None)?,
                    render_finished: context.device.create_semaphore(&semaphore_info, None)?,
                    in_flight: context.device.create_fence(&fence_info, None)?,
                });
            }
            
            Ok(Self {
                pool,
                buffers,
                frame_sync,
                current_frame: 0,
            })
        }
    }
    
    /// Get current frame's sync objects
    pub fn current_sync(&self) -> &FrameSync {
        &self.frame_sync[self.current_frame]
    }
    
    /// Get current command buffer
    pub fn current_buffer(&self) -> vk::CommandBuffer {
        self.buffers[self.current_frame]
    }
    
    /// Advance to next frame
    pub fn next_frame(&mut self) {
        self.current_frame = (self.current_frame + 1) % Self::MAX_FRAMES_IN_FLIGHT;
    }
    
    /// Wait for current frame's fence
    pub fn wait_for_fence(&self, device: &ash::Device) -> Result<()> {
        unsafe {
            let fences = [self.current_sync().in_flight];
            device.wait_for_fences(&fences, true, u64::MAX)?;
            Ok(())
        }
    }
    
    /// Reset current frame's fence
    pub fn reset_fence(&self, device: &ash::Device) -> Result<()> {
        unsafe {
            let fences = [self.current_sync().in_flight];
            device.reset_fences(&fences)?;
            Ok(())
        }
    }
    
    /// Begin command buffer recording
    pub fn begin_recording(&self, device: &ash::Device) -> Result<vk::CommandBuffer> {
        let cmd = self.current_buffer();
        
        unsafe {
            device.reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())?;
            
            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            
            device.begin_command_buffer(cmd, &begin_info)?;
        }
        
        Ok(cmd)
    }
    
    /// End recording and submit
    pub fn end_and_submit(
        &self,
        device: &ash::Device,
        queue: vk::Queue,
    ) -> Result<()> {
        let cmd = self.current_buffer();
        let sync = self.current_sync();
        
        unsafe {
            device.end_command_buffer(cmd)?;
            
            let wait_semaphores = [sync.image_available];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let command_buffers = [cmd];
            let signal_semaphores = [sync.render_finished];
            
            let submit_info = vk::SubmitInfo::default()
                .wait_semaphores(&wait_semaphores)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&command_buffers)
                .signal_semaphores(&signal_semaphores);
            
            let submits = [submit_info];
            
            device.queue_submit(queue, &submits, sync.in_flight)?;
        }
        
        Ok(())
    }
    
    /// Single-time command buffer for transfers
    pub fn begin_single_time(&self, device: &ash::Device) -> Result<vk::CommandBuffer> {
        unsafe {
            let alloc_info = vk::CommandBufferAllocateInfo::default()
                .command_pool(self.pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1);
            
            let cmd = device.allocate_command_buffers(&alloc_info)?[0];
            
            let begin_info = vk::CommandBufferBeginInfo::default()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            
            device.begin_command_buffer(cmd, &begin_info)?;
            
            Ok(cmd)
        }
    }
    
    /// End single-time command and submit
    pub fn end_single_time(
        &self,
        device: &ash::Device,
        queue: vk::Queue,
        cmd: vk::CommandBuffer,
    ) -> Result<()> {
        unsafe {
            device.end_command_buffer(cmd)?;
            
            let command_buffers = [cmd];
            let submit_info = vk::SubmitInfo::default()
                .command_buffers(&command_buffers);
            
            let submits = [submit_info];
            
            device.queue_submit(queue, &submits, vk::Fence::null())?;
            device.queue_wait_idle(queue)?;
            device.free_command_buffers(self.pool, &command_buffers);
            
            Ok(())
        }
    }
    
    pub fn destroy(&self, device: &ash::Device) {
        unsafe {
            for sync in &self.frame_sync {
                device.destroy_semaphore(sync.image_available, None);
                device.destroy_semaphore(sync.render_finished, None);
                device.destroy_fence(sync.in_flight, None);
            }
            device.destroy_command_pool(self.pool, None);
        }
    }
}
