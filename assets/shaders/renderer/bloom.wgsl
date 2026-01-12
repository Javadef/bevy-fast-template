// Bloom Extraction and Blur
// Extracts bright areas and applies Gaussian blur

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var input_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct BloomUniforms {
    threshold: f32,
    softness: f32,
    direction: vec2<f32>,  // (1,0) or (0,1) for separable blur
    texel_size: vec2<f32>,
    _padding: vec2<f32>,
}

@group(0) @binding(2) var<uniform> bloom: BloomUniforms;

fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.299, 0.587, 0.114));
}

// Soft threshold for smoother bloom edges
fn soft_threshold(color: vec3<f32>) -> vec3<f32> {
    let lum = luminance(color);
    let soft = bloom.threshold - bloom.softness;
    
    if lum <= soft {
        return vec3(0.0);
    } else if lum >= bloom.threshold {
        return color;
    } else {
        let t = (lum - soft) / bloom.softness;
        return color * t * t;
    }
}

// Gaussian weights for 13-tap blur
const GAUSSIAN_WEIGHTS: array<f32, 7> = array<f32, 7>(
    0.1964825501511404,
    0.2969069646728344,
    0.2969069646728344,
    0.09447039785044732,
    0.09447039785044732,
    0.010381362401148057,
    0.010381362401148057
);

const GAUSSIAN_OFFSETS: array<f32, 7> = array<f32, 7>(
    0.0,
    1.411764705882353,
    -1.411764705882353,
    3.2941176470588234,
    -3.2941176470588234,
    5.176470588235294,
    -5.176470588235294
);

@fragment
fn fragment_threshold(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(input_texture, texture_sampler, in.uv).rgb;
    let thresholded = soft_threshold(color);
    return vec4(thresholded, 1.0);
}

@fragment  
fn fragment_blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    var result = vec3(0.0);
    
    // 13-tap Gaussian blur using linear sampling
    for (var i = 0; i < 7; i++) {
        let offset = bloom.direction * bloom.texel_size * GAUSSIAN_OFFSETS[i];
        let sample_color = textureSample(input_texture, texture_sampler, in.uv + offset).rgb;
        result += sample_color * GAUSSIAN_WEIGHTS[i];
    }
    
    return vec4(result, 1.0);
}

// Combine bloom with scene
@fragment
fn fragment_combine(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let bloom_color = textureSample(input_texture, texture_sampler, in.uv).rgb;
    return vec4(bloom_color, 1.0);
}
