// Kuwahara Filter - Painterly Effect
// Creates an oil painting look by finding the region with lowest variance

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var input_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct KuwaharaUniforms {
    radius: f32,
    texel_size: vec2<f32>,
    _padding: f32,
}

@group(0) @binding(2) var<uniform> kuwahara: KuwaharaUniforms;

fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.299, 0.587, 0.114));
}

// Sample a quadrant and compute mean + variance
fn sample_quadrant(uv: vec2<f32>, offset: vec2<f32>) -> vec4<f32> {
    // Returns: rgb = mean color, a = variance
    var sum = vec3(0.0);
    var sum_sq = vec3(0.0);
    var count = 0.0;
    
    let radius = i32(kuwahara.radius);
    
    for (var y = 0; y <= radius; y++) {
        for (var x = 0; x <= radius; x++) {
            let sample_offset = offset * vec2(f32(x), f32(y)) * kuwahara.texel_size;
            let color = textureSample(input_texture, texture_sampler, uv + sample_offset).rgb;
            
            sum += color;
            sum_sq += color * color;
            count += 1.0;
        }
    }
    
    let mean = sum / count;
    let variance_vec = (sum_sq / count) - (mean * mean);
    let variance = luminance(variance_vec);
    
    return vec4(mean, variance);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    
    // Sample four quadrants
    let q1 = sample_quadrant(uv, vec2(-1.0, -1.0)); // Top-left
    let q2 = sample_quadrant(uv, vec2( 1.0, -1.0)); // Top-right
    let q3 = sample_quadrant(uv, vec2(-1.0,  1.0)); // Bottom-left
    let q4 = sample_quadrant(uv, vec2( 1.0,  1.0)); // Bottom-right
    
    // Find quadrant with minimum variance
    var min_variance = q1.a;
    var result = q1.rgb;
    
    if q2.a < min_variance {
        min_variance = q2.a;
        result = q2.rgb;
    }
    
    if q3.a < min_variance {
        min_variance = q3.a;
        result = q3.rgb;
    }
    
    if q4.a < min_variance {
        result = q4.rgb;
    }
    
    return vec4(result, 1.0);
}

// Generalized Kuwahara (smoother, uses 8 sectors)
@fragment
fn fragment_generalized(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let radius = kuwahara.radius;
    
    // 8 sector directions
    let sectors = array<vec2<f32>, 8>(
        vec2( 1.0,  0.0),
        vec2( 0.707,  0.707),
        vec2( 0.0,  1.0),
        vec2(-0.707,  0.707),
        vec2(-1.0,  0.0),
        vec2(-0.707, -0.707),
        vec2( 0.0, -1.0),
        vec2( 0.707, -0.707)
    );
    
    var best_mean = vec3(0.0);
    var best_variance = 999999.0;
    var total_weight = 0.0;
    var weighted_sum = vec3(0.0);
    
    for (var s = 0; s < 8; s++) {
        var sum = vec3(0.0);
        var sum_sq = vec3(0.0);
        var count = 0.0;
        
        // Sample along sector
        for (var r = 0.0; r <= radius; r += 1.0) {
            let offset = sectors[s] * r * kuwahara.texel_size;
            let color = textureSample(input_texture, texture_sampler, uv + offset).rgb;
            
            sum += color;
            sum_sq += color * color;
            count += 1.0;
        }
        
        let mean = sum / count;
        let variance_vec = (sum_sq / count) - (mean * mean);
        let variance = luminance(variance_vec) + 0.0001;
        
        // Weight inversely by variance (smoother blending)
        let weight = 1.0 / variance;
        weighted_sum += mean * weight;
        total_weight += weight;
    }
    
    let result = weighted_sum / total_weight;
    return vec4(result, 1.0);
}
