// Arcane-style Stylized PBR Shader
// Cel shading, rim lighting, subsurface scattering, soft edges

#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::view

struct StylizedMaterialUniform {
    base_color: vec4<f32>,
    style_params: vec4<f32>,   // cel_bands, rim_power, rim_intensity, sss_intensity
    sss_params: vec4<f32>,     // sss_r, sss_g, sss_b, ao_strength
    outline_params: vec4<f32>, // outline_thickness, outline_threshold, saturation, unused
};

@group(2) @binding(0) var<uniform> material: StylizedMaterialUniform;

// Soft step for smooth transitions
fn soft_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

// Cel shading with hard band transitions (more cartoon-like)
fn cel_shade(n_dot_l: f32, bands: f32) -> f32 {
    let stepped = floor(n_dot_l * bands + 0.5) / bands;
    return clamp(stepped, 0.0, 1.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(in.world_normal);
    let world_pos = in.world_position.xyz;
    
    // View direction
    let camera_pos = view.world_position.xyz;
    let view_dir = normalize(camera_pos - world_pos);
    
    // Sun direction (main light)
    let light_dir = normalize(vec3<f32>(0.4, 0.8, 0.4));
    let light_color = vec3<f32>(1.0, 0.95, 0.9);
    
    // Fill light from opposite
    let fill_dir = normalize(vec3<f32>(-0.3, 0.4, -0.5));
    let fill_color = vec3<f32>(0.5, 0.6, 0.9) * 0.35;
    
    // Lighting calculations
    let n_dot_l = dot(normal, light_dir);
    let n_dot_v = max(dot(normal, view_dir), 0.0);
    let n_dot_fill = max(dot(normal, fill_dir), 0.0);
    
    // Extract material parameters
    let base_color = material.base_color.rgb;
    let cel_bands = material.style_params.x;
    let rim_power = material.style_params.y;
    let rim_intensity = material.style_params.z;
    let sss_intensity = material.style_params.w;
    let sss_color = material.sss_params.xyz;
    let ao_strength = material.sss_params.w;
    let outline_strength = material.outline_params.x;
    let saturation_boost = material.outline_params.z;
    
    // Cel-shaded lighting with stronger contrast
    let main_light = cel_shade(max(n_dot_l, 0.0), cel_bands);
    let shadow_factor = smoothstep(0.0, 0.1, n_dot_l); // Hard shadow edge
    let fill_light = cel_shade(n_dot_fill, max(cel_bands - 1.0, 2.0)) * 0.4;
    
    // Subsurface scattering (stronger glow on shadow edges)
    let sss_wrap = pow(max(0.0, 0.5 - n_dot_l * 0.5), 1.5);
    let sss_fresnel = pow(1.0 - n_dot_v, 2.0);
    let sss = sss_wrap * sss_intensity * 2.0 + sss_fresnel * sss_intensity * 0.5;
    
    // Rim lighting (more pronounced)
    let rim = pow(1.0 - n_dot_v, rim_power) * rim_intensity * 1.5;
    let rim_light_facing = max(0.0, dot(reflect(-view_dir, normal), light_dir));
    let rim_col = mix(light_color, vec3<f32>(1.0, 0.8, 0.6), 0.5) * (0.5 + rim_light_facing * 0.5);
    
    // Simple ambient occlusion (height-based)
    let height_ao = clamp(world_pos.y * 0.25 + 0.6, 0.3, 1.0);
    let ao = mix(1.0, height_ao, ao_strength);
    
    // Edge darkening (soft outline)
    let edge = pow(1.0 - n_dot_v, 6.0) * outline_strength;
    
    // Combine lighting with stronger color
    let ambient = vec3<f32>(0.08, 0.10, 0.18); // Darker ambient for contrast
    var final_color = base_color * ambient * ao;
    final_color += base_color * light_color * main_light * shadow_factor * ao;
    final_color += base_color * fill_color * fill_light;
    final_color += sss_color * sss * 1.5;  // Stronger SSS
    final_color += rim_col * rim;
    
    // Apply edge darkening (stronger)
    final_color *= (1.0 - edge * 0.7);
    
    // Saturation boost
    let luminance = dot(final_color, vec3<f32>(0.299, 0.587, 0.114));
    final_color = mix(vec3<f32>(luminance), final_color, saturation_boost);
    
    // Soft tone mapping
    final_color = final_color / (final_color + vec3<f32>(0.8));
    
    return vec4<f32>(final_color, material.base_color.a);
}
