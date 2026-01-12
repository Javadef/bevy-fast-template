# Custom Stylized Renderer - Tiny Glade Style

A complete custom render pipeline for creating that beautiful Tiny Glade painterly look.

## Features

### 🎨 Post-Processing
- **Color Grading** - 3-way balance (shadows/mids/highlights)
- **Bloom** - Soft glow with artistic falloff
- **Vignette** - Subtle edge darkening
- **Painterly Filter** - Optional Kuwahara oil-paint effect

### 🌑 Ambient Occlusion (SSAO)
- Screen-space contact shadows
- Horizon-based sampling for quality
- Bilateral blur for smooth results
- Temporal filtering to reduce noise

### ☀️ Soft Shadows (PCSS)
- Percentage-closer soft shadows
- Contact hardening (sharp near, soft far)
- Poisson disk sampling
- Variable penumbra based on blocker distance

### ✏️ Outlines
- Multi-method edge detection:
  - Depth discontinuities (silhouettes)
  - Normal discontinuities (creases)
  - Color discontinuities (materials)
- Light-aware fading
- Distance-based thickness

### 🌄 Atmosphere
- Distance fog with sky color blending
- Height-based fog (valley haze)
- Procedural sky gradient
- Sun disk with halo

## Shader Files

```
assets/shaders/renderer/
├── common.wgsl        # Shared utilities (noise, math)
├── ssao.wgsl          # Ambient occlusion
├── ssao_blur.wgsl     # Bilateral blur for SSAO
├── soft_shadows.wgsl  # PCSS implementation
├── outline.wgsl       # Edge detection
├── atmosphere.wgsl    # Fog and sky
├── post_process.wgsl  # Color grading, vignette
├── bloom.wgsl         # Bloom extraction and blur
└── kuwahara.wgsl      # Painterly filter
```

## Usage

```rust
use bevy::prelude::*;
use renderer::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(StylizedRendererPlugin)
        // Configure settings
        .insert_resource(RenderSettings::high())
        .run();
}
```

## Quality Presets

```rust
// Fast, for weaker hardware
RenderSettings::low()

// Balanced (default)
RenderSettings::medium()

// Full features
RenderSettings::high()

// Maximum visual fidelity
RenderSettings::ultra()
```

## Individual Settings

```rust
// Customize SSAO
app.insert_resource(SsaoSettings {
    enabled: true,
    samples: 32,
    radius: 0.5,
    intensity: 1.5,
    ..Default::default()
});

// Customize Outlines
app.insert_resource(OutlineSettings {
    enabled: true,
    thickness: 1.5,
    color: Color::srgba(0.15, 0.12, 0.1, 0.8),
    ..Default::default()
});

// Customize Post-Processing
app.insert_resource(PostProcessSettings {
    saturation: 1.2,
    bloom_intensity: 0.2,
    vignette_intensity: 0.3,
    ..Default::default()
});
```

## Tiny Glade Look Recipe

The signature Tiny Glade aesthetic combines:

1. **Warm, saturated colors** with cool shadows
2. **Soft contact shadows** that ground objects
3. **Subtle outlines** that fade on lit surfaces
4. **Distance fog** matching the sky color
5. **Gentle bloom** on highlights
6. **Low contrast** for cozy feel

Default settings are tuned for this look!

## Architecture

```
StylizedRendererPlugin
├── RenderPipelinePlugin (graph orchestration)
├── SsaoPlugin (ambient occlusion)
├── SoftShadowPlugin (PCSS)
├── OutlinePlugin (edge detection)
├── AtmospherePlugin (fog, sky)
└── PostProcessPlugin (color grade, bloom)
```

Each pass is modular and can be enabled/disabled independently.

## Performance Tips

- Disable SSAO temporal filtering for mobile
- Use `ShadowSettings { soft_shadows: false }` for hard shadows
- Reduce `samples` counts for faster rendering
- Disable painterly filter (expensive)
