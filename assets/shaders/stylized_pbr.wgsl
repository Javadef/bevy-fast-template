// Stylized PBR built on top of Bevy's StandardMaterial fragment.
// Keeps real lights + shadow maps, then applies toon/rim/SSS stylization.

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

#ifdef MESHLET_MESH_MATERIAL_PASS
#import bevy_pbr::meshlet_visibility_buffer_resolve::resolve_vertex_output
#endif

#ifdef OIT_ENABLED
#import bevy_core_pipeline::oit::oit_draw
#endif // OIT_ENABLED

// --- Extension uniform (matches Rust StylizedParams) ---
struct StylizedParams {
    style_params: vec4<f32>,   // cel_bands, rim_power, rim_intensity, sss_intensity
    sss_params: vec4<f32>,     // sss_r, sss_g, sss_b, ao_strength
    outline_params: vec4<f32>, // edge_strength, unused, saturation, unused
};

@group(2) @binding(100) var<uniform> stylized: StylizedParams;

fn luminance(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
}

fn quantize(x: f32, steps: f32) -> f32 {
    let s = max(steps, 1.0);
    return clamp(floor(x * s + 0.5) / s, 0.0, 1.0);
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

#ifdef VISIBILITY_RANGE_DITHER
    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);
#endif

    // Standard PBR input (includes normals, view dir, material properties, etc.)
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // alpha discard
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

#ifdef PREPASS_PIPELINE
    // Deferred/prepass path: write gbuffer as usual.
    // (Stylization is applied in forward mode below.)
    let out = deferred_output(in, pbr_input);
#else
    var out: FragmentOutput;

    // Compute regular PBR lighting (includes real light sources + shadow maps)
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);

        let a = out.color.a;
        var rgb = out.color.rgb;

        // --- Stylization on top of lit color ---
        let cel_bands = stylized.style_params.x;
        let rim_power = max(stylized.style_params.y, 0.01);
        let rim_intensity = stylized.style_params.z;
        let sss_intensity = stylized.style_params.w;
        let sss_color = stylized.sss_params.xyz;
        let ao_strength = stylized.sss_params.w;
        let edge_strength = stylized.outline_params.x;
        let saturation = stylized.outline_params.z;

        // Toon quantization based on luminance (preserves shadowing)
        let l = max(luminance(rgb), 1e-4);
        let q = quantize(l, cel_bands);
        let intensity_scale = q / l;
        rgb *= intensity_scale;

        // Fake AO: slightly darken from normal upness (helps contact feel)
        let up = clamp(pbr_input.N.y * 0.5 + 0.5, 0.2, 1.0);
        let ao = mix(1.0, up, ao_strength);
        rgb *= mix(1.0, ao, ao_strength);

        // Rim lighting
        let ndotv = clamp(dot(pbr_input.N, pbr_input.V), 0.0, 1.0);
        let rim = pow(1.0 - ndotv, rim_power) * rim_intensity;
        rgb += rim * vec3<f32>(1.0, 0.9, 0.75);

        // SSS-like color bleeding in darker areas
        let shadowish = 1.0 - q;
        rgb += sss_color * (shadowish * sss_intensity);

        // Soft edge darkening
        let edge = pow(1.0 - ndotv, 6.0) * edge_strength;
        rgb *= (1.0 - edge * 0.35);

        // Saturation boost
        let lum = luminance(rgb);
        rgb = mix(vec3<f32>(lum), rgb, saturation);

        out.color = vec4<f32>(rgb, a);
    } else {
        out.color = pbr_input.material.base_color;
    }

    // Let Bevy apply fog/tonemapping/premultiply, etc.
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

#ifdef OIT_ENABLED
    let alpha_mode = pbr_input.material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS;
    if alpha_mode != pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_OPAQUE {
        oit_draw(in.position, out.color);
        discard;
    }
#endif // OIT_ENABLED

    return out;
}
