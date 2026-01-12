// Stylized Post-Processing
// Color grading, bloom, vignette, and tone mapping

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var color_texture: texture_2d<f32>;
@group(0) @binding(1) var bloom_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct PostProcessUniforms {
    // Color grading
    shadows: vec4<f32>,
    midtones: vec4<f32>,
    highlights: vec4<f32>,
    saturation: f32,
    contrast: f32,
    brightness: f32,
    
    // Bloom
    bloom_intensity: f32,
    bloom_threshold: f32,
    bloom_softness: f32,
    bloom_enabled: u32,
    
    // Vignette
    vignette_intensity: f32,
    vignette_smoothness: f32,
    vignette_enabled: u32,
    
    // Painterly
    painterly_radius: f32,
    painterly_enabled: u32,
    
    // Screen
    screen_size: vec2<f32>,
    time: f32,
    _padding: f32,
}

@group(0) @binding(3) var<uniform> post: PostProcessUniforms;

// Luminance calculation
fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.299, 0.587, 0.114));
}

// 3-way color balance
fn color_grade(color: vec3<f32>) -> vec3<f32> {
    let lum = luminance(color);
    
    // Soft transitions between shadow/mid/highlight
    let shadow_weight = smoothstep(0.3, 0.0, lum);
    let highlight_weight = smoothstep(0.5, 1.0, lum);
    let midtone_weight = 1.0 - shadow_weight - highlight_weight;
    
    // Apply tints
    var graded = color;
    graded *= mix(vec3(1.0), post.shadows.rgb, shadow_weight * post.shadows.a);
    graded *= mix(vec3(1.0), post.midtones.rgb, midtone_weight * post.midtones.a);
    graded *= mix(vec3(1.0), post.highlights.rgb, highlight_weight * post.highlights.a);
    
    return graded;
}

// Saturation adjustment
fn adjust_saturation(color: vec3<f32>) -> vec3<f32> {
    let lum = luminance(color);
    return mix(vec3(lum), color, post.saturation);
}

// Contrast adjustment
fn adjust_contrast(color: vec3<f32>) -> vec3<f32> {
    return (color - 0.5) * post.contrast + 0.5;
}

// Vignette effect
fn apply_vignette(color: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    if post.vignette_enabled == 0u {
        return color;
    }
    
    let center = vec2(0.5, 0.5);
    let dist = length(uv - center);
    
    // Smooth vignette falloff
    let vignette = 1.0 - smoothstep(0.3, 0.7 + post.vignette_smoothness, dist);
    let vignette_factor = 1.0 - (1.0 - vignette) * post.vignette_intensity;
    
    return color * vignette_factor;
}

// ACES filmic tone mapping
fn tonemap_aces(color: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    
    return clamp((color * (a * color + b)) / (color * (c * color + d) + e), vec3(0.0), vec3(1.0));
}

// Soft Reinhard tone mapping (preserves more saturation)
fn tonemap_soft(color: vec3<f32>) -> vec3<f32> {
    return color / (color + vec3(0.8));
}

// Film grain (subtle)
fn film_grain(uv: vec2<f32>, time: f32) -> f32 {
    let noise = fract(sin(dot(uv + time, vec2(12.9898, 78.233))) * 43758.5453);
    return (noise - 0.5) * 0.02;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    var color = textureSample(color_texture, texture_sampler, uv).rgb;
    
    // Add bloom
    if post.bloom_enabled > 0u {
        let bloom = textureSample(bloom_texture, texture_sampler, uv).rgb;
        color += bloom * post.bloom_intensity;
    }
    
    // Brightness
    color *= post.brightness;
    
    // Color grading
    color = color_grade(color);
    
    // Saturation
    color = adjust_saturation(color);
    
    // Contrast
    color = adjust_contrast(color);
    
    // Tone mapping (before vignette for better results)
    color = tonemap_soft(color);
    
    // Vignette
    color = apply_vignette(color, uv);
    
    // Subtle film grain for organic feel
    let grain = film_grain(uv, post.time);
    color += grain;
    
    // Final clamp
    color = clamp(color, vec3(0.0), vec3(1.0));
    
    return vec4(color, 1.0);
}
