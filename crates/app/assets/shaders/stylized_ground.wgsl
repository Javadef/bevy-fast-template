// Stylized Ground Shader - Tiny Glade inspired grass texture
// Generates procedural stylized grass patterns with blade detail

#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

// Hash functions for noise
fn hash(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453);
}

fn hash2(p: vec2<f32>) -> vec2<f32> {
    let n = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(n) * 43758.5453);
}

// 2D noise
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    
    let u = f * f * (3.0 - 2.0 * f);
    
    return mix(a, b, u.x) + (c - a) * u.y * (1.0 - u.x) + (d - b) * u.x * u.y;
}

// Fractional Brownian Motion - layered noise
fn fbm(p: vec2<f32>) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var frequency = 1.0;
    var pos = p;
    
    for (var i = 0; i < 5; i++) {
        value += amplitude * noise(pos * frequency);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    return value;
}

// Grass blade pattern - creates visible blade-like streaks
fn grass_blades(uv: vec2<f32>) -> f32 {
    let scale = 8.0;
    let p = uv * scale;
    
    // Create directional streaks for grass blades
    let angle = noise(floor(p) * 0.5) * 0.5 - 0.25;  // Slight random angles
    let rotated = vec2<f32>(
        p.x * cos(angle) - p.y * sin(angle),
        p.x * sin(angle) + p.y * cos(angle)
    );
    
    // Vertical blade pattern
    let blade = sin(rotated.x * 25.0 + noise(p * 2.0) * 3.0) * 0.5 + 0.5;
    let blade_variation = noise(p * 4.0);
    
    return blade * 0.4 + blade_variation * 0.6;
}

// Clump pattern - grass grows in patches
fn grass_clumps(uv: vec2<f32>) -> f32 {
    let p = uv * 1.5;
    let clump = fbm(p * 2.0);
    let detail = fbm(p * 5.0 + vec2<f32>(50.0, 30.0));
    return clump * 0.6 + detail * 0.4;
}

// Combined grass pattern
fn grass_pattern(uv: vec2<f32>, scale: f32) -> f32 {
    let p = uv * scale;
    
    // Multiple layers for rich grass texture
    let base = fbm(p * 3.0);
    let detail = fbm(p * 8.0 + vec2<f32>(100.0, 50.0));
    let fine = noise(p * 20.0);
    let blades = grass_blades(uv);
    let clumps = grass_clumps(uv);
    
    // Combine all patterns
    return base * 0.3 + detail * 0.25 + fine * 0.1 + blades * 0.2 + clumps * 0.15;
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    
    // World position for tiling
    let world_pos = in.world_position.xz;
    
    // Scale for grass detail
    let scale = 1.5;
    
    // Generate grass patterns
    let grass = grass_pattern(world_pos, scale);
    let blade_detail = grass_blades(world_pos * 0.8);
    
    // Tiny Glade style colors - warm, soft, painterly greens
    let grass_shadow = vec3<f32>(0.22, 0.38, 0.18);   // Cool shadow green
    let grass_dark = vec3<f32>(0.35, 0.50, 0.25);     // Deep meadow
    let grass_mid = vec3<f32>(0.50, 0.62, 0.32);      // Mid grass  
    let grass_light = vec3<f32>(0.65, 0.72, 0.40);    // Sunlit grass
    let grass_highlight = vec3<f32>(0.75, 0.78, 0.45); // Warm highlights
    
    // 5-color gradient based on noise for painterly look
    var grass_color: vec3<f32>;
    if grass < 0.2 {
        grass_color = mix(grass_shadow, grass_dark, grass / 0.2);
    } else if grass < 0.4 {
        grass_color = mix(grass_dark, grass_mid, (grass - 0.2) / 0.2);
    } else if grass < 0.65 {
        grass_color = mix(grass_mid, grass_light, (grass - 0.4) / 0.25);
    } else {
        grass_color = mix(grass_light, grass_highlight, (grass - 0.65) / 0.35);
    }
    
    // Add blade-based color variation (darker in valleys, lighter on tips)
    let blade_tint = mix(grass_shadow, grass_highlight, blade_detail) * 0.15;
    grass_color = grass_color + blade_tint - vec3<f32>(0.075);
    
    // Subtle warm/cool variation across the field
    let pos_variation = sin(world_pos.x * 0.3) * cos(world_pos.y * 0.4);
    let warm_shift = vec3<f32>(0.04, 0.02, -0.03) * pos_variation;
    grass_color = grass_color + warm_shift;
    
    // Tiny flower/clover hints (very subtle)
    let flower_noise = noise(world_pos * 12.0);
    if flower_noise > 0.92 {
        let flower_color = vec3<f32>(0.85, 0.80, 0.50);  // Tiny yellow flowers
        grass_color = mix(grass_color, flower_color, (flower_noise - 0.92) * 8.0);
    } else if flower_noise < 0.08 {
        let clover_color = vec3<f32>(0.30, 0.55, 0.30);  // Darker clover patches
        grass_color = mix(grass_color, clover_color, (0.08 - flower_noise) * 4.0);
    }
    
    // Apply base color to PBR
    pbr_input.material.base_color = vec4<f32>(grass_color, 1.0);
    
    // Standard PBR lighting
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    
    // Soft stylized post-processing
    var rgb = out.color.rgb;
    
    // Very subtle cel-shading (softer than objects)
    let luminance = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    let bands = 6.0;  // More bands = smoother gradient
    let quantized = floor(luminance * bands + 0.5) / bands;
    let blend_factor = 0.15;  // Subtle banding
    rgb = mix(rgb, rgb * (quantized / max(luminance, 0.001)), blend_factor);
    
    // Warm saturation boost
    let gray = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    rgb = mix(vec3<f32>(gray), rgb, 1.2);
    
    // Lift shadows slightly (makes them less harsh)
    rgb = rgb + vec3<f32>(0.02, 0.025, 0.015) * (1.0 - luminance);
    
    out.color = vec4<f32>(rgb, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    
    return out;
}
