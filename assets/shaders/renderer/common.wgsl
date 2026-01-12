// Common shader utilities
// Shared math, noise, and helper functions

// ============================================================================
// CONSTANTS
// ============================================================================

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;
const INV_PI: f32 = 0.31830988618;
const EPSILON: f32 = 0.0001;

// ============================================================================
// MATH UTILITIES
// ============================================================================

fn saturate(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn saturate3(v: vec3<f32>) -> vec3<f32> {
    return clamp(v, vec3(0.0), vec3(1.0));
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * t;
}

fn lerp_vec3(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> {
    return a + (b - a) * t;
}

fn smoothstep_manual(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = saturate((x - edge0) / (edge1 - edge0));
    return t * t * (3.0 - 2.0 * t);
}

fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    return out_min + (value - in_min) * (out_max - out_min) / (in_max - in_min);
}

// ============================================================================
// NOISE FUNCTIONS
// ============================================================================

// Simple hash function
fn hash11(p: f32) -> f32 {
    var p3 = fract(p * 0.1031);
    p3 += dot(vec3(p3), vec3(p3 + 33.33));
    return fract((p3 + p3) * p3);
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    var p3 = fract(vec3(p.x, p.y, p.x) * vec3(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.xx + p3.yz) * p3.zy);
}

fn hash31(p: vec3<f32>) -> f32 {
    var p3 = fract(p * 0.1031);
    p3 += dot(p3, p3.zyx + 31.32);
    return fract((p3.x + p3.y) * p3.z);
}

fn hash33(p: vec3<f32>) -> vec3<f32> {
    var p3 = fract(p * vec3(0.1031, 0.1030, 0.0973));
    p3 += dot(p3, p3.yxz + 33.33);
    return fract((p3.xxy + p3.yxx) * p3.zyx);
}

// Value noise
fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    
    let a = hash21(i);
    let b = hash21(i + vec2(1.0, 0.0));
    let c = hash21(i + vec2(0.0, 1.0));
    let d = hash21(i + vec2(1.0, 1.0));
    
    let u = f * f * (3.0 - 2.0 * f);
    
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// Gradient noise (Perlin-like)
fn gradient_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    
    let u = f * f * (3.0 - 2.0 * f);
    
    let a = dot(hash22(i) * 2.0 - 1.0, f);
    let b = dot(hash22(i + vec2(1.0, 0.0)) * 2.0 - 1.0, f - vec2(1.0, 0.0));
    let c = dot(hash22(i + vec2(0.0, 1.0)) * 2.0 - 1.0, f - vec2(0.0, 1.0));
    let d = dot(hash22(i + vec2(1.0, 1.0)) * 2.0 - 1.0, f - vec2(1.0, 1.0));
    
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y) * 0.5 + 0.5;
}

// FBM (Fractal Brownian Motion)
fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var frequency = 1.0;
    var pos = p;
    
    for (var i = 0; i < octaves; i++) {
        value += amplitude * value_noise(pos * frequency);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    
    return value;
}

// ============================================================================
// COLOR UTILITIES
// ============================================================================

fn luminance(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3(0.299, 0.587, 0.114));
}

fn luminance_srgb(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3(0.2126, 0.7152, 0.0722));
}

fn srgb_to_linear(srgb: vec3<f32>) -> vec3<f32> {
    let cutoff = step(srgb, vec3(0.04045));
    let linear_low = srgb / 12.92;
    let linear_high = pow((srgb + 0.055) / 1.055, vec3(2.4));
    return mix(linear_high, linear_low, cutoff);
}

fn linear_to_srgb(linear: vec3<f32>) -> vec3<f32> {
    let cutoff = step(linear, vec3(0.0031308));
    let srgb_low = linear * 12.92;
    let srgb_high = 1.055 * pow(linear, vec3(1.0 / 2.4)) - 0.055;
    return mix(srgb_high, srgb_low, cutoff);
}

fn adjust_saturation(color: vec3<f32>, saturation: f32) -> vec3<f32> {
    let lum = luminance(color);
    return mix(vec3(lum), color, saturation);
}

fn adjust_contrast(color: vec3<f32>, contrast: f32) -> vec3<f32> {
    return (color - 0.5) * contrast + 0.5;
}

// ============================================================================
// SPACE CONVERSIONS
// ============================================================================

// Reconstruct view-space position from depth
fn reconstruct_position_vs(uv: vec2<f32>, depth: f32, inv_projection: mat4x4<f32>) -> vec3<f32> {
    let ndc = vec4(uv * 2.0 - 1.0, depth, 1.0);
    var view_pos = inv_projection * ndc;
    view_pos /= view_pos.w;
    return view_pos.xyz;
}

// Reconstruct world-space position from depth
fn reconstruct_position_ws(uv: vec2<f32>, depth: f32, inv_view_proj: mat4x4<f32>) -> vec3<f32> {
    let ndc = vec4(uv * 2.0 - 1.0, depth, 1.0);
    var world_pos = inv_view_proj * ndc;
    world_pos /= world_pos.w;
    return world_pos.xyz;
}

// Convert depth buffer value to linear depth
fn linearize_depth(depth: f32, near: f32, far: f32) -> f32 {
    return near * far / (far - depth * (far - near));
}

// ============================================================================
// SAMPLING PATTERNS
// ============================================================================

// Poisson disk for shadow/SSAO sampling (16 samples)
const POISSON_DISK_16: array<vec2<f32>, 16> = array<vec2<f32>, 16>(
    vec2(-0.94201624, -0.39906216),
    vec2(0.94558609, -0.76890725),
    vec2(-0.094184101, -0.92938870),
    vec2(0.34495938, 0.29387760),
    vec2(-0.91588581, 0.45771432),
    vec2(-0.81544232, -0.87912464),
    vec2(-0.38277543, 0.27676845),
    vec2(0.97484398, 0.75648379),
    vec2(0.44323325, -0.97511554),
    vec2(0.53742981, -0.47373420),
    vec2(-0.26496911, -0.41893023),
    vec2(0.79197514, 0.19090188),
    vec2(-0.24188840, 0.99706507),
    vec2(-0.81409955, 0.91437590),
    vec2(0.19984126, 0.78641367),
    vec2(0.14383161, -0.14100790)
);

// Hemisphere samples for SSAO (cosine weighted)
fn cosine_hemisphere_sample(u: vec2<f32>) -> vec3<f32> {
    let phi = TAU * u.x;
    let cos_theta = sqrt(1.0 - u.y);
    let sin_theta = sqrt(u.y);
    
    return vec3(
        sin_theta * cos(phi),
        sin_theta * sin(phi),
        cos_theta
    );
}

// Rotate 2D vector
fn rotate_2d(v: vec2<f32>, angle: f32) -> vec2<f32> {
    let s = sin(angle);
    let c = cos(angle);
    return vec2(v.x * c - v.y * s, v.x * s + v.y * c);
}

// ============================================================================
// EDGE DETECTION
// ============================================================================

// Sobel edge detection
fn sobel_edge(
    tl: f32, tc: f32, tr: f32,
    ml: f32, mc: f32, mr: f32,
    bl: f32, bc: f32, br: f32
) -> vec2<f32> {
    let gx = -1.0 * tl + 1.0 * tr
           + -2.0 * ml + 2.0 * mr
           + -1.0 * bl + 1.0 * br;
           
    let gy = -1.0 * tl - 2.0 * tc - 1.0 * tr
           +  1.0 * bl + 2.0 * bc + 1.0 * br;
           
    return vec2(gx, gy);
}

fn sobel_magnitude(gradient: vec2<f32>) -> f32 {
    return length(gradient);
}
