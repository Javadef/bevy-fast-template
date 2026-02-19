//! Graphics Pipeline - render passes, pipelines, framebuffers

use ash::vk;
use crate::{VulkanContext, Swapchain, ShaderCompiler, Result, RenderError};

/// Graphics pipeline and render pass
pub struct GraphicsPipeline {
    pub render_pass: vk::RenderPass,
    pub pipeline_layout: vk::PipelineLayout,
    pub pipeline: vk::Pipeline,
    pub framebuffers: Vec<vk::Framebuffer>,
    pub descriptor_set_layout: vk::DescriptorSetLayout,
}

impl GraphicsPipeline {
    /// Create basic cel-shading pipeline
    pub fn new(
        context: &VulkanContext,
        swapchain: &Swapchain,
        compiler: &ShaderCompiler,
    ) -> Result<Self> {
        unsafe {
            // Create render pass
            let render_pass = Self::create_render_pass(&context.device, swapchain.format)?;
            
            // Create descriptor set layout
            let descriptor_set_layout = Self::create_descriptor_set_layout(&context.device)?;
            
            // Create pipeline layout
            let pipeline_layout = Self::create_pipeline_layout(&context.device, descriptor_set_layout)?;
            
            // Create graphics pipeline
            let pipeline = Self::create_pipeline(
                &context.device,
                compiler,
                render_pass,
                pipeline_layout,
                swapchain.extent,
            )?;
            
            // Create framebuffers
            let framebuffers = Self::create_framebuffers(
                &context.device,
                render_pass,
                swapchain,
            )?;
            
            Ok(Self {
                render_pass,
                pipeline_layout,
                pipeline,
                framebuffers,
                descriptor_set_layout,
            })
        }
    }
    
    unsafe fn create_render_pass(
        device: &ash::Device,
        format: vk::Format,
    ) -> Result<vk::RenderPass> {
        let color_attachment = vk::AttachmentDescription::default()
            .format(format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR);
        
        let color_ref = vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL);
        
        let color_refs = [color_ref];
        
        let subpass = vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&color_refs);
        
        let dependency = vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE);
        
        let attachments = [color_attachment];
        let subpasses = [subpass];
        let dependencies = [dependency];
        
        let create_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpasses)
            .dependencies(&dependencies);
        
        device.create_render_pass(&create_info, None)
            .map_err(RenderError::from)
    }
    
    unsafe fn create_descriptor_set_layout(device: &ash::Device) -> Result<vk::DescriptorSetLayout> {
        // Uniform buffer binding for transforms
        let ubo_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT);
        
        // Material uniform buffer
        let material_binding = vk::DescriptorSetLayoutBinding::default()
            .binding(1)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT);
        
        let bindings = [ubo_binding, material_binding];
        
        let create_info = vk::DescriptorSetLayoutCreateInfo::default()
            .bindings(&bindings);
        
        device.create_descriptor_set_layout(&create_info, None)
            .map_err(RenderError::from)
    }
    
    unsafe fn create_pipeline_layout(
        device: &ash::Device,
        descriptor_set_layout: vk::DescriptorSetLayout,
    ) -> Result<vk::PipelineLayout> {
        let layouts = [descriptor_set_layout];
        
        let create_info = vk::PipelineLayoutCreateInfo::default()
            .set_layouts(&layouts);
        
        device.create_pipeline_layout(&create_info, None)
            .map_err(RenderError::from)
    }
    
    unsafe fn create_pipeline(
        device: &ash::Device,
        compiler: &ShaderCompiler,
        render_pass: vk::RenderPass,
        layout: vk::PipelineLayout,
        extent: vk::Extent2D,
    ) -> Result<vk::Pipeline> {
        use crate::shaders::stylized_shaders;
        
        // Compile shaders from WGSL
        let compiled = compiler.compile_wgsl(
            stylized_shaders::CEL_SHADER_WGSL,
            "cel_shader.wgsl",
        )?;
        
        let vert_spirv = compiled.vertex_spirv
            .ok_or_else(|| RenderError::ShaderCompilation("No vertex shader".into()))?;
        let frag_spirv = compiled.fragment_spirv
            .ok_or_else(|| RenderError::ShaderCompilation("No fragment shader".into()))?;
        
        let vert_module = ShaderCompiler::create_shader_module(device, &vert_spirv)?;
        let frag_module = ShaderCompiler::create_shader_module(device, &frag_spirv)?;
        
        let vert_entry = std::ffi::CString::new(
            compiled.vertex_entry.as_deref().unwrap_or("vs_main")
        ).unwrap();
        let frag_entry = std::ffi::CString::new(
            compiled.fragment_entry.as_deref().unwrap_or("fs_main")
        ).unwrap();
        
        let vert_stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert_module)
            .name(&vert_entry);
        
        let frag_stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag_module)
            .name(&frag_entry);
        
        let stages = [vert_stage, frag_stage];
        
        // Vertex input - position, normal, uv
        let binding = vk::VertexInputBindingDescription::default()
            .binding(0)
            .stride((3 + 3 + 2) * std::mem::size_of::<f32>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX);
        
        let position_attr = vk::VertexInputAttributeDescription::default()
            .binding(0)
            .location(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(0);
        
        let normal_attr = vk::VertexInputAttributeDescription::default()
            .binding(0)
            .location(1)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(12);
        
        let uv_attr = vk::VertexInputAttributeDescription::default()
            .binding(0)
            .location(2)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(24);
        
        let bindings = [binding];
        let attributes = [position_attr, normal_attr, uv_attr];
        
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
            .vertex_binding_descriptions(&bindings)
            .vertex_attribute_descriptions(&attributes);
        
        let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
            .topology(vk::PrimitiveTopology::TRIANGLE_LIST)
            .primitive_restart_enable(false);
        
        let viewport = vk::Viewport::default()
            .x(0.0)
            .y(0.0)
            .width(extent.width as f32)
            .height(extent.height as f32)
            .min_depth(0.0)
            .max_depth(1.0);
        
        let scissor = vk::Rect2D::default()
            .offset(vk::Offset2D::default())
            .extent(extent);
        
        let viewports = [viewport];
        let scissors = [scissor];
        
        let viewport_state = vk::PipelineViewportStateCreateInfo::default()
            .viewports(&viewports)
            .scissors(&scissors);
        
        let rasterizer = vk::PipelineRasterizationStateCreateInfo::default()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .line_width(1.0)
            .cull_mode(vk::CullModeFlags::BACK)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .depth_bias_enable(false);
        
        let multisampling = vk::PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        
        let color_blend_attachment = vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(false);
        
        let attachments = [color_blend_attachment];
        
        let color_blending = vk::PipelineColorBlendStateCreateInfo::default()
            .logic_op_enable(false)
            .attachments(&attachments);
        
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic_state = vk::PipelineDynamicStateCreateInfo::default()
            .dynamic_states(&dynamic_states);
        
        let create_info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&vertex_input)
            .input_assembly_state(&input_assembly)
            .viewport_state(&viewport_state)
            .rasterization_state(&rasterizer)
            .multisample_state(&multisampling)
            .color_blend_state(&color_blending)
            .dynamic_state(&dynamic_state)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0);
        
        let create_infos = [create_info];
        
        let pipeline = device
            .create_graphics_pipelines(vk::PipelineCache::null(), &create_infos, None)
            .map_err(|(_pipelines, e)| RenderError::Vulkan(e))?[0];
        
        // Cleanup shader modules
        device.destroy_shader_module(vert_module, None);
        device.destroy_shader_module(frag_module, None);
        
        Ok(pipeline)
    }
    
    unsafe fn create_framebuffers(
        device: &ash::Device,
        render_pass: vk::RenderPass,
        swapchain: &Swapchain,
    ) -> Result<Vec<vk::Framebuffer>> {
        swapchain.image_views
            .iter()
            .map(|&view| {
                let attachments = [view];
                
                let create_info = vk::FramebufferCreateInfo::default()
                    .render_pass(render_pass)
                    .attachments(&attachments)
                    .width(swapchain.extent.width)
                    .height(swapchain.extent.height)
                    .layers(1);
                
                device.create_framebuffer(&create_info, None)
                    .map_err(RenderError::from)
            })
            .collect()
    }
    
    /// Recreate framebuffers on resize
    pub fn recreate_framebuffers(
        &mut self,
        device: &ash::Device,
        swapchain: &Swapchain,
    ) -> Result<()> {
        unsafe {
            for fb in &self.framebuffers {
                device.destroy_framebuffer(*fb, None);
            }
            
            self.framebuffers = Self::create_framebuffers(device, self.render_pass, swapchain)?;
            
            Ok(())
        }
    }
    
    pub fn destroy(&self, device: &ash::Device) {
        unsafe {
            for fb in &self.framebuffers {
                device.destroy_framebuffer(*fb, None);
            }
            device.destroy_pipeline(self.pipeline, None);
            device.destroy_pipeline_layout(self.pipeline_layout, None);
            device.destroy_descriptor_set_layout(self.descriptor_set_layout, None);
            device.destroy_render_pass(self.render_pass, None);
        }
    }
}
