// XeGTAO - Intel's Ground Truth Ambient Occlusion
// WGSL port based on Intel's XeGTAO algorithm
// https://github.com/GameTechDev/XeGTAO
//
// Copyright (c) 2016-2021, Intel Corporation
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction.

#import "common.wgsl"

// ============================================================================
// XeGTAO Configuration
// ============================================================================

struct XeGTAOSettings {
    // Quality settings
    quality_level: u32,           // 0=Low, 1=Medium, 2=High, 3=Ultra
    denoise_passes: u32,          // Number of spatial denoise passes
    
    // Radius settings  
    radius: f32,                  // World-space AO radius
    radius_multiplier: f32,       // Multiplier for effect intensity
    falloff_range: f32,           // Distance falloff
    
    // Sampling
    sample_distribution_power: f32,
    thin_occluder_compensation: f32,
    final_value_power: f32,
    
    // Depth settings
    depth_mip_sampling_offset: f32,
    
    // Screen info
    viewport_size: vec2<f32>,
    viewport_pixel_size: vec2<f32>,
    
    // Camera
    ndc_to_view_mul: vec2<f32>,
    ndc_to_view_add: vec2<f32>,
    
    // Matrices
    view_matrix: mat4x4<f32>,
    proj_matrix: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> settings: XeGTAOSettings;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var normal_texture: texture_2d<f32>;
@group(0) @binding(3) var depth_sampler: sampler;
@group(0) @binding(4) var output_ao: texture_storage_2d<r16float, write>;

// Working edge detection texture for denoising
@group(0) @binding(5) var edges_texture: texture_storage_2d<r8unorm, write>;

// ============================================================================
// XeGTAO Constants
// ============================================================================

const PI: f32 = 3.14159265359;
const HALF_PI: f32 = 1.5707963267948966;

// Quality presets: [slice_count, steps_per_slice]
const QUALITY_LOW: vec2<u32> = vec2<u32>(1u, 2u);
const QUALITY_MEDIUM: vec2<u32> = vec2<u32>(2u, 2u);
const QUALITY_HIGH: vec2<u32> = vec2<u32>(3u, 3u);
const QUALITY_ULTRA: vec2<u32> = vec2<u32>(9u, 3u);

// Hilbert curve lookup for spatial noise (16x16 = 256 entries)
// This provides well-distributed noise that's cache-friendly
const HILBERT_CURVE: array<u32, 64> = array<u32, 64>(
    0u, 1u, 14u, 15u, 16u, 19u, 20u, 21u,
    3u, 2u, 13u, 12u, 17u, 18u, 23u, 22u,
    4u, 7u, 8u, 11u, 30u, 29u, 24u, 25u,
    5u, 6u, 9u, 10u, 31u, 28u, 27u, 26u,
    58u, 57u, 54u, 53u, 32u, 35u, 36u, 37u,
    59u, 56u, 55u, 52u, 33u, 34u, 39u, 38u,
    60u, 61u, 50u, 51u, 46u, 45u, 40u, 41u,
    63u, 62u, 49u, 48u, 47u, 44u, 43u, 42u
);

// ============================================================================
// Helper Functions
// ============================================================================

fn get_quality_settings(quality: u32) -> vec2<u32> {
    switch quality {
        case 0u: { return QUALITY_LOW; }
        case 1u: { return QUALITY_MEDIUM; }
        case 2u: { return QUALITY_HIGH; }
        default: { return QUALITY_ULTRA; }
    }
}

fn screen_to_view_space_depth(screen_depth: f32) -> f32 {
    // Reverse-Z: near=1, far=0
    let z = screen_depth;
    // Linearize depth (assuming infinite far plane)
    return settings.proj_matrix[3][2] / z;
}

fn reconstruct_view_position(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, (1.0 - uv.y) * 2.0 - 1.0);
    let view_xy = ndc * settings.ndc_to_view_mul + settings.ndc_to_view_add;
    let view_z = screen_to_view_space_depth(depth);
    return vec3<f32>(view_xy * view_z, view_z);
}

fn load_normal(pixel_coord: vec2<i32>) -> vec3<f32> {
    let encoded = textureLoad(normal_texture, pixel_coord, 0).xy;
    return decode_octahedral(encoded);
}

// XeGTAO's spatial noise using Hilbert curve
fn spatial_noise(pixel_coord: vec2<i32>) -> f32 {
    let x = u32(pixel_coord.x) & 7u;
    let y = u32(pixel_coord.y) & 7u;
    let index = x + y * 8u;
    return f32(HILBERT_CURVE[index]) / 64.0;
}

// Fast approximation of acos
fn fast_acos(x: f32) -> f32 {
    let x_abs = abs(x);
    let res = -0.156583 * x_abs + HALF_PI;
    let res2 = res * sqrt(1.0 - x_abs);
    return select(PI - res2, res2, x >= 0.0);
}

// ============================================================================
// XeGTAO Core Algorithm
// ============================================================================

// Calculate horizon angle for a single direction
fn calculate_horizon(
    view_pos: vec3<f32>,
    view_dir: vec3<f32>,
    sample_dir: vec2<f32>,
    pixel_coord: vec2<i32>,
    steps: u32,
    noise: f32
) -> f32 {
    var horizon_cos = -1.0;
    
    // Step size in pixels
    let radius_pixels = settings.radius * settings.viewport_size.y / view_pos.z;
    let step_size = max(radius_pixels / f32(steps), 1.0);
    
    // Offset start position with noise for temporal stability
    var ray_pos = vec2<f32>(pixel_coord) + 0.5 + sample_dir * (noise * step_size);
    
    for (var step = 0u; step < steps; step = step + 1u) {
        ray_pos += sample_dir * step_size;
        
        let sample_pixel = vec2<i32>(ray_pos);
        let sample_uv = ray_pos * settings.viewport_pixel_size;
        
        // Sample depth at this position
        let sample_depth = textureSampleLevel(depth_texture, depth_sampler, sample_uv, 0.0).r;
        
        if sample_depth <= 0.0 || sample_depth >= 1.0 {
            continue;
        }
        
        // Reconstruct view position of sample
        let sample_view_pos = reconstruct_view_position(sample_uv, sample_depth);
        
        // Vector from current pixel to sample
        let horizon_vec = sample_view_pos - view_pos;
        let horizon_dist_sq = dot(horizon_vec, horizon_vec);
        
        // Distance-based falloff
        let falloff = saturate(1.0 - horizon_dist_sq / (settings.radius * settings.radius));
        
        // Horizon angle (cosine)
        let horizon_cos_sample = dot(horizon_vec, view_dir) * inverseSqrt(horizon_dist_sq);
        
        // Track maximum horizon with falloff
        horizon_cos = max(horizon_cos, mix(-1.0, horizon_cos_sample, falloff));
    }
    
    return horizon_cos;
}

// Main GTAO calculation for a single pixel
fn calculate_gtao(pixel_coord: vec2<i32>) -> f32 {
    let uv = (vec2<f32>(pixel_coord) + 0.5) * settings.viewport_pixel_size;
    
    // Load depth
    let depth = textureSampleLevel(depth_texture, depth_sampler, uv, 0.0).r;
    
    // Skip sky pixels
    if depth <= 0.0 || depth >= 1.0 {
        return 1.0;
    }
    
    // Reconstruct view-space position and normal
    let view_pos = reconstruct_view_position(uv, depth);
    let view_normal = load_normal(pixel_coord);
    
    // View direction (from surface to camera)
    let view_dir = normalize(-view_pos);
    
    // Get quality settings
    let quality = get_quality_settings(settings.quality_level);
    let slice_count = quality.x;
    let steps_per_slice = quality.y;
    
    // Spatial noise for this pixel
    let noise = spatial_noise(pixel_coord);
    
    // Accumulate visibility
    var visibility = 0.0;
    
    // Sample in multiple directions (slices)
    let slice_angle_step = PI / f32(slice_count);
    
    for (var slice = 0u; slice < slice_count; slice = slice + 1u) {
        // Direction for this slice (rotated by noise)
        let angle = (f32(slice) + noise) * slice_angle_step;
        let slice_dir = vec2<f32>(cos(angle), sin(angle));
        
        // Calculate horizon in both directions along slice
        let horizon_cos_1 = calculate_horizon(view_pos, view_dir, slice_dir, pixel_coord, steps_per_slice, noise);
        let horizon_cos_2 = calculate_horizon(view_pos, view_dir, -slice_dir, pixel_coord, steps_per_slice, noise);
        
        // Project normal onto slice plane
        let slice_normal = vec3<f32>(slice_dir, 0.0);
        let proj_normal = view_normal - slice_normal * dot(view_normal, slice_normal);
        let proj_normal_len = length(proj_normal);
        
        // Compute n dot v for this slice
        let n_dot_v = saturate(dot(normalize(proj_normal), view_dir));
        
        // Integrate visibility over hemisphere
        // Using the "ground truth" formula from the paper
        let h1 = fast_acos(horizon_cos_1);
        let h2 = fast_acos(horizon_cos_2);
        
        // Visibility contribution
        let inner_integral = (cos(h1) + cos(h2)) * 0.5;
        visibility += proj_normal_len * inner_integral;
    }
    
    // Average over slices
    visibility /= f32(slice_count);
    
    // Apply power curve and thin occluder compensation
    visibility = saturate(visibility);
    visibility = pow(visibility, settings.final_value_power);
    visibility = mix(visibility, 1.0, settings.thin_occluder_compensation * (1.0 - visibility));
    
    return visibility;
}

// ============================================================================
// Edge Detection for Denoising
// ============================================================================

fn calculate_edges(pixel_coord: vec2<i32>) -> f32 {
    let uv = (vec2<f32>(pixel_coord) + 0.5) * settings.viewport_pixel_size;
    
    // Sample depths in cross pattern
    let depth_c = textureSampleLevel(depth_texture, depth_sampler, uv, 0.0).r;
    let depth_l = textureSampleLevel(depth_texture, depth_sampler, uv + vec2<f32>(-1.0, 0.0) * settings.viewport_pixel_size, 0.0).r;
    let depth_r = textureSampleLevel(depth_texture, depth_sampler, uv + vec2<f32>(1.0, 0.0) * settings.viewport_pixel_size, 0.0).r;
    let depth_t = textureSampleLevel(depth_texture, depth_sampler, uv + vec2<f32>(0.0, -1.0) * settings.viewport_pixel_size, 0.0).r;
    let depth_b = textureSampleLevel(depth_texture, depth_sampler, uv + vec2<f32>(0.0, 1.0) * settings.viewport_pixel_size, 0.0).r;
    
    // Calculate depth edges
    let edge_h = abs(depth_l - depth_c) + abs(depth_r - depth_c);
    let edge_v = abs(depth_t - depth_c) + abs(depth_b - depth_c);
    
    // Threshold for edge detection
    let edge = saturate((edge_h + edge_v) * 50.0);
    
    return edge;
}

// ============================================================================
// Compute Shader Entry Points
// ============================================================================

@compute @workgroup_size(8, 8, 1)
fn gtao_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(settings.viewport_size.x) || pixel_coord.y >= i32(settings.viewport_size.y) {
        return;
    }
    
    // Calculate GTAO
    let ao = calculate_gtao(pixel_coord);
    
    // Store result
    textureStore(output_ao, pixel_coord, vec4<f32>(ao, 0.0, 0.0, 0.0));
    
    // Calculate and store edges for denoising
    let edge = calculate_edges(pixel_coord);
    textureStore(edges_texture, pixel_coord, vec4<f32>(edge, 0.0, 0.0, 0.0));
}

// ============================================================================
// Spatial Denoise Pass (Edge-Aware Blur)
// ============================================================================

@group(1) @binding(0) var ao_input: texture_2d<f32>;
@group(1) @binding(1) var ao_output: texture_storage_2d<r16float, write>;
@group(1) @binding(2) var edges_input: texture_2d<f32>;

const DENOISE_KERNEL_SIZE: i32 = 5;
const DENOISE_WEIGHTS: array<f32, 5> = array<f32, 5>(0.0625, 0.25, 0.375, 0.25, 0.0625);

@compute @workgroup_size(8, 8, 1)
fn gtao_denoise(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(settings.viewport_size.x) || pixel_coord.y >= i32(settings.viewport_size.y) {
        return;
    }
    
    let center_edge = textureLoad(edges_input, pixel_coord, 0).r;
    let center_ao = textureLoad(ao_input, pixel_coord, 0).r;
    
    // If on edge, don't blur (preserve detail)
    if center_edge > 0.5 {
        textureStore(ao_output, pixel_coord, vec4<f32>(center_ao, 0.0, 0.0, 0.0));
        return;
    }
    
    // Separable Gaussian blur
    var sum = 0.0;
    var weight_sum = 0.0;
    
    // Horizontal pass (or vertical depending on pass index)
    for (var i = -2; i <= 2; i = i + 1) {
        let sample_coord = pixel_coord + vec2<i32>(i, 0);
        let sample_edge = textureLoad(edges_input, sample_coord, 0).r;
        let sample_ao = textureLoad(ao_input, sample_coord, 0).r;
        
        // Edge-aware weighting
        let w = DENOISE_WEIGHTS[i + 2] * (1.0 - sample_edge);
        
        sum += sample_ao * w;
        weight_sum += w;
    }
    
    let result = select(center_ao, sum / weight_sum, weight_sum > 0.001);
    textureStore(ao_output, pixel_coord, vec4<f32>(result, 0.0, 0.0, 0.0));
}

// ============================================================================
// Final Apply Pass (Multiply AO with scene)
// ============================================================================

struct ApplySettings {
    ao_intensity: f32,
    ao_power: f32,
    viewport_size: vec2<f32>,
}

@group(2) @binding(0) var<uniform> apply_settings: ApplySettings;
@group(2) @binding(1) var final_ao: texture_2d<f32>;
@group(2) @binding(2) var scene_color: texture_2d<f32>;
@group(2) @binding(3) var output_color: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn gtao_apply(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(apply_settings.viewport_size.x) || pixel_coord.y >= i32(apply_settings.viewport_size.y) {
        return;
    }
    
    // Load AO and scene color
    let ao = textureLoad(final_ao, pixel_coord, 0).r;
    let color = textureLoad(scene_color, pixel_coord, 0);
    
    // Apply AO with adjustable intensity and power
    let ao_factor = pow(ao, apply_settings.ao_power);
    let final_ao_value = mix(1.0, ao_factor, apply_settings.ao_intensity);
    
    // Multiply AO onto scene (affects indirect lighting)
    let result = vec4<f32>(color.rgb * final_ao_value, color.a);
    
    textureStore(output_color, pixel_coord, result);
}
