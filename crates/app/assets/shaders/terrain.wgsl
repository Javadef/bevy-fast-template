// Terrain shader with procedural details
#import bevy_pbr::{
    mesh_view_bindings::globals,
    forward_io::VertexOutput,
}

@group(2) @binding(0) var<uniform> grass_color: vec4<f32>;
@group(2) @binding(1) var<uniform> dirt_color: vec4<f32>;

// Simple noise function for texture variation
fn hash(p: vec2<f32>) -> f32 {
    let p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    let p3_dot = dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
    return fract((p3.x + p3.y + p3.z) * p3_dot);
}

@fragment
fn fragment(
    mesh: VertexOutput,
) -> @location(0) vec4<f32> {
    let world_pos = mesh.world_position.xyz;
    let normal = normalize(mesh.world_normal);
    
    // Slope-based grass/dirt blending
    let slope = 1.0 - normal.y;
    let grass_amount = 1.0 - smoothstep(0.3, 0.7, slope);
    
    // Add noise variation
    let noise = hash(world_pos.xz * 5.0);
    let color = mix(dirt_color.rgb, grass_color.rgb, grass_amount * (0.8 + noise * 0.2));
    
    // Simple lighting
    let light_dir = normalize(vec3<f32>(0.5, 1.0, 0.3));
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    let lighting = 0.4 + n_dot_l * 0.6;
    
    return vec4<f32>(color * lighting, 1.0);
}
