//! Shader Compilation via Naga
//!
//! Compiles WGSL/GLSL to SPIR-V at runtime using pure Rust (no native deps).
//! While Tiny Glade uses HLSL, we use WGSL which has similar capabilities.

use ash::vk;
use naga::{
    back::spv::{self, Options as SpvOptions, PipelineOptions},
    front::wgsl,
    valid::{Capabilities, ValidationFlags, Validator},
    ShaderStage,
};
use std::path::Path;
use crate::{Result, RenderError};

/// Shader compiler wrapper using Naga
pub struct ShaderCompiler {
    // Naga doesn't need persistent state
}

impl ShaderCompiler {
    pub fn new() -> Result<Self> {
        Ok(Self {})
    }
    
    /// Compile WGSL to SPIR-V
    pub fn compile_wgsl(&self, source: &str, filename: &str) -> Result<CompiledShader> {
        // Parse WGSL
        let module = wgsl::parse_str(source)
            .map_err(|e| RenderError::ShaderCompilation(format!("WGSL parse error in {}: {:?}", filename, e)))?;
        
        // Validate
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::all());
        let module_info = validator.validate(&module)
            .map_err(|e| RenderError::ShaderCompilation(format!("Validation error in {}: {:?}", filename, e)))?;
        
        // Convert to SPIR-V
        let options = SpvOptions {
            lang_version: (1, 5),
            flags: spv::WriterFlags::empty(),
            ..Default::default()
        };
        
        // Generate SPIR-V for vertex shader
        let vertex_spirv = if module.entry_points.iter().any(|ep| ep.stage == ShaderStage::Vertex) {
            let vs_options = PipelineOptions {
                shader_stage: ShaderStage::Vertex,
                entry_point: module.entry_points.iter()
                    .find(|ep| ep.stage == ShaderStage::Vertex)
                    .map(|ep| ep.name.clone())
                    .unwrap_or_else(|| "vs_main".to_string()),
            };
            
            Some(spv::write_vec(&module, &module_info, &options, Some(&vs_options))
                .map_err(|e| RenderError::ShaderCompilation(format!("SPIR-V generation error: {:?}", e)))?)
        } else {
            None
        };
        
        // Generate SPIR-V for fragment shader
        let fragment_spirv = if module.entry_points.iter().any(|ep| ep.stage == ShaderStage::Fragment) {
            let fs_options = PipelineOptions {
                shader_stage: ShaderStage::Fragment,
                entry_point: module.entry_points.iter()
                    .find(|ep| ep.stage == ShaderStage::Fragment)
                    .map(|ep| ep.name.clone())
                    .unwrap_or_else(|| "fs_main".to_string()),
            };
            
            Some(spv::write_vec(&module, &module_info, &options, Some(&fs_options))
                .map_err(|e| RenderError::ShaderCompilation(format!("SPIR-V generation error: {:?}", e)))?)
        } else {
            None
        };
        
        Ok(CompiledShader {
            vertex_spirv,
            fragment_spirv,
            vertex_entry: module.entry_points.iter()
                .find(|ep| ep.stage == ShaderStage::Vertex)
                .map(|ep| ep.name.clone()),
            fragment_entry: module.entry_points.iter()
                .find(|ep| ep.stage == ShaderStage::Fragment)
                .map(|ep| ep.name.clone()),
        })
    }
    
    /// Compile GLSL to SPIR-V
    pub fn compile_glsl(
        &self,
        source: &str,
        filename: &str,
        stage: ShaderStage,
    ) -> Result<Vec<u32>> {
        use naga::front::glsl;
        
        let mut parser = glsl::Frontend::default();
        let options = glsl::Options::from(stage);
        
        let module = parser.parse(&options, source)
            .map_err(|e| RenderError::ShaderCompilation(format!("GLSL parse error in {}: {:?}", filename, e)))?;
        
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::all());
        let module_info = validator.validate(&module)
            .map_err(|e| RenderError::ShaderCompilation(format!("Validation error: {:?}", e)))?;
        
        let options = SpvOptions {
            lang_version: (1, 5),
            ..Default::default()
        };
        
        let entry_point = module.entry_points.first()
            .map(|ep| ep.name.clone())
            .unwrap_or_else(|| "main".to_string());
        
        let pipeline_options = PipelineOptions {
            shader_stage: stage,
            entry_point,
        };
        
        spv::write_vec(&module, &module_info, &options, Some(&pipeline_options))
            .map_err(|e| RenderError::ShaderCompilation(format!("SPIR-V generation error: {:?}", e)))
    }
    
    /// Create shader module from SPIR-V
    pub fn create_shader_module(device: &ash::Device, spirv: &[u32]) -> Result<vk::ShaderModule> {
        let create_info = vk::ShaderModuleCreateInfo::default().code(spirv);
        
        unsafe {
            device.create_shader_module(&create_info, None)
                .map_err(RenderError::from)
        }
    }
    
    /// Load and compile WGSL from file
    pub fn compile_wgsl_file(&self, path: impl AsRef<Path>) -> Result<CompiledShader> {
        let source = std::fs::read_to_string(path.as_ref())
            .map_err(|e| RenderError::ShaderCompilation(format!("Failed to read shader: {}", e)))?;
        
        let filename = path.as_ref()
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("shader.wgsl");
        
        self.compile_wgsl(&source, filename)
    }
}

/// Compiled shader with vertex and fragment SPIR-V
pub struct CompiledShader {
    pub vertex_spirv: Option<Vec<u32>>,
    pub fragment_spirv: Option<Vec<u32>>,
    pub vertex_entry: Option<String>,
    pub fragment_entry: Option<String>,
}

/// Pre-defined stylized rendering shaders (WGSL)
pub mod stylized_shaders {
    /// Basic cel-shading shader (vertex + fragment in one file)
    pub const CEL_SHADER_WGSL: &str = r#"
// Uniforms
struct Uniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    camera_pos: vec3<f32>,
    time: f32,
}

struct Material {
    base_color: vec4<f32>,
    shadow_color: vec4<f32>,
    shadow_threshold: f32,
    shadow_smoothness: f32,
    rim_power: f32,
    rim_intensity: f32,
}

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var<uniform> material: Material;

// Vertex shader
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    
    let world_pos = uniforms.model * vec4<f32>(input.position, 1.0);
    output.world_pos = world_pos.xyz;
    output.position = uniforms.view_proj * world_pos;
    output.world_normal = normalize((uniforms.model * vec4<f32>(input.normal, 0.0)).xyz);
    output.uv = input.uv;
    
    return output;
}

// Fragment shader
const LIGHT_DIR: vec3<f32> = vec3<f32>(0.5, 1.0, 0.3);

fn cel_shade(ndotl: f32, threshold: f32, smoothness: f32) -> f32 {
    return smoothstep(threshold - smoothness, threshold + smoothness, ndotl);
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let N = normalize(input.world_normal);
    let V = normalize(uniforms.camera_pos - input.world_pos);
    let L = normalize(LIGHT_DIR);
    
    // Basic cel shading
    let NdotL = dot(N, L);
    let shadow = cel_shade(NdotL, material.shadow_threshold, material.shadow_smoothness);
    
    // Rim lighting
    let rim = pow(1.0 - saturate(dot(N, V)), material.rim_power);
    let rim_final = rim * material.rim_intensity * saturate(NdotL + 0.5);
    
    // Final color
    var lit_color = mix(material.shadow_color.rgb, material.base_color.rgb, shadow);
    lit_color = lit_color + rim_final * material.base_color.rgb;
    
    return vec4<f32>(lit_color, material.base_color.a);
}
"#;

    /// Outline post-process shader
    pub const OUTLINE_WGSL: &str = r#"
struct OutlineParams {
    texel_size: vec2<f32>,
    outline_thickness: f32,
    depth_threshold: f32,
    normal_threshold: f32,
    _padding: f32,
    outline_color: vec4<f32>,
}

@group(0) @binding(0) var color_texture: texture_2d<f32>;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var normal_texture: texture_2d<f32>;
@group(0) @binding(3) var tex_sampler: sampler;
@group(0) @binding(4) var<uniform> params: OutlineParams;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// Fullscreen triangle
@vertex
fn vs_main(@builtin(vertex_index) vertex_id: u32) -> VertexOutput {
    var output: VertexOutput;
    
    let x = f32((vertex_id << 1u) & 2u);
    let y = f32(vertex_id & 2u);
    output.uv = vec2<f32>(x, y);
    output.position = vec4<f32>(output.uv * 2.0 - 1.0, 0.0, 1.0);
    output.uv.y = 1.0 - output.uv.y;  // Flip Y for Vulkan
    
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(color_texture, tex_sampler, input.uv);
    
    // Sample depth neighbors
    let depth = textureSample(depth_texture, tex_sampler, input.uv).r;
    let depth_l = textureSample(depth_texture, tex_sampler, input.uv - vec2<f32>(params.texel_size.x, 0.0)).r;
    let depth_r = textureSample(depth_texture, tex_sampler, input.uv + vec2<f32>(params.texel_size.x, 0.0)).r;
    let depth_u = textureSample(depth_texture, tex_sampler, input.uv - vec2<f32>(0.0, params.texel_size.y)).r;
    let depth_d = textureSample(depth_texture, tex_sampler, input.uv + vec2<f32>(0.0, params.texel_size.y)).r;
    
    // Edge detection on depth
    let depth_diff = abs(depth_l - depth_r) + abs(depth_u - depth_d);
    let depth_edge = step(params.depth_threshold, depth_diff);
    
    // Sample normal neighbors
    let normal = textureSample(normal_texture, tex_sampler, input.uv).xyz * 2.0 - 1.0;
    let normal_l = textureSample(normal_texture, tex_sampler, input.uv - vec2<f32>(params.texel_size.x, 0.0)).xyz * 2.0 - 1.0;
    let normal_r = textureSample(normal_texture, tex_sampler, input.uv + vec2<f32>(params.texel_size.x, 0.0)).xyz * 2.0 - 1.0;
    let normal_u = textureSample(normal_texture, tex_sampler, input.uv - vec2<f32>(0.0, params.texel_size.y)).xyz * 2.0 - 1.0;
    let normal_d = textureSample(normal_texture, tex_sampler, input.uv + vec2<f32>(0.0, params.texel_size.y)).xyz * 2.0 - 1.0;
    
    // Edge detection on normals
    let normal_diff = length(normal - normal_l) + length(normal - normal_r) + 
                      length(normal - normal_u) + length(normal - normal_d);
    let normal_edge = step(params.normal_threshold, normal_diff);
    
    // Combine edges
    let edge = max(depth_edge, normal_edge);
    
    return mix(color, params.outline_color, edge);
}
"#;

    /// Simple gradient sky shader
    pub const SKY_WGSL: &str = r#"
struct SkyParams {
    top_color: vec4<f32>,
    horizon_color: vec4<f32>,
    bottom_color: vec4<f32>,
    sun_direction: vec3<f32>,
    sun_size: f32,
    sun_color: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: SkyParams;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_id: u32) -> VertexOutput {
    var output: VertexOutput;
    
    let x = f32((vertex_id << 1u) & 2u);
    let y = f32(vertex_id & 2u);
    output.uv = vec2<f32>(x, y);
    output.position = vec4<f32>(output.uv * 2.0 - 1.0, 0.999, 1.0);  // Far plane
    
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Simple gradient based on Y
    let t = input.uv.y;
    
    var sky_color: vec3<f32>;
    if t > 0.5 {
        // Top half: horizon to top
        let blend = (t - 0.5) * 2.0;
        sky_color = mix(params.horizon_color.rgb, params.top_color.rgb, blend);
    } else {
        // Bottom half: bottom to horizon
        let blend = t * 2.0;
        sky_color = mix(params.bottom_color.rgb, params.horizon_color.rgb, blend);
    }
    
    return vec4<f32>(sky_color, 1.0);
}
"#;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compile_cel_shader() {
        let compiler = ShaderCompiler::new().unwrap();
        let result = compiler.compile_wgsl(stylized_shaders::CEL_SHADER_WGSL, "cel.wgsl");
        assert!(result.is_ok(), "Cel shader failed: {:?}", result.err());
        
        let shader = result.unwrap();
        assert!(shader.vertex_spirv.is_some(), "No vertex shader");
        assert!(shader.fragment_spirv.is_some(), "No fragment shader");
    }
    
    #[test]
    fn test_compile_outline_shader() {
        let compiler = ShaderCompiler::new().unwrap();
        let result = compiler.compile_wgsl(stylized_shaders::OUTLINE_WGSL, "outline.wgsl");
        assert!(result.is_ok(), "Outline shader failed: {:?}", result.err());
    }
}
