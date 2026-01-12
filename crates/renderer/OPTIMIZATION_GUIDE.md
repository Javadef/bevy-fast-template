# 🚀 Optimization Quick Reference

## Draw Call Reduction Techniques

### 1. Instance Batching
```
BEFORE: 500 wall pieces = 500 draw calls
AFTER:  500 wall pieces = 1 draw call (instanced)

Savings: 499 draw calls eliminated
```

### 2. Texture Atlasing
```
BEFORE: 50 materials = 50 texture binds
AFTER:  50 materials = 1 atlas bind

Savings: 49 bind calls eliminated
```

### 3. Material Sorting
```
BEFORE: Draw order random → many state changes
AFTER:  Sort by material → batch compatible draws

Pipeline: Opaque sorted → Transparent back-to-front
```

### 4. Indirect Drawing
```
// CPU builds list, GPU consumes
draw_indexed_indirect(buffer, count)

Benefits:
- GPU culling output directly drives draws
- No CPU readback required
- Single draw call for variable geometry
```

---

## Memory Optimization Techniques

### 1. Texture Compression
```
Uncompressed RGBA8:  4 bytes/pixel
BC7 Compressed:      1 byte/pixel  (4x smaller)
BC1 Compressed:      0.5 bytes/pixel (8x smaller)

2048x2048 texture:
- RGBA8:   16 MB
- BC7:      4 MB
- BC1:      2 MB
```

### 2. Half-Resolution Effects
```
SSAO at half res:  4x fewer pixels
Bloom at quarter:  16x fewer pixels

Quality impact: Minimal (blur hides it)
Performance:    Massive gain
```

### 3. Render Target Formats
```
Depth:   D32F → D24 (if precision ok)
Normal:  RGB16F → RG16F (octahedral encode)
AO:      RGBA8 → R8 (single channel)
```

### 4. Ring Buffers
```
// Instead of allocating per frame:
let uniform = allocator.alloc(256);  // BAD: fragments memory

// Use ring buffer:
let uniform = ring.next_slot();  // GOOD: O(1), no fragmentation
```

---

## GPU Time Savers

### 1. Early-Z / Depth Prepass
```
Render depth first → fragments rejected before expensive shading

Cost:    +0.5ms depth pass
Savings: -2.0ms overdraw elimination
Net:     1.5ms faster
```

### 2. Hi-Z Occlusion Culling
```
Build depth mip pyramid
Cull objects against coarse depth

10,000 objects → typically 30% culled → 3,000 fewer draws
```

### 3. Compute Shader Culling
```
// Run on GPU, not CPU
@compute @workgroup_size(64)
fn cull_objects() {
    // Frustum test
    // Occlusion test  
    // Write to indirect buffer
}

Benefits:
- Parallel (thousands of objects at once)
- No CPU-GPU sync point
- Results stay on GPU
```

### 4. Temporal Techniques
```
TAA:        Reuse previous frame → fewer samples needed
Temporal AO: Accumulate AO over frames → smoother, cheaper
Motion vectors: Enable reprojection

Cost: ~0.3ms
Gain: 2-4x quality at same sample count
```

---

## Shader Optimization

### 1. Branching
```wgsl
// BAD: Divergent branch
if (material.type == METAL) { ... }

// GOOD: Branchless or uniform branch
let is_metal = step(0.5, material.metallic);
result = mix(dielectric, metal, is_metal);
```

### 2. Texture Sampling
```wgsl
// BAD: Many texture calls
let albedo = textureSample(albedo_tex, ...);
let normal = textureSample(normal_tex, ...);
let rough = textureSample(rough_tex, ...);

// GOOD: Pack into atlas, sample once
let atlas_data = textureSample(atlas, ...);
// Decode from atlas
```

### 3. Math Approximations
```wgsl
// BAD: Expensive
let result = pow(x, 2.2);

// GOOD: Approximation
let result = x * x;  // Close enough for some uses

// BAD: normalize() every time
let n = normalize(normal);

// GOOD: Normalize in vertex shader, interpolate
```

### 4. Shared Memory (Compute)
```wgsl
var<workgroup> tile_data: array<f32, 64>;

// Load once, use many times
tile_data[local_id] = textureSample(...);
workgroupBarrier();
// Now all threads can access tile_data
```

---

## Quality vs Performance Presets

| Setting | LOW | MEDIUM | HIGH | ULTRA |
|---------|-----|--------|------|-------|
| Resolution | 720p | 1080p | 1080p | 1440p |
| SSAO Samples | 8 | 16 | 32 | 64 |
| Shadow Samples | 8 | 16 | 32 | 64 |
| Shadow Res | 1024 | 2048 | 2048 | 4096 |
| Bloom Passes | 3 | 5 | 5 | 7 |
| Outline | Off | On | On | On |
| **Target FPS** | 60 | 60 | 60 | 30 |
| **Target GPU** | GTX 750 | GTX 1060 | RTX 2060 | RTX 3070 |

---

## Profiling Checklist

```
□ GPU time per pass (use timestamps)
□ Draw call count (should be < 100)
□ Triangle count (should be < 1M visible)
□ Texture memory (should be < 200MB)
□ Buffer memory (should be < 100MB)
□ CPU frame time (should be < 5ms)
□ GPU frame time (should be < 12ms)
□ Memory bandwidth (watch for thrashing)
```

---

## Red Flags 🚩

```
❌ > 500 draw calls
❌ > 1ms per texture bind
❌ > 50% overdraw
❌ Geometry shader usage
❌ CPU-GPU sync points mid-frame
❌ Uncompressed textures
❌ Full-resolution post effects
❌ Per-pixel branching on material type
```

## Green Flags ✅

```
✅ < 100 draw calls
✅ Instanced rendering
✅ BC compressed textures
✅ Half-res SSAO/bloom
✅ GPU culling
✅ Temporal accumulation
✅ Depth prepass
✅ Material batching
```
