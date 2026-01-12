// Stylized Ground Shader - Procedural grass with Tiny Glade style
// Extends StandardMaterial with procedural grass colors and patterns

#import bevy_pbr::{
    pbr_types,
    pbr_functions::alpha_discard,
    pbr_fragment::pbr_input_from_standard_material,
}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
}
#endif

// Noise functions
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

fn fbm(p: vec2<f32>) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var pos = p;
    
    for (var i = 0; i < 4; i++) {
        value += amplitude * value_noise(pos);
        amplitude *= 0.5;
        pos *= 2.0;
    }
    return value;
}

// Voronoi for grass clumps
fn voronoi(p: vec2<f32>) -> vec2<f32> {
    let n = floor(p);
    let f = fract(p);
    
    var min_dist = 8.0;
    var min_point = vec2(0.0);
    
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let g = vec2(f32(i), f32(j));
            let o = hash22(n + g);
            let r = g + o - f;
            let d = dot(r, r);
            
            if d < min_dist {
                min_dist = d;
                min_point = r;
            }
        }
    }
    
    return vec2(sqrt(min_dist), length(min_point));
}

@fragment
fn fragment(
#ifdef MESHLET_MESH_MATERIAL_PASS
    @builtin(position) frag_coord: vec4<f32>,
#else
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
#endif
) -> FragmentOutput {
#ifdef MESHLET_MESH_MATERIAL_PASS
    let in = resolve_vertex_output(frag_coord);
    let is_front = true;
#endif

    // Get standard PBR input
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
    var out: FragmentOutput;
    
    // World position for procedural texturing
    let world_pos = in.world_position.xyz;
    let uv = world_pos.xz;
    
    // === GRASS COLOR PALETTE (Tiny Glade style) ===
    let grass_light = vec3(0.45, 0.65, 0.25);    // Bright spring green
    let grass_mid = vec3(0.30, 0.50, 0.18);      // Medium grass
    let grass_dark = vec3(0.20, 0.38, 0.12);     // Shadowed grass
    let grass_yellow = vec3(0.55, 0.58, 0.22);   // Dry grass highlights
    let dirt_color = vec3(0.45, 0.35, 0.25);     // Exposed dirt
    
    // === PROCEDURAL GRASS PATTERNS ===
    
    // Large-scale color variation (meadow patches)
    let large_noise = fbm(uv * 0.15);
    
    // Medium grass clumps
    let medium_noise = fbm(uv * 0.5);
    
    // Fine grass detail
    let fine_noise = value_noise(uv * 8.0);
    
    // Voronoi for grass tufts
    let tuft = voronoi(uv * 3.0);
    let tuft_edge = smoothstep(0.0, 0.3, tuft.x);
    
    // Mix grass colors based on noise
    var grass_color = mix(grass_dark, grass_mid, large_noise);
    grass_color = mix(grass_color, grass_light, medium_noise * 0.6);
    grass_color = mix(grass_color, grass_yellow, fine_noise * 0.15);
    
    // Add tuft variation
    grass_color = mix(grass_color * 0.85, grass_color * 1.1, tuft_edge);
    
    // Rare dirt patches
    let dirt_noise = fbm(uv * 0.3 + 100.0);
    let dirt_mask = smoothstep(0.7, 0.75, dirt_noise);
    grass_color = mix(grass_color, dirt_color, dirt_mask * 0.4);
    
    // Apply to base color
    pbr_input.material.base_color = vec4(grass_color, 1.0);
    
    // Compute PBR lighting
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
        
        // === STYLIZATION ===
        var rgb = out.color.rgb;
        let a = out.color.a;
        
        // Subtle cel-shading (2-3 bands, not harsh)
        let luminance = dot(rgb, vec3(0.299, 0.587, 0.114));
        let cel_bands = 4.0;
        let quantized_lum = floor(luminance * cel_bands + 0.5) / cel_bands;
        let intensity_scale = max(quantized_lum / max(luminance, 0.001), 0.5);
        rgb *= mix(1.0, intensity_scale, 0.4); // Partial cel-shading
        
        // Warm highlight on grass tips
        let n_dot_up = max(0.0, pbr_input.N.y);
        let tip_highlight = pow(n_dot_up, 4.0) * 0.1;
        rgb += vec3(0.1, 0.08, 0.0) * tip_highlight;
        
        // Saturation boost for that vibrant Tiny Glade look
        let lum = dot(rgb, vec3(0.299, 0.587, 0.114));
        rgb = mix(vec3(lum), rgb, 1.2);
        
        out.color = vec4(rgb, a);
    } else {
        out.color = pbr_input.material.base_color;
    }
    
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
