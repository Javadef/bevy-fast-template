// SSAO Blur Pass
// Bilateral blur to smooth SSAO while preserving edges

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var ssao_texture: texture_2d<f32>;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct BlurUniforms {
    direction: vec2<f32>,  // (1,0) for horizontal, (0,1) for vertical
    texel_size: vec2<f32>,
    depth_threshold: f32,
    _padding: vec3<f32>,
}

@group(0) @binding(3) var<uniform> blur: BlurUniforms;

// Gaussian weights for 9-tap blur
const WEIGHTS: array<f32, 5> = array<f32, 5>(
    0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216
);

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let center_depth = textureSample(depth_texture, texture_sampler, uv).r;
    let center_ao = textureSample(ssao_texture, texture_sampler, uv).r;
    
    var result = center_ao * WEIGHTS[0];
    var total_weight = WEIGHTS[0];
    
    // Bilateral blur - weight by depth similarity
    for (var i = 1; i < 5; i++) {
        let offset = blur.direction * blur.texel_size * f32(i);
        
        // Positive direction
        let uv_pos = uv + offset;
        let depth_pos = textureSample(depth_texture, texture_sampler, uv_pos).r;
        let ao_pos = textureSample(ssao_texture, texture_sampler, uv_pos).r;
        let weight_pos = WEIGHTS[i] * smoothstep(blur.depth_threshold, 0.0, abs(depth_pos - center_depth));
        result += ao_pos * weight_pos;
        total_weight += weight_pos;
        
        // Negative direction
        let uv_neg = uv - offset;
        let depth_neg = textureSample(depth_texture, texture_sampler, uv_neg).r;
        let ao_neg = textureSample(ssao_texture, texture_sampler, uv_neg).r;
        let weight_neg = WEIGHTS[i] * smoothstep(blur.depth_threshold, 0.0, abs(depth_neg - center_depth));
        result += ao_neg * weight_neg;
        total_weight += weight_neg;
    }
    
    return vec4(vec3(result / total_weight), 1.0);
}
