# Ordinary photo and vegetation CPU work

The five independent call paths reduce repeated CPU work while preserving scene output.

1. The bottom-up framebuffer photograph keeps the original 480×270 nearest-sample center crop, exact float expression, clamp and flipped row. Only the independent column/row offsets are prepared first. Source expressions for coordinates fall from 2×129,600 to 480+270 per saved photo; this is an algorithmic count, not a measured frame-time improvement. A malformed readback is rejected without changing the previous thumbnail, reward/progression logic or the successful shutter counter.
2. Garden flower/foliage crossed cards keep their three original angles, color, UV, normals and wind weights, with immutable orientation computed during scenery bake. Six unique trigonometric values plus three normalizations are no longer repeated per visible garden instance.
3. Lotus pads and blooms share one baked direction instead of recomputing the same sine and cosine per visible pad/bloom.
4. Reeds retain their original two card angles and normals; four unique trigonometric values and two normalizations are no longer repeated per visible instance.
5. Willow curtains retain their original two hanging card angles and normals, anchored tips, UV ordering and upper/lower wind weights. Four unique trigonometric values and two normalizations are no longer repeated per visible instance.

The vegetation cache is fixed-size CPU data per already-existing immutable scenery spot, not a global map or GPU allocation. On normal native/WASM glam 32-bit float layouts, the nominal field-size increments per instance are 56 bytes for garden, 4 for lotus, 36 for reeds, 36 for willow (a 20-byte axis+normal pair replaces one 4-byte yaw). Culling and mesh emission still occur at the same points. No seed or generated placement is changed, no new geometry or collision is added, and wind animation remains shader driven. Source-level repeated work can already be partly optimized by a compiler; these counts should not be represented as real FPS or GPU memory measurements.

Regression tests compare the exact former crop byte stream for ten aspect ratios and framebuffer sizes; invalid readbacks are checked. Four orientation regression tests compare the original basis formula exactly across 2,048 deterministic directions each. These are independent of the separate dynamic petal changes; no petal function, call or shader is changed. Full native/WASM and fixed-frame appearance comparisons are a separate integration validation step.
