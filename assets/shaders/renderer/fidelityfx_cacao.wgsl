// AMD FidelityFX CACAO (Combined Adaptive Compute Ambient Occlusion)
// WGSL port based on AMD's CACAO algorithm
// https://github.com/GPUOpen-Effects/FidelityFX-CACAO
//
// Copyright (c) 2020-2021 Advanced Micro Devices, Inc. All rights reserved.
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software").

#import "common.wgsl"

// ============================================================================
// CACAO Configuration  
// ============================================================================

struct CacaoSettings {
    // Quality
    quality_level: u32,          // 0=Lowest, 1=Low, 2=Medium, 3=High, 4=Highest
    
    // Radius
    radius: f32,                  // World-space AO radius
    shadow_multiplier: f32,       // AO shadow intensity
    shadow_power: f32,            // AO shadow power curve
    shadow_clamp: f32,            // Maximum shadow value
    
    // Horizon settings
    horizon_angle_threshold: f32,
    
    // Fade settings
    fade_out_from: f32,           // Distance to start fading
    fade_out_to: f32,             // Distance to fully fade
    
    // Sharpness
    sharpness: f32,
    
    // Detail settings  
    detail_shadow_strength: f32,
    
    // Bilateral filter
    blur_pass_count: u32,
    bilateral_sigma_squared: f32,
    bilateral_similarity_distance_sigma: f32,
    
    // Screen info
    viewport_size: vec2<f32>,
    viewport_pixel_size: vec2<f32>,
    half_viewport_pixel_size: vec2<f32>,
    
    // Depth info
    depth_unpack_consts: vec2<f32>,
    
    // Camera
    ndc_to_view_mul: vec2<f32>,
    ndc_to_view_add: vec2<f32>,
    
    // Matrices
    proj_matrix: mat4x4<f32>,
    
    // For temporal
    frame_index: u32,
    
    _padding: vec3<u32>,
}

@group(0) @binding(0) var<uniform> settings: CacaoSettings;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var normal_texture: texture_2d<f32>;
@group(0) @binding(3) var depth_sampler: sampler;

// Output AO texture
@group(0) @binding(4) var ao_output: texture_storage_2d<r16float, write>;

// ============================================================================
// Quality Presets
// ============================================================================

// Samples per quality level
fn get_sample_count(quality: u32) -> u32 {
    switch quality {
        case 0u: { return 4u; }   // Lowest
        case 1u: { return 6u; }   // Low
        case 2u: { return 10u; }  // Medium
        case 3u: { return 16u; }  // High
        default: { return 24u; } // Highest
    }
}

// Blur passes per quality
fn get_blur_passes(quality: u32) -> u32 {
    switch quality {
        case 0u: { return 0u; }
        case 1u: { return 1u; }
        case 2u: { return 2u; }
        case 3u: { return 3u; }
        default: { return 4u; }
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

fn screen_space_to_view_space_depth(depth: f32) -> f32 {
    return settings.depth_unpack_consts.x / (settings.depth_unpack_consts.y - depth);
}

fn calculate_pixel_position(coord: vec2<i32>) -> vec3<f32> {
    let uv = (vec2<f32>(coord) + 0.5) * settings.viewport_pixel_size;
    let depth = textureSampleLevel(depth_texture, depth_sampler, uv, 0.0).r;
    
    let view_z = screen_space_to_view_space_depth(depth);
    let ndc_xy = uv * 2.0 - 1.0;
    let view_xy = ndc_xy * settings.ndc_to_view_mul + settings.ndc_to_view_add;
    
    return vec3<f32>(view_xy * view_z, view_z);
}

fn load_normal(coord: vec2<i32>) -> vec3<f32> {
    let encoded = textureLoad(normal_texture, coord, 0).xy;
    return decode_octahedral(encoded);
}

// CACAO uses a special sampling pattern for temporal stability
fn get_sample_offset(sample_idx: u32, total_samples: u32, noise: f32) -> vec2<f32> {
    let golden_angle = 2.39996323;
    let angle = f32(sample_idx) * golden_angle + noise * 6.28318530718;
    
    // Fibonacci spiral distribution
    let r = sqrt((f32(sample_idx) + 0.5) / f32(total_samples));
    
    return vec2<f32>(cos(angle), sin(angle)) * r;
}

// Spatial noise (R2 sequence)
fn r2_sequence(coord: vec2<i32>, frame: u32) -> f32 {
    let a1 = 0.7548776662;
    let a2 = 0.5698402909;
    
    return fract(f32(coord.x) * a1 + f32(coord.y) * a2 + f32(frame) * 0.5698402909);
}

// ============================================================================
// CACAO Core Algorithm
// ============================================================================

fn calculate_cacao_ao(pixel_coord: vec2<i32>) -> f32 {
    let uv = (vec2<f32>(pixel_coord) + 0.5) * settings.viewport_pixel_size;
    
    // Load depth
    let depth = textureSampleLevel(depth_texture, depth_sampler, uv, 0.0).r;
    
    // Skip sky
    if depth <= 0.0 || depth >= 1.0 {
        return 1.0;
    }
    
    // Get view-space position and normal
    let pixel_pos = calculate_pixel_position(pixel_coord);
    let pixel_normal = load_normal(pixel_coord);
    
    // Distance-based fade
    let view_dist = length(pixel_pos);
    let fade = saturate((settings.fade_out_to - view_dist) / (settings.fade_out_to - settings.fade_out_from));
    
    if fade <= 0.0 {
        return 1.0;
    }
    
    // Get quality settings
    let sample_count = get_sample_count(settings.quality_level);
    
    // Temporal noise
    let noise = r2_sequence(pixel_coord, settings.frame_index);
    
    // Screen-space radius
    let radius_pixels = settings.radius * settings.viewport_size.y / pixel_pos.z;
    
    // Accumulate occlusion
    var occlusion = 0.0;
    var weight_sum = 0.0;
    
    for (var i = 0u; i < sample_count; i = i + 1u) {
        // Get sample offset
        let offset = get_sample_offset(i, sample_count, noise);
        let sample_pixel = pixel_coord + vec2<i32>(offset * radius_pixels);
        
        // Bounds check
        if sample_pixel.x < 0 || sample_pixel.y < 0 || 
           sample_pixel.x >= i32(settings.viewport_size.x) || 
           sample_pixel.y >= i32(settings.viewport_size.y) {
            continue;
        }
        
        // Get sample position
        let sample_pos = calculate_pixel_position(sample_pixel);
        
        // Vector from pixel to sample
        let delta = sample_pos - pixel_pos;
        let delta_len = length(delta);
        
        // Skip if too far
        if delta_len > settings.radius * 2.0 || delta_len < 0.001 {
            continue;
        }
        
        let delta_dir = delta / delta_len;
        
        // Horizon angle
        let horizon_cos = dot(delta_dir, pixel_normal);
        
        // Only occlude if sample is "above" the tangent plane
        if horizon_cos > settings.horizon_angle_threshold {
            // Distance falloff
            let falloff = saturate(1.0 - (delta_len / settings.radius));
            
            // Angular falloff
            let angle_factor = saturate(horizon_cos);
            
            // Add occlusion
            occlusion += angle_factor * falloff;
            weight_sum += 1.0;
        }
    }
    
    // Average occlusion
    if weight_sum > 0.0 {
        occlusion /= weight_sum;
    }
    
    // Apply shadow settings
    occlusion *= settings.shadow_multiplier;
    occlusion = pow(occlusion, settings.shadow_power);
    occlusion = min(occlusion, settings.shadow_clamp);
    
    // Convert to visibility
    var visibility = 1.0 - occlusion;
    
    // Apply fade
    visibility = mix(1.0, visibility, fade);
    
    return visibility;
}

// ============================================================================
// Main Compute Shader
// ============================================================================

@compute @workgroup_size(8, 8, 1)
fn cacao_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(settings.viewport_size.x) || pixel_coord.y >= i32(settings.viewport_size.y) {
        return;
    }
    
    let ao = calculate_cacao_ao(pixel_coord);
    textureStore(ao_output, pixel_coord, vec4<f32>(ao, 0.0, 0.0, 0.0));
}

// ============================================================================
// Bilateral Blur for CACAO
// ============================================================================

struct BlurSettings {
    viewport_size: vec2<f32>,
    blur_direction: vec2<f32>,   // (1,0) for horizontal, (0,1) for vertical
    sigma_squared: f32,
    similarity_sigma: f32,
    _padding: vec2<f32>,
}

@group(1) @binding(0) var<uniform> blur_settings: BlurSettings;
@group(1) @binding(1) var blur_input: texture_2d<f32>;
@group(1) @binding(2) var blur_depth: texture_2d<f32>;
@group(1) @binding(3) var blur_output: texture_storage_2d<r16float, write>;

const BLUR_RADIUS: i32 = 4;

@compute @workgroup_size(8, 8, 1)
fn cacao_blur(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(blur_settings.viewport_size.x) || 
       pixel_coord.y >= i32(blur_settings.viewport_size.y) {
        return;
    }
    
    let center_ao = textureLoad(blur_input, pixel_coord, 0).r;
    let center_depth = textureLoad(blur_depth, pixel_coord, 0).r;
    
    var sum = center_ao;
    var weight_sum = 1.0;
    
    // Bilateral blur
    for (var i = -BLUR_RADIUS; i <= BLUR_RADIUS; i = i + 1) {
        if i == 0 { continue; }
        
        let sample_coord = pixel_coord + vec2<i32>(blur_settings.blur_direction * f32(i));
        
        // Bounds check
        if sample_coord.x < 0 || sample_coord.y < 0 ||
           sample_coord.x >= i32(blur_settings.viewport_size.x) ||
           sample_coord.y >= i32(blur_settings.viewport_size.y) {
            continue;
        }
        
        let sample_ao = textureLoad(blur_input, sample_coord, 0).r;
        let sample_depth = textureLoad(blur_depth, sample_coord, 0).r;
        
        // Spatial weight (Gaussian)
        let spatial_weight = exp(-f32(i * i) / (2.0 * blur_settings.sigma_squared));
        
        // Depth similarity weight (bilateral)
        let depth_diff = abs(center_depth - sample_depth);
        let depth_weight = exp(-depth_diff * depth_diff / (2.0 * blur_settings.similarity_sigma));
        
        let weight = spatial_weight * depth_weight;
        
        sum += sample_ao * weight;
        weight_sum += weight;
    }
    
    let result = sum / weight_sum;
    textureStore(blur_output, pixel_coord, vec4<f32>(result, 0.0, 0.0, 0.0));
}

// ============================================================================
// Upsample Pass (for half-res CACAO)
// ============================================================================

struct UpsampleSettings {
    half_size: vec2<f32>,
    full_size: vec2<f32>,
}

@group(2) @binding(0) var<uniform> upsample_settings: UpsampleSettings;
@group(2) @binding(1) var half_ao: texture_2d<f32>;
@group(2) @binding(2) var full_depth: texture_2d<f32>;
@group(2) @binding(3) var half_depth: texture_2d<f32>;
@group(2) @binding(4) var ao_sampler: sampler;
@group(2) @binding(5) var upsample_output: texture_storage_2d<r16float, write>;

@compute @workgroup_size(8, 8, 1)
fn cacao_upsample(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let pixel_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if pixel_coord.x >= i32(upsample_settings.full_size.x) || 
       pixel_coord.y >= i32(upsample_settings.full_size.y) {
        return;
    }
    
    let uv = (vec2<f32>(pixel_coord) + 0.5) / upsample_settings.full_size;
    
    // Sample half-res AO with bilinear filtering
    let half_ao_value = textureSampleLevel(half_ao, ao_sampler, uv, 0.0).r;
    
    // Optional: depth-aware upsampling could be added here
    // For now, use simple bilinear
    
    textureStore(upsample_output, pixel_coord, vec4<f32>(half_ao_value, 0.0, 0.0, 0.0));
}
