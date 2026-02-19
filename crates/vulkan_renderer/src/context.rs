//! Vulkan Context - Instance, Device, Queues
//!
//! This is the core of the renderer - sets up Vulkan like Tiny Glade does.

use ash::{vk, Entry, Instance, Device};
use ash::ext::debug_utils;
use raw_window_handle::HasWindowHandle;
use std::ffi::{CStr, CString};
use crate::{Result, RenderError};

/// Vulkan context - owns instance, device, queues
pub struct VulkanContext {
    pub entry: Entry,
    pub instance: Instance,
    pub debug_utils: Option<debug_utils::Instance>,
    pub debug_messenger: Option<vk::DebugUtilsMessengerEXT>,
    pub surface_loader: ash::khr::surface::Instance,
    pub surface: vk::SurfaceKHR,
    pub physical_device: vk::PhysicalDevice,
    pub device: Device,
    pub graphics_queue: vk::Queue,
    pub present_queue: vk::Queue,
    pub graphics_family: u32,
    pub present_family: u32,
}

impl VulkanContext {
    /// Create Vulkan context from window handle
    pub fn new(window: &impl HasWindowHandle) -> Result<Self> {
        unsafe { Self::new_unsafe(window) }
    }
    
    unsafe fn new_unsafe(window: &impl HasWindowHandle) -> Result<Self> {
        // Load Vulkan
        let entry = Entry::load().map_err(|_| RenderError::ShaderCompilation("Failed to load Vulkan".into()))?;
        
        // Required extensions
        let mut instance_extensions = vec![
            ash::khr::surface::NAME.as_ptr(),
        ];
        
        // Platform-specific surface extension
        #[cfg(target_os = "windows")]
        instance_extensions.push(ash::khr::win32_surface::NAME.as_ptr());
        
        #[cfg(target_os = "linux")]
        {
            instance_extensions.push(ash::khr::xlib_surface::NAME.as_ptr());
            instance_extensions.push(ash::khr::wayland_surface::NAME.as_ptr());
        }
        
        // Validation layers (debug only)
        let mut layers = vec![];
        #[cfg(debug_assertions)]
        {
            instance_extensions.push(debug_utils::NAME.as_ptr());
            let validation_layer = CString::new("VK_LAYER_KHRONOS_validation").unwrap();
            if Self::check_validation_layer_support(&entry, &validation_layer) {
                layers.push(validation_layer.as_ptr());
            }
        }
        
        // Application info
        let app_name = CString::new("Tiny Glade Style Renderer").unwrap();
        let engine_name = CString::new("Custom Vulkan").unwrap();
        
        let app_info = vk::ApplicationInfo::default()
            .application_name(&app_name)
            .application_version(vk::make_api_version(0, 1, 0, 0))
            .engine_name(&engine_name)
            .engine_version(vk::make_api_version(0, 1, 0, 0))
            .api_version(vk::API_VERSION_1_2);  // Vulkan 1.2 for GPU-driven features
        
        let create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&instance_extensions)
            .enabled_layer_names(&layers);
        
        let instance = entry.create_instance(&create_info, None)?;
        
        // Debug messenger
        let (debug_utils_loader, debug_messenger) = Self::setup_debug_messenger(&entry, &instance);
        
        // Create surface
        let surface_loader = ash::khr::surface::Instance::new(&entry, &instance);
        let surface = Self::create_surface(&entry, &instance, window)?;
        
        // Pick physical device
        let physical_device = Self::pick_physical_device(&instance, &surface_loader, surface)?;
        
        // Find queue families
        let (graphics_family, present_family) = Self::find_queue_families(
            &instance, 
            physical_device, 
            &surface_loader, 
            surface
        )?;
        
        // Create logical device
        let device = Self::create_device(&instance, physical_device, graphics_family, present_family)?;
        
        // Get queues
        let graphics_queue = device.get_device_queue(graphics_family, 0);
        let present_queue = device.get_device_queue(present_family, 0);
        
        log::info!("Vulkan context created successfully!");
        log::info!("  GPU: {:?}", Self::get_device_name(&instance, physical_device));
        
        Ok(Self {
            entry,
            instance,
            debug_utils: debug_utils_loader,
            debug_messenger,
            surface_loader,
            surface,
            physical_device,
            device,
            graphics_queue,
            present_queue,
            graphics_family,
            present_family,
        })
    }
    
    fn check_validation_layer_support(entry: &Entry, layer_name: &CString) -> bool {
        let layers = unsafe { entry.enumerate_instance_layer_properties() }.unwrap_or_default();
        layers.iter().any(|l| {
            let name = unsafe { CStr::from_ptr(l.layer_name.as_ptr()) };
            name == layer_name.as_c_str()
        })
    }
    
    #[cfg(debug_assertions)]
    unsafe fn setup_debug_messenger(
        entry: &Entry, 
        instance: &Instance
    ) -> (Option<debug_utils::Instance>, Option<vk::DebugUtilsMessengerEXT>) {
        let debug_utils = debug_utils::Instance::new(entry, instance);
        
        let create_info = vk::DebugUtilsMessengerCreateInfoEXT::default()
            .message_severity(
                vk::DebugUtilsMessageSeverityFlagsEXT::ERROR |
                vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
            )
            .message_type(
                vk::DebugUtilsMessageTypeFlagsEXT::GENERAL |
                vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION |
                vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE
            )
            .pfn_user_callback(Some(vulkan_debug_callback));
        
        let messenger = debug_utils.create_debug_utils_messenger(&create_info, None).ok();
        
        (Some(debug_utils), messenger)
    }
    
    #[cfg(not(debug_assertions))]
    unsafe fn setup_debug_messenger(
        _entry: &Entry,
        _instance: &Instance
    ) -> (Option<debug_utils::Instance>, Option<vk::DebugUtilsMessengerEXT>) {
        (None, None)
    }
    
    #[cfg(target_os = "windows")]
    unsafe fn create_surface(
        entry: &Entry,
        instance: &Instance,
        window: &impl HasWindowHandle,
    ) -> Result<vk::SurfaceKHR> {
        use raw_window_handle::RawWindowHandle;
        
        let handle = window.window_handle().map_err(|_| RenderError::WindowHandle)?;
        
        match handle.as_raw() {
            RawWindowHandle::Win32(h) => {
                let loader = ash::khr::win32_surface::Instance::new(entry, instance);
                let create_info = vk::Win32SurfaceCreateInfoKHR::default()
                    .hinstance(h.hinstance.map(|h| h.get()).unwrap_or(0) as vk::HINSTANCE)
                    .hwnd(h.hwnd.get() as _);
                loader.create_win32_surface(&create_info, None)
                    .map_err(|_| RenderError::SurfaceCreation)
            }
            _ => Err(RenderError::SurfaceCreation)
        }
    }
    
    #[cfg(target_os = "linux")]
    unsafe fn create_surface(
        entry: &Entry,
        instance: &Instance,
        window: &impl HasWindowHandle,
    ) -> Result<vk::SurfaceKHR> {
        use raw_window_handle::RawWindowHandle;
        
        let handle = window.window_handle().map_err(|_| RenderError::WindowHandle)?;
        
        match handle.as_raw() {
            RawWindowHandle::Xlib(h) => {
                let loader = ash::khr::xlib_surface::Instance::new(entry, instance);
                let create_info = vk::XlibSurfaceCreateInfoKHR::default()
                    .dpy(h.display.map(|d| d.as_ptr()).unwrap_or(std::ptr::null_mut()) as _)
                    .window(h.window);
                loader.create_xlib_surface(&create_info, None)
                    .map_err(|_| RenderError::SurfaceCreation)
            }
            RawWindowHandle::Wayland(h) => {
                let loader = ash::khr::wayland_surface::Instance::new(entry, instance);
                let create_info = vk::WaylandSurfaceCreateInfoKHR::default()
                    .display(h.display.as_ptr() as _)
                    .surface(h.surface.as_ptr() as _);
                loader.create_wayland_surface(&create_info, None)
                    .map_err(|_| RenderError::SurfaceCreation)
            }
            _ => Err(RenderError::SurfaceCreation)
        }
    }
    
    unsafe fn pick_physical_device(
        instance: &Instance,
        surface_loader: &ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
    ) -> Result<vk::PhysicalDevice> {
        let devices = instance.enumerate_physical_devices()?;
        
        // Prefer discrete GPU
        for device in &devices {
            let props = instance.get_physical_device_properties(*device);
            if props.device_type == vk::PhysicalDeviceType::DISCRETE_GPU {
                if Self::is_device_suitable(instance, *device, surface_loader, surface) {
                    return Ok(*device);
                }
            }
        }
        
        // Fall back to any suitable device
        for device in &devices {
            if Self::is_device_suitable(instance, *device, surface_loader, surface) {
                return Ok(*device);
            }
        }
        
        Err(RenderError::NoSuitableGpu)
    }
    
    unsafe fn is_device_suitable(
        instance: &Instance,
        device: vk::PhysicalDevice,
        surface_loader: &ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
    ) -> bool {
        // Check for swapchain support
        let extensions = instance.enumerate_device_extension_properties(device).unwrap_or_default();
        let has_swapchain = extensions.iter().any(|e| {
            let name = CStr::from_ptr(e.extension_name.as_ptr());
            name == ash::khr::swapchain::NAME
        });
        
        if !has_swapchain { return false; }
        
        // Check for queue families
        Self::find_queue_families(instance, device, surface_loader, surface).is_ok()
    }
    
    unsafe fn find_queue_families(
        instance: &Instance,
        device: vk::PhysicalDevice,
        surface_loader: &ash::khr::surface::Instance,
        surface: vk::SurfaceKHR,
    ) -> Result<(u32, u32)> {
        let queue_families = instance.get_physical_device_queue_family_properties(device);
        
        let mut graphics_family = None;
        let mut present_family = None;
        
        for (i, family) in queue_families.iter().enumerate() {
            let i = i as u32;
            
            if family.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                graphics_family = Some(i);
            }
            
            let present_support = surface_loader
                .get_physical_device_surface_support(device, i, surface)
                .unwrap_or(false);
            
            if present_support {
                present_family = Some(i);
            }
            
            if graphics_family.is_some() && present_family.is_some() {
                break;
            }
        }
        
        match (graphics_family, present_family) {
            (Some(g), Some(p)) => Ok((g, p)),
            _ => Err(RenderError::NoSuitableQueueFamily),
        }
    }
    
    unsafe fn create_device(
        instance: &Instance,
        physical_device: vk::PhysicalDevice,
        graphics_family: u32,
        present_family: u32,
    ) -> Result<Device> {
        let queue_priorities = [1.0_f32];
        
        let mut queue_create_infos = vec![
            vk::DeviceQueueCreateInfo::default()
                .queue_family_index(graphics_family)
                .queue_priorities(&queue_priorities),
        ];
        
        if present_family != graphics_family {
            queue_create_infos.push(
                vk::DeviceQueueCreateInfo::default()
                    .queue_family_index(present_family)
                    .queue_priorities(&queue_priorities)
            );
        }
        
        let device_extensions = [ash::khr::swapchain::NAME.as_ptr()];
        
        // Enable Vulkan 1.2 features for GPU-driven rendering
        let mut vk12_features = vk::PhysicalDeviceVulkan12Features::default()
            .draw_indirect_count(true)           // GPU-driven draw calls
            .descriptor_indexing(true)           // Bindless resources
            .shader_sampled_image_array_non_uniform_indexing(true)
            .runtime_descriptor_array(true);
        
        let features = vk::PhysicalDeviceFeatures::default()
            .multi_draw_indirect(true)           // For batched draws
            .sampler_anisotropy(true);
        
        let create_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_create_infos)
            .enabled_extension_names(&device_extensions)
            .enabled_features(&features)
            .push_next(&mut vk12_features);
        
        instance.create_device(physical_device, &create_info, None)
            .map_err(RenderError::from)
    }
    
    unsafe fn get_device_name(instance: &Instance, device: vk::PhysicalDevice) -> String {
        let props = instance.get_physical_device_properties(device);
        CStr::from_ptr(props.device_name.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_device(None);
            
            if let (Some(debug_utils), Some(messenger)) = (&self.debug_utils, self.debug_messenger) {
                debug_utils.destroy_debug_utils_messenger(messenger, None);
            }
            
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

/// Debug callback for validation layers
unsafe extern "system" fn vulkan_debug_callback(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _type: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT,
    _user_data: *mut std::ffi::c_void,
) -> vk::Bool32 {
    let message = CStr::from_ptr((*data).p_message).to_string_lossy();
    
    match severity {
        vk::DebugUtilsMessageSeverityFlagsEXT::ERROR => log::error!("[Vulkan] {}", message),
        vk::DebugUtilsMessageSeverityFlagsEXT::WARNING => log::warn!("[Vulkan] {}", message),
        _ => log::debug!("[Vulkan] {}", message),
    }
    
    vk::FALSE
}
