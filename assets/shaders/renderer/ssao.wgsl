// Screen-Space Ambient Occlusion (SSAO)
// Horizon-based ambient occlusion for contact shadows

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var depth_texture: texture_2d<f32>;
@group(0) @binding(1) var normal_texture: texture_2d<f32>;
@group(0) @binding(2) var noise_texture: texture_2d<f32>;
@group(0) @binding(3) var depth_sampler: sampler;

struct SsaoUniforms {
    projection: mat4x4<f32>,
    inv_projection: mat4x4<f32>,
    samples: array<vec4<f32>, 64>,
    sample_count: u32,
    radius: f32,
    bias: f32,
    intensity: f32,
    power: f32,
    screen_size: vec2<f32>,
    noise_scale: vec2<f32>,
}

@group(0) @binding(4) var<uniform> ssao: SsaoUniforms;

// Reconstruct view-space position from depth
fn get_view_position(uv: vec2<f32>) -> vec3<f32> {
    let depth = textureSample(depth_texture, depth_sampler, uv).r;
    let ndc = vec4(uv * 2.0 - 1.0, depth, 1.0);
    var view_pos = ssao.inv_projection * ndc;
    view_pos /= view_pos.w;
    return view_pos.xyz;
}

// Get view-space normal
fn get_view_normal(uv: vec2<f32>) -> vec3<f32> {
    let normal_ws = textureSample(normal_texture, depth_sampler, uv).xyz * 2.0 - 1.0;
    // Transform to view space (simplified - assumes identity view rotation for now)
    return normalize(normal_ws);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    
    // Get position and normal in view space
    let position = get_view_position(uv);
    let normal = get_view_normal(uv);
    
    // Skip skybox (far depth)
    let depth = textureSample(depth_texture, depth_sampler, uv).r;
    if depth >= 0.9999 {
        return vec4(1.0);
    }
    
    // Random rotation vector from noise texture
    let noise_uv = uv * ssao.noise_scale;
    let random_vec = normalize(textureSample(noise_texture, depth_sampler, noise_uv).xyz * 2.0 - 1.0);
    
    // Create TBN matrix for oriented hemisphere
    let tangent = normalize(random_vec - normal * dot(random_vec, normal));
    let bitangent = cross(normal, tangent);
    let tbn = mat3x3(tangent, bitangent, normal);
    
    // Accumulate occlusion
    var occlusion = 0.0;
    
    for (var i = 0u; i < ssao.sample_count; i++) {
        // Get sample position in hemisphere
        var sample_dir = tbn * ssao.samples[i].xyz;
        var sample_pos = position + sample_dir * ssao.radius;
        
        // Project sample position to screen space
        var offset = ssao.projection * vec4(sample_pos, 1.0);
        offset /= offset.w;
        let sample_uv = offset.xy * 0.5 + 0.5;
        
        // Get depth at sample position
        let sample_depth = get_view_position(sample_uv).z;
        
        // Range check & accumulate
        let range_check = smoothstep(0.0, 1.0, ssao.radius / abs(position.z - sample_depth));
        let is_occluded = select(0.0, 1.0, sample_depth >= sample_pos.z + ssao.bias);
        occlusion += is_occluded * range_check;
    }
    
    occlusion = 1.0 - (occlusion / f32(ssao.sample_count));
    occlusion = pow(occlusion, ssao.power) * ssao.intensity;
    
    return vec4(vec3(occlusion), 1.0);
}
