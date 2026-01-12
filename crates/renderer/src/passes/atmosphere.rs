//! Atmospheric Effects
//! 
//! Adds depth and atmosphere to the scene:
//! - Distance fog with color gradient
//! - Height-based fog (valleys hazier)
//! - Procedural sky gradient
//! - Sun disk and halo

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use crate::settings::AtmosphereSettings;

/// Atmosphere render pass plugin
pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AtmosphereSettings>();
    }
}

/// Atmosphere uniform buffer data
#[derive(Clone, Copy, ShaderType)]
pub struct AtmosphereUniforms {
    // Fog
    /// Fog color at max density
    pub fog_color: Vec3,
    /// Fog start distance
    pub fog_start: f32,
    /// Fog end distance
    pub fog_end: f32,
    /// Fog density exponent
    pub fog_density: f32,
    /// Enable distance fog
    pub fog_enabled: u32,
    
    // Height fog
    /// Height fog base level
    pub height_fog_base: f32,
    /// Height fog falloff
    pub height_fog_falloff: f32,
    /// Enable height fog
    pub height_fog_enabled: u32,
    
    // Sky
    /// Sky zenith (top) color
    pub sky_zenith: Vec3,
    pub _pad1: f32,
    /// Sky horizon color
    pub sky_horizon: Vec3,
    pub _pad2: f32,
    /// Ground color (below horizon)
    pub ground_color: Vec3,
    pub _pad3: f32,
    
    // Sun
    /// Sun direction (normalized)
    pub sun_dir: Vec3,
    /// Sun disk angular size
    pub sun_size: f32,
    /// Sun color
    pub sun_color: Vec3,
    /// Sun halo intensity
    pub sun_halo: f32,
    
    // Camera
    /// Camera position
    pub camera_pos: Vec3,
    pub _pad4: f32,
    /// Inverse view-projection for ray reconstruction
    pub inv_view_proj: Mat4,
}

impl Default for AtmosphereUniforms {
    fn default() -> Self {
        Self {
            fog_color: Vec3::new(0.8, 0.85, 0.95),
            fog_start: 20.0,
            fog_end: 100.0,
            fog_density: 1.5,
            fog_enabled: 1,
            
            height_fog_base: 0.0,
            height_fog_falloff: 0.1,
            height_fog_enabled: 1,
            
            sky_zenith: Vec3::new(0.4, 0.6, 0.9),
            _pad1: 0.0,
            sky_horizon: Vec3::new(0.8, 0.85, 0.95),
            _pad2: 0.0,
            ground_color: Vec3::new(0.3, 0.35, 0.3),
            _pad3: 0.0,
            
            sun_dir: Vec3::new(0.5, 0.7, 0.3).normalize(),
            sun_size: 0.05,
            sun_color: Vec3::new(1.0, 0.95, 0.8),
            sun_halo: 0.3,
            
            camera_pos: Vec3::ZERO,
            _pad4: 0.0,
            inv_view_proj: Mat4::IDENTITY,
        }
    }
}

impl AtmosphereUniforms {
    pub fn from_settings(
        settings: &AtmosphereSettings,
        camera_pos: Vec3,
        sun_dir: Vec3,
        inv_view_proj: Mat4,
    ) -> Self {
        Self {
            fog_color: settings.fog_color.to_linear().to_vec3(),
            fog_start: settings.fog_start,
            fog_end: settings.fog_end,
            fog_density: settings.fog_density,
            fog_enabled: if settings.fog_enabled { 1 } else { 0 },
            
            height_fog_base: settings.height_fog_base,
            height_fog_falloff: settings.height_fog_falloff,
            height_fog_enabled: if settings.height_fog_enabled { 1 } else { 0 },
            
            sky_zenith: settings.sky_zenith.to_linear().to_vec3(),
            sky_horizon: settings.sky_horizon.to_linear().to_vec3(),
            ground_color: settings.ground_color.to_linear().to_vec3(),
            
            sun_dir: sun_dir.normalize(),
            sun_size: settings.sun_size,
            sun_color: settings.sun_color.to_linear().to_vec3(),
            sun_halo: settings.sun_halo,
            
            camera_pos,
            inv_view_proj,
            ..Default::default()
        }
    }
}

/// Calculate sky color for a given view direction
pub fn sample_sky(dir: Vec3, settings: &AtmosphereSettings, sun_dir: Vec3) -> Vec3 {
    // Horizon blend based on view direction Y
    let horizon_blend = (dir.y * 2.0 + 1.0).clamp(0.0, 1.0);
    
    let sky_color = if dir.y >= 0.0 {
        // Above horizon: blend zenith to horizon
        let zenith = settings.sky_zenith.to_linear().to_vec3();
        let horizon = settings.sky_horizon.to_linear().to_vec3();
        zenith.lerp(horizon, 1.0 - horizon_blend)
    } else {
        // Below horizon: blend horizon to ground
        let horizon = settings.sky_horizon.to_linear().to_vec3();
        let ground = settings.ground_color.to_linear().to_vec3();
        horizon.lerp(ground, (-dir.y).clamp(0.0, 1.0))
    };
    
    // Sun contribution
    let sun_dot = dir.dot(sun_dir).max(0.0);
    let sun_disk = if sun_dot > (1.0 - settings.sun_size) {
        let edge = ((sun_dot - (1.0 - settings.sun_size)) / settings.sun_size).clamp(0.0, 1.0);
        settings.sun_color.to_linear().to_vec3() * edge.powf(0.5)
    } else {
        Vec3::ZERO
    };
    
    // Sun halo
    let sun_halo = settings.sun_color.to_linear().to_vec3() 
        * sun_dot.powf(8.0) 
        * settings.sun_halo;
    
    sky_color + sun_disk + sun_halo
}

/// Calculate fog factor for a given distance and height
pub fn calculate_fog(distance: f32, height: f32, settings: &AtmosphereSettings) -> f32 {
    let mut fog = 0.0;
    
    // Distance fog
    if settings.fog_enabled {
        let dist_factor = ((distance - settings.fog_start) / (settings.fog_end - settings.fog_start))
            .clamp(0.0, 1.0);
        fog = dist_factor.powf(settings.fog_density);
    }
    
    // Height fog
    if settings.height_fog_enabled {
        let height_factor = (-(height - settings.height_fog_base) * settings.height_fog_falloff).exp();
        fog = fog.max(height_factor * 0.5); // Height fog adds, doesn't replace
    }
    
    fog.clamp(0.0, 1.0)
}
