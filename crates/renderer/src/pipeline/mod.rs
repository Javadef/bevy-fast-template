//! Render pipeline orchestration
//! 
//! Manages the custom render graph and pass ordering.

use bevy::prelude::*;
use bevy::render::{
    RenderApp,
    extract_resource::{ExtractResource, ExtractResourcePlugin},
};

pub mod graph;

pub use graph::*;

/// Plugin that sets up the custom render pipeline
pub struct RenderPipelinePlugin;

impl Plugin for RenderPipelinePlugin {
    fn build(&self, app: &mut App) {
        // Extract render settings to render world
        app.add_plugins(ExtractResourcePlugin::<ExtractedRenderSettings>::default());
        
        // Get render app and configure graph
        let Some(_render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        
        // Register our custom render labels
        // The actual nodes are added by each pass plugin
    }
}

/// Render settings extracted to the render world
#[derive(Resource, Clone, ExtractResource)]
pub struct ExtractedRenderSettings {
    pub ssao_enabled: bool,
    pub soft_shadows_enabled: bool,
    pub outline_enabled: bool,
    pub post_process_enabled: bool,
    pub atmosphere_enabled: bool,
}

impl Default for ExtractedRenderSettings {
    fn default() -> Self {
        Self {
            ssao_enabled: true,
            soft_shadows_enabled: true,
            outline_enabled: true,
            post_process_enabled: true,
            atmosphere_enabled: true,
        }
    }
}

// Sync main world settings to extracted settings
impl From<&crate::RenderSettings> for ExtractedRenderSettings {
    fn from(settings: &crate::RenderSettings) -> Self {
        Self {
            ssao_enabled: settings.ssao.enabled,
            soft_shadows_enabled: settings.shadows.soft_shadows,
            outline_enabled: settings.outline.enabled,
            post_process_enabled: settings.post_process.enabled,
            atmosphere_enabled: settings.atmosphere.enabled,
        }
    }
}
