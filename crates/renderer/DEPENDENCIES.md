# Renderer Dependencies

## Required Crates

### Phase 1: Core Infrastructure
```toml
[dependencies]
# GPU Memory Management
gpu-allocator = "0.27"

# Texture Loading
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
ddsfile = "0.5"

# Math
glam = "0.29"                    # Already via Bevy
bytemuck = { version = "1.18", features = ["derive"] }

# Shader Preprocessing
naga_oil = "0.16"

[build-dependencies]
# Shader Preprocessing (compile-time)
shader-prepper = "0.4"

[features]
default = ["xegtao", "fidelityfx"]
xegtao = []        # Intel XeGTAO - Ground Truth Ambient Occlusion
fidelityfx = []    # AMD FidelityFX - FSR upscaling, CACAO AO
```

---

## XeGTAO (Intel Ground Truth AO)

Enabled by default with `xegtao` feature. Provides high-quality horizon-based ambient occlusion.

### Features
- Ground-truth quality AO algorithm
- Temporal stability via spatial noise
- Efficient compute shader implementation  
- Edge-aware bilateral denoising
- Quality presets: Low → Ultra

### Quality Presets
| Preset | Slices | Steps | Use Case |
|--------|--------|-------|----------|
| Low | 1 | 2 | Low-end hardware, 60+ FPS |
| Medium | 2 | 2 | Balanced (default) |
| High | 3 | 3 | High quality |
| Ultra | 9 | 3 | Maximum quality |

### Files
- **Shader:** `assets/shaders/renderer/xegtao.wgsl`
- **Module:** `crates/renderer/src/xegtao.rs`

### Usage
```rust
use renderer::xegtao::{XeGTAOSettings, XeGTAOQuality};

// Use preset
app.insert_resource(XeGTAOSettings::high());

// Or customize
app.insert_resource(XeGTAOSettings {
    enabled: true,
    quality: XeGTAOQuality::Medium,
    radius: 0.5,
    denoise_passes: 2,
    ..Default::default()
});
```

---

## FidelityFX (AMD Effects Suite)

Enabled by default with `fidelityfx` feature. Provides FSR upscaling and CACAO ambient occlusion.

### FSR 1.0 (Super Resolution)

Upscales lower resolution renders to target resolution with minimal quality loss.

**Passes:**
1. **EASU** - Edge Adaptive Spatial Upsampling (main upscale)
2. **RCAS** - Robust Contrast Adaptive Sharpening (detail recovery)

**Quality Modes:**
| Mode | Render Scale | Upscale | Example (1080p output) |
|------|-------------|---------|------------------------|
| Ultra Quality | 77% | 1.3x | 1477×831 |
| Quality | 67% | 1.5x | 1280×720 |
| Balanced | 59% | 1.7x | 1129×635 |
| Performance | 50% | 2.0x | 960×540 |
| Ultra Performance | 33% | 3.0x | 640×360 |

**Files:**
- **Shader:** `assets/shaders/renderer/fidelityfx_fsr.wgsl`

**Usage:**
```rust
use renderer::fidelityfx::{FsrSettings, FsrQuality};

// Enable FSR for performance boost
app.insert_resource(FsrSettings {
    enabled: true,
    quality: FsrQuality::Balanced,
    sharpness: 0.2,
    enable_rcas: true,
});
```

### CACAO (Combined Adaptive Compute Ambient Occlusion)

AMD's optimized SSAO algorithm with adaptive quality.

**Features:**
- Adaptive sample count based on quality
- Bilateral blur denoising
- Half-resolution option for performance
- Distance-based fade out

**Quality Presets:**
| Preset | Samples | Blur Passes | Notes |
|--------|---------|-------------|-------|
| Lowest | 4 | 0 | Ultra fast |
| Low | 6 | 1 | Fast |
| Medium | 10 | 2 | Balanced (default) |
| High | 16 | 3 | High quality |
| Highest | 24 | 4 | Maximum quality |

**Files:**
- **Shader:** `assets/shaders/renderer/fidelityfx_cacao.wgsl`
- **Module:** `crates/renderer/src/fidelityfx.rs`

**Usage:**
```rust
use renderer::fidelityfx::{CacaoSettings, CacaoQuality};

app.insert_resource(CacaoSettings {
    enabled: true,
    quality: CacaoQuality::Medium,
    radius: 0.5,
    half_resolution: true,  // 2x faster
    ..Default::default()
});
```

---

## Choosing AO Algorithm

| Algorithm | Quality | Performance | Best For |
|-----------|---------|-------------|----------|
| Basic SSAO | ★★☆ | ★★★ | Low-end, mobile |
| CACAO | ★★★ | ★★★ | Balanced, AMD GPUs |
| XeGTAO | ★★★★ | ★★☆ | Quality focus, Intel/Nvidia |

**Recommendation:** Use XeGTAO for quality, CACAO for performance. Don't enable both!

```rust
// Option A: XeGTAO (quality)
app.insert_resource(XeGTAOSettings::high());
app.insert_resource(CacaoSettings { enabled: false, ..default() });

// Option B: CACAO (performance)  
app.insert_resource(XeGTAOSettings { enabled: false, ..default() });
app.insert_resource(CacaoSettings::balanced());
```

---

## Phase 2: Procedural Generation
```toml
[dependencies]
# CPU 2D rendering for procedural textures
tiny-skia = "0.11"

# Noise generation
noise = "0.9"
```

## Phase 3: Text Rendering
```toml
[dependencies]
# Text layout and shaping
cosmic-text = "0.12"
swash = "0.1"
rustybuzz = "0.18"
```

## Phase 4: Advanced (Optional)
```toml
[dependencies]
# Only if bypassing wgpu for Vulkan features
# ash = "0.38"
# ash-window = "0.13"
# vk-sync-fork = "0.3"
```

---

## Full Cargo.toml

```toml
[package]
name = "renderer"
version = "0.1.0"
edition = "2021"
description = "Custom stylized renderer - Tiny Glade optimization level"

[dependencies]
# Bevy integration
bevy = { workspace = true }

# GPU Memory
gpu-allocator = "0.27"

# Textures
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
ddsfile = "0.5"

# Shader preprocessing
naga_oil = "0.16"

# Procedural
tiny-skia = "0.11"
noise = "0.9"

# Text
cosmic-text = "0.12"

# Utilities
bytemuck = { version = "1.18", features = ["derive"] }
parking_lot = "0.12"
smallvec = "1.13"

[build-dependencies]
shader-prepper = "0.4"

[features]
default = ["xegtao", "fidelityfx", "medium_quality"]
xegtao = []        # Intel XeGTAO
fidelityfx = []    # AMD FidelityFX (FSR + CACAO)
low_quality = []
medium_quality = []
high_quality = []
ultra_quality = []
```

---

## Platform Support

| Library | Windows | Linux | macOS |
|---------|---------|-------|-------|
| gpu-allocator | ✅ VK/DX12 | ✅ VK | ✅ Metal |
| image | ✅ | ✅ | ✅ |
| ddsfile | ✅ | ✅ | ✅ |
| tiny-skia | ✅ | ✅ | ✅ |
| cosmic-text | ✅ | ✅ | ✅ |
| naga_oil | ✅ | ✅ | ✅ |

All algorithms (XeGTAO, CACAO, FSR) use cross-platform WGSL shaders.
