# Bounded CPU-only menu geometry reuse

Five ordinary title/pause/menu drawing paths no longer reconstruct fixed data every frame. The original colors, positions, order, layout scale, line widths, dynamic particle movement, accessibility/reduced-motion handling, text, input hit targets and actions remain.

1. Background gradient layers: one cache entry keyed by the exact viewport, layout origin/scale and panel state. The original 2 or 3 independent gradient quads and their draw order are unchanged; their vertex/index vectors are rebuilt only when that key changes.
2. Keyboard-prompt sloping shadow: its own one-entry layout key and original four-corner mesh, rebuilt only when the layout changes.
3. Sunbeam fan: the original 38 vertices and 108 indices cached for the current width/height, with the same radial geometry/colors.
4. Forty moving dust particles: immutable seed, depth, initial offsets, rate and radius terms prepared once per Menu instance. The original time-dependent sine/cosine, wrap, position, opacity and radius expressions are preserved; calm mode still uses time zero.
5. Power icon: per-Menu fixed 25-direction template for the original 24 line segments, including the exact previous angle expression. Only icon drawing changes; no change to exit/quit actions, hit testing, labels or navigation.

The three mesh caches each hold just the current key, no maps/history, replacement drops the former entry, and all mesh textures are None. At most five CPU meshes (54 vertices and 132 u16 indices), forty fixed scalar seed records and 25 direction vectors are retained per Menu. Macroquad's existing draw_mesh copies CPU mesh data into its current batch; no new GPU handles or shared cross-session resources. The source-level repetitive vector building and known fixed arithmetic are removed, not a measured FPS or GPU memory result.

Seven regression tests compare exact vertex/index/UV/color/normal data against the former mesh formulas across six dimensions including zero and 1×1 boundaries; dust values across five times; all 25 icon directions; and cache reuse, panel transition, 1,024 layout changes and bounded actual payload across 160 resizes. Full application native/WASM, actual ordinary visual screenshots and browser rendering remain an integration verification step.
