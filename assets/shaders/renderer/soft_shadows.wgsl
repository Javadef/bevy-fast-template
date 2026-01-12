// Percentage-Closer Soft Shadows (PCSS)
// Soft shadows with contact hardening

// Include in your main lighting shader via #import

const PI: f32 = 3.14159265359;

// Poisson disk samples for shadow filtering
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

const POISSON_DISK_32: array<vec2<f32>, 32> = array<vec2<f32>, 32>(
    vec2(-0.975402, -0.0711386),
    vec2(-0.920347, -0.41142),
    vec2(-0.883908, 0.217872),
    vec2(-0.884518, 0.568041),
    vec2(-0.811945, 0.90521),
    vec2(-0.792474, -0.779962),
    vec2(-0.614856, 0.386578),
    vec2(-0.580859, -0.208777),
    vec2(-0.53795, 0.716666),
    vec2(-0.515427, 0.0899991),
    vec2(-0.454634, -0.707938),
    vec2(-0.420942, 0.991272),
    vec2(-0.261147, 0.588488),
    vec2(-0.## 211219, 0.114841),
    vec2(-0.146336, -0.259194),
    vec2(-0.139439, -0.888668),
    vec2(0.0116886, 0.326395),
    vec2(0.0380566, 0.625477),
    vec2(0.0## 625310, -0.50335),
    vec2(0.125895, 0.0150326),
    vec2(0.169756, -0.040088),
    vec2(0.24## 656, 0.343532),
    vec2(0.294## 096, -0.215628),
    vec2(0.30## 7957, 0.919558),
    vec2(0.344## 6, -0.619791),
    vec2(0.4## 01462, 0.118026),
    vec2(0.4## 30311, 0.696305),
    vec2(0.57## 7101, -0.395072),
    vec2(0.62## 4817, 0.458026),
    vec2(0.72## 3658, -0.071117),
    vec2(0.80## 9857, 0.240963),
    vec2(0.91## 9299, -0.352634)
);

struct SoftShadowParams {
    light_size: f32,
    blocker_samples: u32,
    pcf_samples: u32,
    max_penumbra: f32,
    bias: f32,
    normal_bias: f32,
    contact_hardening: u32,
    _padding: f32,
}

// Rotate sample around origin
fn rotate_sample(sample: vec2<f32>, rotation: f32) -> vec2<f32> {
    let s = sin(rotation);
    let c = cos(rotation);
    return vec2(sample.x * c - sample.y * s, sample.x * s + sample.y * c);
}

// Step 1: Find average blocker depth
fn find_blocker_depth(
    shadow_map: texture_depth_2d,
    shadow_sampler: sampler_comparison,
    uv: vec2<f32>,
    receiver_depth: f32,
    search_radius: f32,
    rotation: f32,
    samples: u32
) -> vec2<f32> {  // Returns (avg_blocker_depth, num_blockers)
    var blocker_sum = 0.0;
    var num_blockers = 0.0;
    
    for (var i = 0u; i < min(samples, 16u); i++) {
        let offset = rotate_sample(POISSON_DISK_16[i], rotation) * search_radius;
        let sample_uv = uv + offset;
        let sample_depth = textureSampleLevel(shadow_map, shadow_sampler, sample_uv, receiver_depth, 0.0);
        
        if sample_depth < receiver_depth {
            blocker_sum += sample_depth;
            num_blockers += 1.0;
        }
    }
    
    if num_blockers > 0.0 {
        return vec2(blocker_sum / num_blockers, num_blockers);
    }
    return vec2(-1.0, 0.0);
}

// Step 2: Estimate penumbra width based on blocker distance
fn estimate_penumbra(
    receiver_depth: f32,
    blocker_depth: f32,
    light_size: f32
) -> f32 {
    // Penumbra is proportional to (receiver - blocker) / blocker
    let penumbra = (receiver_depth - blocker_depth) * light_size / blocker_depth;
    return penumbra;
}

// Step 3: PCF filtering with estimated penumbra
fn pcf_filter(
    shadow_map: texture_depth_2d,
    shadow_sampler: sampler_comparison,
    uv: vec2<f32>,
    receiver_depth: f32,
    filter_radius: f32,
    rotation: f32,
    samples: u32
) -> f32 {
    var shadow = 0.0;
    
    for (var i = 0u; i < min(samples, 32u); i++) {
        let offset = rotate_sample(POISSON_DISK_32[i], rotation) * filter_radius;
        let sample_uv = uv + offset;
        shadow += textureSampleCompareLevel(shadow_map, shadow_sampler, sample_uv, receiver_depth, 0.0);
    }
    
    return shadow / f32(min(samples, 32u));
}

// Main PCSS function
fn soft_shadow_pcss(
    shadow_map: texture_depth_2d,
    shadow_sampler: sampler_comparison,
    shadow_coord: vec3<f32>,
    params: SoftShadowParams,
    noise: f32
) -> f32 {
    let uv = shadow_coord.xy;
    let receiver_depth = shadow_coord.z - params.bias;
    let rotation = noise * PI * 2.0;
    
    // Step 1: Blocker search
    let search_radius = params.light_size * 0.5;
    let blocker_info = find_blocker_depth(
        shadow_map, shadow_sampler, uv, receiver_depth, 
        search_radius, rotation, params.blocker_samples
    );
    
    // No blockers found = fully lit
    if blocker_info.x < 0.0 {
        return 1.0;
    }
    
    // Step 2: Penumbra estimation
    var penumbra = params.light_size;
    if params.contact_hardening > 0u {
        penumbra = estimate_penumbra(receiver_depth, blocker_info.x, params.light_size);
        penumbra = clamp(penumbra, 0.001, params.max_penumbra);
    }
    
    // Step 3: PCF with variable filter size
    let shadow = pcf_filter(
        shadow_map, shadow_sampler, uv, receiver_depth,
        penumbra, rotation, params.pcf_samples
    );
    
    return shadow;
}

// Simpler soft shadow without contact hardening (faster)
fn soft_shadow_simple(
    shadow_map: texture_depth_2d,
    shadow_sampler: sampler_comparison,
    shadow_coord: vec3<f32>,
    filter_radius: f32,
    noise: f32,
    samples: u32
) -> f32 {
    let uv = shadow_coord.xy;
    let depth = shadow_coord.z;
    let rotation = noise * PI * 2.0;
    
    return pcf_filter(shadow_map, shadow_sampler, uv, depth, filter_radius, rotation, samples);
}
