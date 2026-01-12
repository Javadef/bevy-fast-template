// Screen-Space Outline Detection
// Multiple edge detection methods for painterly outlines

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var color_texture: texture_2d<f32>;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var normal_texture: texture_2d<f32>;
@group(0) @binding(3) var texture_sampler: sampler;

struct OutlineUniforms {
    color: vec4<f32>,
    thickness: f32,
    depth_threshold: f32,
    normal_threshold: f32,
    color_threshold: f32,
    screen_size: vec2<f32>,
    near: f32,
    far: f32,
    light_dir: vec3<f32>,
    light_fade: u32,
    camera_pos: vec3<f32>,
    max_distance: f32,
    distance_fade: u32,
    _padding: vec3<f32>,
}

@group(0) @binding(4) var<uniform> outline: OutlineUniforms;

// Linearize depth for better edge detection
fn linearize_depth(depth: f32) -> f32 {
    return outline.near * outline.far / (outline.far - depth * (outline.far - outline.near));
}

// Get luminance for color edge detection
fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.299, 0.587, 0.114));
}

// Roberts Cross edge detection (faster than Sobel)
fn roberts_cross(
    tl: f32, tr: f32,
    bl: f32, br: f32
) -> f32 {
    let gx = tl - br;
    let gy = tr - bl;
    return sqrt(gx * gx + gy * gy);
}

// Sobel edge detection (better quality)
fn sobel(
    tl: f32, tc: f32, tr: f32,
    ml: f32, mc: f32, mr: f32,
    bl: f32, bc: f32, br: f32
) -> f32 {
    let gx = -1.0 * tl + 1.0 * tr
           + -2.0 * ml + 2.0 * mr
           + -1.0 * bl + 1.0 * br;
           
    let gy = -1.0 * tl - 2.0 * tc - 1.0 * tr
           +  1.0 * bl + 2.0 * bc + 1.0 * br;
           
    return sqrt(gx * gx + gy * gy);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let texel = outline.thickness / outline.screen_size;
    
    // Sample center
    let center_color = textureSample(color_texture, texture_sampler, uv);
    let center_depth = textureSample(depth_texture, texture_sampler, uv).r;
    let center_normal = textureSample(normal_texture, texture_sampler, uv).xyz * 2.0 - 1.0;
    
    // Skip skybox
    if center_depth >= 0.9999 {
        return center_color;
    }
    
    // Sample 3x3 neighborhood
    let offsets = array<vec2<f32>, 9>(
        vec2(-1.0, -1.0), vec2(0.0, -1.0), vec2(1.0, -1.0),
        vec2(-1.0,  0.0), vec2(0.0,  0.0), vec2(1.0,  0.0),
        vec2(-1.0,  1.0), vec2(0.0,  1.0), vec2(1.0,  1.0)
    );
    
    var depths: array<f32, 9>;
    var normals: array<vec3<f32>, 9>;
    var colors: array<f32, 9>;
    
    for (var i = 0; i < 9; i++) {
        let sample_uv = uv + offsets[i] * texel;
        depths[i] = linearize_depth(textureSample(depth_texture, texture_sampler, sample_uv).r);
        normals[i] = textureSample(normal_texture, texture_sampler, sample_uv).xyz * 2.0 - 1.0;
        colors[i] = luminance(textureSample(color_texture, texture_sampler, sample_uv).rgb);
    }
    
    // Depth edge
    let depth_edge = sobel(
        depths[0], depths[1], depths[2],
        depths[3], depths[4], depths[5],
        depths[6], depths[7], depths[8]
    );
    
    // Normal edge (using dot product difference)
    var normal_edge = 0.0;
    for (var i = 0; i < 9; i++) {
        if i != 4 {
            normal_edge = max(normal_edge, 1.0 - dot(normals[4], normals[i]));
        }
    }
    
    // Color edge
    let color_edge = sobel(
        colors[0], colors[1], colors[2],
        colors[3], colors[4], colors[5],
        colors[6], colors[7], colors[8]
    );
    
    // Combine edges with thresholds
    var edge = 0.0;
    edge = max(edge, smoothstep(outline.depth_threshold * 0.5, outline.depth_threshold, depth_edge));
    edge = max(edge, smoothstep(outline.normal_threshold * 0.5, outline.normal_threshold, normal_edge));
    edge = max(edge, smoothstep(outline.color_threshold * 0.5, outline.color_threshold, color_edge));
    
    // Light-based fading (outlines stronger on dark edges)
    if outline.light_fade > 0u {
        let ndotl = max(0.0, dot(center_normal, normalize(outline.light_dir)));
        edge *= mix(1.0, 0.3, ndotl); // Reduce on lit surfaces
    }
    
    // Distance-based fading
    if outline.distance_fade > 0u {
        let linear_depth = linearize_depth(center_depth);
        let distance_factor = 1.0 - smoothstep(outline.max_distance * 0.5, outline.max_distance, linear_depth);
        edge *= distance_factor;
    }
    
    // Blend outline with scene
    let outline_color = outline.color.rgb;
    let final_color = mix(center_color.rgb, outline_color, edge * outline.color.a);
    
    return vec4(final_color, center_color.a);
}
