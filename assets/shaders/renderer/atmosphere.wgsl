// Atmospheric Effects
// Distance fog, height fog, and procedural sky

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var color_texture: texture_2d<f32>;
@group(0) @binding(1) var depth_texture: texture_2d<f32>;
@group(0) @binding(2) var texture_sampler: sampler;

struct AtmosphereUniforms {
    // Fog
    fog_color: vec3<f32>,
    fog_start: f32,
    fog_end: f32,
    fog_density: f32,
    fog_enabled: u32,
    
    // Height fog
    height_fog_base: f32,
    height_fog_falloff: f32,
    height_fog_enabled: u32,
    
    // Sky
    sky_zenith: vec3<f32>,
    _pad1: f32,
    sky_horizon: vec3<f32>,
    _pad2: f32,
    ground_color: vec3<f32>,
    _pad3: f32,
    
    // Sun
    sun_dir: vec3<f32>,
    sun_size: f32,
    sun_color: vec3<f32>,
    sun_halo: f32,
    
    // Camera
    camera_pos: vec3<f32>,
    _pad4: f32,
    inv_view_proj: mat4x4<f32>,
}

@group(0) @binding(3) var<uniform> atmo: AtmosphereUniforms;

// Reconstruct world position from depth
fn get_world_position(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec4(uv * 2.0 - 1.0, depth, 1.0);
    var world_pos = atmo.inv_view_proj * ndc;
    world_pos /= world_pos.w;
    return world_pos.xyz;
}

// Calculate sky color for a view direction
fn sample_sky(dir: vec3<f32>) -> vec3<f32> {
    // Vertical gradient
    let y = dir.y;
    
    var sky_color: vec3<f32>;
    if y >= 0.0 {
        // Above horizon: zenith to horizon blend
        let t = sqrt(y); // Bias toward horizon
        sky_color = mix(atmo.sky_horizon, atmo.sky_zenith, t);
    } else {
        // Below horizon: horizon to ground blend
        let t = sqrt(-y);
        sky_color = mix(atmo.sky_horizon, atmo.ground_color, t);
    }
    
    // Sun disk
    let sun_dot = max(0.0, dot(dir, atmo.sun_dir));
    let sun_disk_edge = 1.0 - atmo.sun_size;
    
    if sun_dot > sun_disk_edge {
        let sun_factor = smoothstep(sun_disk_edge, 1.0, sun_dot);
        sky_color = mix(sky_color, atmo.sun_color, sun_factor);
    }
    
    // Sun halo/glow
    let halo = pow(sun_dot, 8.0) * atmo.sun_halo;
    sky_color += atmo.sun_color * halo;
    
    // Horizon glow near sun
    let horizon_glow = pow(max(0.0, 1.0 - abs(y)), 4.0) * pow(sun_dot, 2.0) * 0.3;
    sky_color += atmo.sun_color * horizon_glow;
    
    return sky_color;
}

// Calculate fog factor
fn calculate_fog(world_pos: vec3<f32>) -> f32 {
    var fog = 0.0;
    
    // Distance fog
    if atmo.fog_enabled > 0u {
        let distance = length(world_pos - atmo.camera_pos);
        let dist_factor = (distance - atmo.fog_start) / (atmo.fog_end - atmo.fog_start);
        fog = clamp(pow(dist_factor, atmo.fog_density), 0.0, 1.0);
    }
    
    // Height fog (adds to distance fog)
    if atmo.height_fog_enabled > 0u {
        let height = world_pos.y;
        let height_factor = exp(-(height - atmo.height_fog_base) * atmo.height_fog_falloff);
        fog = max(fog, clamp(height_factor, 0.0, 0.8));
    }
    
    return fog;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let scene_color = textureSample(color_texture, texture_sampler, uv);
    let depth = textureSample(depth_texture, texture_sampler, uv).r;
    
    // Calculate view ray for sky
    let world_pos = get_world_position(uv, depth);
    let view_dir = normalize(world_pos - atmo.camera_pos);
    
    // Sky (for far depth)
    if depth >= 0.9999 {
        let sky = sample_sky(view_dir);
        return vec4(sky, 1.0);
    }
    
    // Calculate fog
    let fog_amount = calculate_fog(world_pos);
    
    // Fog color based on view direction (sky-colored fog)
    let fog_sky_color = sample_sky(view_dir * vec3(1.0, 0.0, 1.0)); // Flatten to horizon
    let fog_color = mix(atmo.fog_color, fog_sky_color, 0.3);
    
    // Apply fog
    let final_color = mix(scene_color.rgb, fog_color, fog_amount);
    
    return vec4(final_color, scene_color.a);
}
