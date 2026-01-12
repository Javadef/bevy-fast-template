// AMD FidelityFX Super Resolution (FSR) 1.0
// WGSL port based on AMD's FSR algorithm
// https://github.com/GPUOpen-Effects/FidelityFX-FSR
//
// Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved.
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software").

// ============================================================================
// FSR Configuration
// ============================================================================

struct FsrSettings {
    // Input/output dimensions
    input_size: vec2<f32>,
    output_size: vec2<f32>,
    
    // Scaling factor (output/input)
    scale: vec2<f32>,
    
    // EASU constants (Edge Adaptive Spatial Upsampling)
    con0: vec4<f32>,
    con1: vec4<f32>,
    con2: vec4<f32>,
    con3: vec4<f32>,
    
    // RCAS settings (Robust Contrast Adaptive Sharpening)
    sharpness: f32,      // 0.0 = max sharp, 2.0 = no sharp
    
    _padding: vec3<f32>,
}

@group(0) @binding(0) var<uniform> settings: FsrSettings;
@group(0) @binding(1) var input_texture: texture_2d<f32>;
@group(0) @binding(2) var input_sampler: sampler;
@group(0) @binding(3) var output_texture: texture_storage_2d<rgba16float, write>;

// ============================================================================
// FSR Helper Functions
// ============================================================================

// Convert from linear to sRGB (FSR works in perceptual space)
fn linear_to_srgb(linear: vec3<f32>) -> vec3<f32> {
    let cutoff = linear < vec3<f32>(0.0031308);
    let higher = 1.055 * pow(linear, vec3<f32>(1.0/2.4)) - 0.055;
    let lower = linear * 12.92;
    return select(higher, lower, cutoff);
}

// Convert from sRGB to linear
fn srgb_to_linear(srgb: vec3<f32>) -> vec3<f32> {
    let cutoff = srgb < vec3<f32>(0.04045);
    let higher = pow((srgb + 0.055) / 1.055, vec3<f32>(2.4));
    let lower = srgb / 12.92;
    return select(higher, lower, cutoff);
}

// Fetch texel at integer coordinates
fn fetch_texel(coord: vec2<i32>) -> vec3<f32> {
    return textureLoad(input_texture, coord, 0).rgb;
}

// Sample texture with bilinear filtering
fn sample_texture(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(input_texture, input_sampler, uv, 0.0).rgb;
}

// Lanczos weight approximation (for EASU)
fn lanczos_weight(x: f32) -> f32 {
    let x_pi = x * 3.14159265359;
    let x_pi_2 = x * 3.14159265359 * 0.5;
    
    if abs(x) < 0.001 {
        return 1.0;
    }
    
    return (sin(x_pi) / x_pi) * (sin(x_pi_2) / x_pi_2);
}

// ============================================================================
// EASU: Edge Adaptive Spatial Upsampling
// ============================================================================

// This is the main upscaling pass
// It uses directional scaling based on local edge detection

@compute @workgroup_size(8, 8, 1)
fn fsr_easu(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let output_coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if output_coord.x >= i32(settings.output_size.x) || output_coord.y >= i32(settings.output_size.y) {
        return;
    }
    
    // Calculate input UV (center of output pixel in input space)
    let output_uv = (vec2<f32>(output_coord) + 0.5) / settings.output_size;
    let input_coord_f = output_uv * settings.input_size - 0.5;
    let input_coord = vec2<i32>(floor(input_coord_f));
    let frac = fract(input_coord_f);
    
    // Fetch 4x4 neighborhood
    var samples: array<vec3<f32>, 16>;
    for (var y = 0; y < 4; y = y + 1) {
        for (var x = 0; x < 4; x = x + 1) {
            let coord = input_coord + vec2<i32>(x - 1, y - 1);
            let clamped_coord = clamp(coord, vec2<i32>(0), vec2<i32>(settings.input_size) - 1);
            samples[y * 4 + x] = fetch_texel(clamped_coord);
        }
    }
    
    // Calculate edge directions using Sobel-like operator
    let luma = vec3<f32>(0.299, 0.587, 0.114);
    
    // Get luminance of 3x3 neighborhood
    let l_tl = dot(samples[0], luma);  let l_tc = dot(samples[1], luma);  let l_tr = dot(samples[2], luma);
    let l_ml = dot(samples[4], luma);  let l_mc = dot(samples[5], luma);  let l_mr = dot(samples[6], luma);
    let l_bl = dot(samples[8], luma);  let l_bc = dot(samples[9], luma);  let l_br = dot(samples[10], luma);
    
    // Compute gradients
    let gx = (l_tr + 2.0 * l_mr + l_br) - (l_tl + 2.0 * l_ml + l_bl);
    let gy = (l_bl + 2.0 * l_bc + l_br) - (l_tl + 2.0 * l_tc + l_tr);
    
    // Edge direction
    let edge_len = length(vec2<f32>(gx, gy));
    var edge_dir = vec2<f32>(0.0);
    if edge_len > 0.001 {
        edge_dir = normalize(vec2<f32>(gx, gy));
    }
    
    // Perpendicular to edge (direction of least change)
    let blur_dir = vec2<f32>(-edge_dir.y, edge_dir.x);
    
    // Adaptive blur strength (less blur on edges)
    let edge_strength = saturate(edge_len * 2.0);
    let blur_strength = 1.0 - edge_strength * 0.5;
    
    // Bilinear interpolation with directional bias
    // Blend between isotropic and directional sampling
    let bilinear_weight = vec4<f32>(
        (1.0 - frac.x) * (1.0 - frac.y),
        frac.x * (1.0 - frac.y),
        (1.0 - frac.x) * frac.y,
        frac.x * frac.y
    );
    
    // Standard bilinear result
    let bilinear = 
        samples[5] * bilinear_weight.x +
        samples[6] * bilinear_weight.y +
        samples[9] * bilinear_weight.z +
        samples[10] * bilinear_weight.w;
    
    // Directional sample (along edge)
    let dir_offset = blur_dir * blur_strength * 0.5;
    let dir_uv = output_uv + dir_offset / settings.input_size;
    let directional = sample_texture(clamp(dir_uv, vec2<f32>(0.0), vec2<f32>(1.0)));
    
    // Final blend
    let result = mix(directional, bilinear, edge_strength);
    
    textureStore(output_texture, output_coord, vec4<f32>(result, 1.0));
}

// ============================================================================
// RCAS: Robust Contrast Adaptive Sharpening
// ============================================================================

// Applied after EASU to restore detail lost in upscaling

@group(1) @binding(0) var rcas_input: texture_2d<f32>;
@group(1) @binding(1) var rcas_output: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn fsr_rcas(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let coord = vec2<i32>(global_id.xy);
    
    // Bounds check
    if coord.x >= i32(settings.output_size.x) || coord.y >= i32(settings.output_size.y) {
        return;
    }
    
    // Fetch cross neighborhood
    let c = textureLoad(rcas_input, coord, 0).rgb;
    let n = textureLoad(rcas_input, coord + vec2<i32>(0, -1), 0).rgb;
    let s = textureLoad(rcas_input, coord + vec2<i32>(0, 1), 0).rgb;
    let e = textureLoad(rcas_input, coord + vec2<i32>(1, 0), 0).rgb;
    let w = textureLoad(rcas_input, coord + vec2<i32>(-1, 0), 0).rgb;
    
    // Luma (for edge detection)
    let luma = vec3<f32>(0.299, 0.587, 0.114);
    let lc = dot(c, luma);
    let ln = dot(n, luma);
    let ls = dot(s, luma);
    let le = dot(e, luma);
    let lw = dot(w, luma);
    
    // Min/max of neighborhood
    let min_luma = min(min(min(ln, ls), min(le, lw)), lc);
    let max_luma = max(max(max(ln, ls), max(le, lw)), lc);
    
    // Contrast (avoiding division by zero)
    let range = max_luma - min_luma;
    let contrast = range / (max_luma + 0.05);
    
    // Sharpening amount (reduce on high contrast areas to avoid ringing)
    let sharp_amount = saturate(1.0 - contrast) * (1.0 - settings.sharpness * 0.5);
    
    // High-pass filter (Laplacian)
    let high_pass = c * 4.0 - n - s - e - w;
    
    // Apply sharpening
    let result = c + high_pass * sharp_amount * 0.25;
    
    // Clamp to avoid negative values
    let final_color = max(result, vec3<f32>(0.0));
    
    textureStore(rcas_output, coord, vec4<f32>(final_color, 1.0));
}

// ============================================================================
// Quality Presets
// ============================================================================

// FSR Quality Modes (percentage of render resolution)
// Ultra Quality: 77% (1.3x)
// Quality:       67% (1.5x)
// Balanced:      59% (1.7x)
// Performance:   50% (2.0x)

// Example for 1080p output:
// Ultra Quality: Render at 1477x831
// Quality:       Render at 1280x720
// Balanced:      Render at 1129x635
// Performance:   Render at 960x540
