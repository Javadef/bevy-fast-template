// Stylized PBR shader for Tiny Glade-style rendering
#import bevy_pbr::{
    mesh_view_bindings::globals,
    forward_io::VertexOutput,
}

@group(2) @binding(0) var<uniform> material_color: vec4<f32>;
@group(2) @binding(1) var<uniform> style_params: vec4<f32>; // x: cel_steps, y: rim_power, z: unused, w: unused

@fragment
fn fragment(
    mesh: VertexOutput,
) -> @location(0) vec4<f32> {
    let normal = normalize(mesh.world_normal);
    let view_dir = normalize(mesh.world_position.xyz);
    
    // Simple directional light from above
    let light_dir = normalize(vec3<f32>(0.5, 1.0, 0.3));
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    
    // Cel shading / stepped lighting
    let cel_steps = material_color.w; // Use alpha channel for cel steps
    let cel_lighting = floor(n_dot_l * cel_steps) / cel_steps;
    
    // Rim lighting for stylized look
    let rim = 1.0 - max(dot(normal, -view_dir), 0.0);
    let rim_intensity = pow(rim, style_params.y) * 0.3;
    
    // Combine lighting
    let ambient = 0.3;
    let final_lighting = ambient + cel_lighting * 0.7 + rim_intensity;
    
    return vec4<f32>(material_color.rgb * final_lighting, 1.0);
}
