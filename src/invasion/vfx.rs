//! Textured 3D VFX pipeline and animated Milk-Frog renderer for Invasion Mode.
//! WebGL1 (`#version 100`) and Windows OpenGL compatible.
use super::*;
mod arsenal;
mod blades;
mod hands;
mod sleeve;
mod sniper;
mod troops;
pub(super) use blades::blade_grips;
use hands::mantle::Mount;
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams, UniformDesc,
    UniformType,
};
use std::cell::RefCell;

const MAX_BATCH_VERTS: usize = 6000;
const MAX_BATCH_INDICES: usize = 12000;

// 2x2 sprite-sheet quadrants (u0, v0, w, h) — v=0 is top of PNG.
const UV_FULL: Rect = Rect::new(0.0, 0.0, 1.0, 1.0);
const Q_TL: Rect = Rect::new(0.0, 0.0, 0.5, 0.5);
const Q_TR: Rect = Rect::new(0.5, 0.0, 0.5, 0.5);
const Q_BL: Rect = Rect::new(0.0, 0.5, 0.5, 0.5);
const Q_BR: Rect = Rect::new(0.5, 0.5, 0.5, 0.5);

// Projectile sheet (`fx_projectile_orb.png`):
const UV_COMET_ORB: Rect = Q_TL;
const UV_CRESCENT: Rect = Q_TR;
const UV_STARBURST: Rect = Q_BL;
const UV_VORTEX: Rect = Q_BR;

// Explosion sheet (`fx_smoke_explosion.png`):
const UV_FIREBALL: Rect = Q_TL;
const UV_SMOKE: Rect = Q_TR;
const UV_MAGMA: Rect = Q_BL;
const UV_HEX_SHATTER: Rect = Q_BR;

pub(super) const LIGHT_DIR: Vec3 = Vec3::new(-1.08, 1.0, 0.64);

const ADDITIVE_VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec2 Scroll;
varying vec2 v_uv;
varying vec4 v_col;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    v_uv = texcoord + Scroll;
    v_col = color0 / 255.0;
}
"#;

const ADDITIVE_FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform float WrapX;
uniform float Boost;
varying vec2 v_uv;
varying vec4 v_col;
void main() {
    vec2 uv = v_uv;
    if (WrapX > 0.5) {
        uv.x = fract(uv.x);
    }
    vec4 t = texture2D(Texture, uv);
    float luma = max(t.r, max(t.g, t.b));
    // A single sprite crossing the lens must not bleach the entire scene.
    float nearFade = smoothstep(0.25, 3.2, 1.0 / max(gl_FragCoord.w, 0.0001));
    float a = clamp(luma * v_col.a, 0.0, 1.0) * mix(0.12, 0.56, nearFade);
    if (a < 0.06) discard;
    vec3 rgb = t.rgb * v_col.rgb * Boost;
    rgb /= 1.0 + 0.25 * rgb;
    gl_FragColor = vec4(rgb, a);
}
"#;

const ALPHA_FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform float Boost;
varying vec2 v_uv;
varying vec4 v_col;
void main() {
    // Negative U is a procedural vapour cross-section. A translucent
    // cool edge keeps a hot core visible even on the sunlit paving.
    if (v_uv.x < -1.0) {
        float d = abs(2.0 * v_uv.y - 1.0);
        float core = 1.0 - smoothstep(0.08, 0.34, d);
        float haze = 1.0 - smoothstep(0.15, 1.0, d);
        vec3 edge = mix(vec3(0.23,0.40,0.52), v_col.rgb, 0.30);
        gl_FragColor = vec4(mix(edge, v_col.rgb, core), v_col.a * mix(0.49 * haze, 1.0, core));
        return;
    }
    vec4 t = texture2D(Texture, v_uv);
    float luma = max(t.r, max(t.g, t.b));
    float mask = smoothstep(0.05, 0.50, luma);
    float a = clamp(mask * v_col.a, 0.0, 1.0);
    if (a < 0.06) discard;
    vec3 rgb = t.rgb * v_col.rgb * Boost;
    gl_FragColor = vec4(rgb, a);
}
"#;

const FROG_VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Model;
uniform mat4 Projection;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
varying float v_solid;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    v_pos = position;
    v_uv = texcoord;
    v_col = color0 / 255.0;
    v_n = normal.xyz;
    v_solid = normal.w;
}
"#;

pub(super) const FROG_SKIN_FRAG: &str = concat!(
    r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform vec3 LightDir;
uniform vec3 CamPos;
uniform float HitFlash;
uniform float Enrage;
uniform float Thermal;
uniform float ThermalRole;
uniform float Time;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
varying float v_solid;

vec3 flir_palette(float h) {
    h = clamp(h, 0.0, 1.0);
    vec3 c0 = vec3(0.06, 0.04, 0.22);
    vec3 c1 = vec3(0.50, 0.07, 0.56);
    vec3 c2 = vec3(0.96, 0.24, 0.12);
    vec3 c3 = vec3(1.00, 0.76, 0.14);
    vec3 c4 = vec3(1.00, 0.99, 0.88);
    if (h < 0.25) return mix(c0, c1, h * 4.0);
    if (h < 0.55) return mix(c1, c2, (h - 0.25) / 0.30);
    if (h < 0.82) return mix(c2, c3, (h - 0.55) / 0.27);
    return mix(c3, c4, (h - 0.82) / 0.18);
}

vec3 shade_thermal(vec3 n, vec3 v, float role, float enrage, float hit_flash, float t, vec3 wp) {
    float ndv = clamp(dot(n, v), 0.0, 1.0);
    float rim = pow(clamp(1.0 - ndv, 0.0, 1.0), 2.1);
    if (role < 0.5) {
        // Giant Milk-Frog: blazing yellow-white core, fiery orange-red body, magenta rim.
        float core = ndv * 0.62 + 0.30 + 0.08 * enrage + 0.05 * sin(t * 5.0 + wp.y * 0.35);
        vec3 col = flir_palette(clamp(core, 0.48, 0.99));
        col = mix(col, vec3(1.0, 0.16, 0.82), rim * 0.88);
        return mix(col, vec3(1.0, 1.0, 0.96), clamp(hit_flash * 6.0, 0.0, 0.95));
    } else if (role < 2.5) {
        // Mini Milk-Frogs: vivid amber-yellow thermal signature.
        float heat = 0.68 + ndv * 0.28 + 0.05 * sin(t * 9.0 + wp.x * 0.8);
        vec3 col = flir_palette(clamp(heat, 0.60, 0.98));
        col = mix(col, vec3(1.0, 0.36, 0.08), rim * 0.55);
        return mix(col, vec3(1.0, 1.0, 0.95), clamp(hit_flash * 6.0, 0.0, 0.95));
    } else if (role < 3.5) {
        // Assimilated Classmates: pulsing cyan-gold-hot bio-infection signature.
        float pulse = 0.5 + 0.5 * sin(t * 8.0 + wp.y * 2.8);
        vec3 bio_cyan = vec3(0.08, 0.98, 1.0);
        vec3 bio_gold = vec3(1.0, 0.86, 0.20);
        vec3 core_c = mix(bio_cyan, bio_gold, clamp(ndv * 0.72 + pulse * 0.35, 0.0, 1.0));
        core_c = mix(core_c, vec3(1.0, 1.0, 0.94), pow(ndv, 3.0) * 0.55 * pulse);
        return mix(core_c, vec3(0.18, 1.0, 0.96), rim * 0.85);
    }
    // First-person sleeves / dark silhouette in thermal scope.
    vec3 cold = mix(vec3(0.07, 0.11, 0.24), vec3(0.20, 0.30, 0.52), ndv);
    return cold + vec3(0.32, 0.78, 1.0) * rim * 0.45;
}

"#,
    include_str!("frog_light.glsl"),
    include_str!("naiwa_detail.glsl"),
    r#"
void main() {
    vec3 n = normalize(v_n);
    vec3 l = normalize(LightDir);
    vec3 v = normalize(CamPos - v_pos);
    vec3 tex = texture2D(Texture, v_uv).rgb;
    vec3 base = mix(tex * v_col.rgb, v_col.rgb, v_solid);
    float sparkle=0.0;
    if (v_col.a < 0.5 && ThermalRole < 0.5) {
        vec3 rest=(WorldToNaiwa*vec4(v_pos,1.)).xyz;
        base=naiwaColor(rest,tex,Portrait.z*distance(CamPos,v_pos),sparkle)
            * mix(vec3(1.), vec3(1.,0.78,0.56), Enrage);
    }
    vec3 lit = shade_frog(base, n, v, l, 1.0, Enrage, HitFlash);
    // Subtle cool fill on the silhouette of the foreground gloves.
    if (ThermalRole > 3.5) {
        float rim = 1.0 - clamp(dot(n,v),0.0,1.0);
        lit += vec3(0.066,0.094,0.124) * rim * rim * smoothstep(-0.65,0.9,n.y);
    }
    lit=mix(lit,vec3(1.,0.991,0.911),clamp(sparkle,0.0,1.0));
    if (Thermal > 0.01) {
        vec3 th = shade_thermal(n, v, ThermalRole, Enrage, HitFlash, Time, v_pos);
        lit = mix(lit, th, clamp(Thermal, 0.0, 1.0));
    }
    gl_FragColor = vec4(lit, 1.0);
}
"#
);

const LIT_TEX_FRAG: &str = r#"#version 100
precision highp float;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_pos;
varying vec3 v_n;
uniform sampler2D Texture;
uniform vec3 LightDir;
uniform vec3 CamPos;
uniform float SpecPower;
uniform float Thermal;
uniform float ThermalRole;
uniform float Time;

void main() {
    vec3 n = normalize(v_n);
    vec3 l = normalize(LightDir);
    vec3 v = normalize(CamPos - v_pos);
    vec4 tex = texture2D(Texture, v_uv);
    // A negative U marks unpainted hardware in the weapon batch.
    if (v_uv.x < -1.0) tex = vec4(1.0);
    vec3 base = tex.rgb * v_col.rgb;
    float ndl = max(dot(n, l), 0.0);
    float up = n.y * 0.5 + 0.5;
    vec3 ambient = mix(vec3(0.36, 0.34, 0.32), vec3(0.68, 0.76, 0.86), up);
    vec3 h = normalize(l + v);
    float metal = smoothstep(18.0, 34.0, SpecPower);
    float spec = pow(max(dot(n, h), 0.0), SpecPower) * mix(0.022, 0.13, metal) * ndl;
    float rim = pow(clamp(1.0 - max(dot(n, v), 0.0), 0.0, 1.0), 3.2) * mix(0.014, 0.056, metal);
    vec3 reflection = reflect(-v, n);
    vec3 environment = mix(vec3(0.36,0.28,0.20),vec3(0.63,0.78,0.97),
        smoothstep(-0.18,0.45,reflection.y));
    vec3 lit = base * (ambient * 0.72 + vec3(1.0, 0.94, 0.83) * ndl * 0.62)
        + vec3(1.0, 0.94, 0.81) * spec + environment * (rim + 0.034 * metal);
    if (v_uv.x < -1.0) {
        // A broad sky reflection and narrow highlight slide across bevels
        // as the wrist turns. Use reflected direction, not a screen offset.
        float band = dot(reflection, vec3(0.35,0.85,-0.39));
        float glint = 1.0 - smoothstep(0.01,0.145,abs(band-0.22));
        lit += base * (0.29 + 0.42 * rim) + 0.12 * environment * up;
        lit += (0.034 + 0.13 * glint) * environment * smoothstep(0.12,0.66,length(base));
    }
    if (Thermal > 0.01) {
        float ndv = clamp(dot(n, v), 0.0, 1.0);
        float tr = pow(clamp(1.0 - ndv, 0.0, 1.0), 2.3);
        float luma = dot(base, vec3(0.299, 0.587, 0.114));
        vec3 th;
        if (ThermalRole > 3.5) {
            // First-person weapon: crisp gunmetal midnight-blue with subtle hot-edge accents.
            th = mix(vec3(0.08, 0.14, 0.28), vec3(0.22, 0.42, 0.66), luma * 0.6 + ndv * 0.4)
                + vec3(0.36, 0.86, 1.0) * tr * 0.55;
        } else {
            // World crates / rubble / pickups: cool slate-blue with warm fracture contrast.
            float pulse = 0.05 * sin(Time * 4.0 + v_pos.x * 0.2);
            th = mix(vec3(0.08, 0.12, 0.26), vec3(0.30, 0.44, 0.68), clamp(luma * 0.7 + ndl * 0.3 + pulse, 0.0, 1.0))
                + vec3(0.42, 0.76, 1.0) * tr * 0.35;
        }
        lit = mix(lit, th, clamp(Thermal, 0.0, 1.0));
    }
    gl_FragColor = vec4(lit, tex.a * v_col.a);
}
"#;

struct RingSample {
    pos: Vec3,
    tan: Vec3,
    n_f: Vec3,
    b_f: Vec3,
    r: f32,
    dr_dt: f32,
    speed: f32,
    col: Color,
}

struct VfxScratch {
    general: Mesh,
    runes: Mesh,
    beams: Mesh,
    booms: Mesh,
    sprites: Mesh,
}

impl VfxScratch {
    fn new() -> Self {
        let mk = |vc, ic| Mesh {
            vertices: Vec::with_capacity(vc),
            indices: Vec::with_capacity(ic),
            texture: None,
        };
        Self {
            general: mk(2048, 3072),
            runes: mk(1024, 1536),
            beams: mk(1024, 1536),
            booms: mk(1024, 1536),
            sprites: mk(1536, 2304),
        }
    }
}

struct VfxBatch {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    texture: Option<Texture2D>,
    collected: Option<Vec<Mesh>>,
}

impl VfxBatch {
    fn new_collector(texture: Option<&Texture2D>) -> Self {
        Self {
            vertices: Vec::with_capacity(2048),
            indices: Vec::with_capacity(3072),
            texture: texture.cloned(),
            collected: Some(Vec::new()),
        }
    }

    fn with_reused(mesh: &mut Mesh, texture: Option<&Texture2D>) -> Self {
        mesh.vertices.clear();
        mesh.indices.clear();
        Self {
            vertices: std::mem::take(&mut mesh.vertices),
            indices: std::mem::take(&mut mesh.indices),
            texture: texture.cloned(),
            collected: None,
        }
    }

    // Interleaved effects build several meshes before binding their own
    // shader. Queue overflow chunks until their material and uniforms are live.
    fn deferred(mesh: &mut Mesh, texture: Option<&Texture2D>) -> Self {
        let mut batch = Self::with_reused(mesh, texture);
        batch.collected = Some(Vec::new());
        batch
    }

    fn return_to(mut self, mesh: &mut Mesh) {
        if let Some(chunks) = self.collected.take() {
            for chunk in chunks {
                draw_mesh(&chunk);
            }
        }
        self.flush();
        self.vertices.clear();
        self.indices.clear();
        mesh.vertices = self.vertices;
        mesh.indices = self.indices;
    }

    fn finish_collected(mut self) -> Vec<Mesh> {
        self.flush();
        self.collected.unwrap_or_default()
    }

    fn reserve(&mut self, verts: usize, inds: usize) {
        if self.vertices.len() + verts > MAX_BATCH_VERTS
            || self.indices.len() + inds > MAX_BATCH_INDICES
        {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.indices.is_empty() {
            return;
        }
        if let Some(dst) = &mut self.collected {
            dst.push(Mesh {
                vertices: std::mem::take(&mut self.vertices),
                indices: std::mem::take(&mut self.indices),
                texture: self.texture.clone(),
            });
        } else {
            let mesh = Mesh {
                vertices: std::mem::take(&mut self.vertices),
                indices: std::mem::take(&mut self.indices),
                texture: self.texture.clone(),
            };
            draw_mesh(&mesh);
            self.vertices = mesh.vertices;
            self.indices = mesh.indices;
            self.vertices.clear();
            self.indices.clear();
        }
    }

    fn quad_uv(&mut self, p: [Vec3; 4], uv: [Vec2; 4], col: Color, norm: Vec4) {
        self.reserve(4, 6);
        let base = self.vertices.len() as u16;
        for (pos, tc) in p.into_iter().zip(uv) {
            let mut v = Vertex::new2(pos, tc, col);
            v.normal = norm;
            self.vertices.push(v);
        }
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Push a shared-vertex indexed smooth grid so adjacent quads share per-vertex normals and colors.
    fn push_smooth_grid(
        &mut self,
        cols: usize,
        rows: usize,
        mut sample: impl FnMut(usize, usize) -> (Vec3, Vec2, Color, Vec4),
    ) {
        let v_count = (cols + 1) * (rows + 1);
        let i_count = cols * rows * 6;
        debug_assert!(v_count <= MAX_BATCH_VERTS && i_count <= MAX_BATCH_INDICES);
        self.reserve(v_count, i_count);
        let base = self.vertices.len() as u16;
        let stride = (cols + 1) as u16;
        for j in 0..=rows {
            for i in 0..=cols {
                let (pos, uv, col, norm) = sample(i, j);
                let mut v = Vertex::new2(pos, uv, col);
                v.normal = norm;
                self.vertices.push(v);
            }
        }
        for j in 0..rows as u16 {
            for i in 0..cols as u16 {
                let i00 = base + j * stride + i;
                let i10 = i00 + 1;
                let i01 = i00 + stride;
                let i11 = i01 + 1;
                self.indices.extend([i00, i10, i11, i00, i11, i01]);
            }
        }
    }

    /// Push an oriented textured 3D box mapped to a sub-rectangle `(u0, v0, u1, v1)` of a texture atlas.
    fn push_box_uv(&mut self, center: Vec3, size: Vec3, rot: Quat, uv_rect: [f32; 4], col: Color) {
        let h = size * 0.5;
        let [u0, v0, u1, v1] = uv_rect;
        let uv = [vec2(u0, v1), vec2(u1, v1), vec2(u1, v0), vec2(u0, v0)];
        let faces: [([Vec3; 4], Vec3); 6] = [
            // +Z front
            (
                [
                    vec3(-h.x, -h.y, h.z),
                    vec3(h.x, -h.y, h.z),
                    vec3(h.x, h.y, h.z),
                    vec3(-h.x, h.y, h.z),
                ],
                Vec3::Z,
            ),
            // -Z back
            (
                [
                    vec3(h.x, -h.y, -h.z),
                    vec3(-h.x, -h.y, -h.z),
                    vec3(-h.x, h.y, -h.z),
                    vec3(h.x, h.y, -h.z),
                ],
                Vec3::NEG_Z,
            ),
            // +X right
            (
                [
                    vec3(h.x, -h.y, h.z),
                    vec3(h.x, -h.y, -h.z),
                    vec3(h.x, h.y, -h.z),
                    vec3(h.x, h.y, h.z),
                ],
                Vec3::X,
            ),
            // -X left
            (
                [
                    vec3(-h.x, -h.y, -h.z),
                    vec3(-h.x, -h.y, h.z),
                    vec3(-h.x, h.y, h.z),
                    vec3(-h.x, h.y, -h.z),
                ],
                Vec3::NEG_X,
            ),
            // +Y top
            (
                [
                    vec3(-h.x, h.y, h.z),
                    vec3(h.x, h.y, h.z),
                    vec3(h.x, h.y, -h.z),
                    vec3(-h.x, h.y, -h.z),
                ],
                Vec3::Y,
            ),
            // -Y bottom
            (
                [
                    vec3(-h.x, -h.y, -h.z),
                    vec3(h.x, -h.y, -h.z),
                    vec3(h.x, -h.y, h.z),
                    vec3(-h.x, -h.y, h.z),
                ],
                Vec3::NEG_Y,
            ),
        ];
        for (pts, n_loc) in faces {
            let n = (rot * n_loc).normalize_or_zero().extend(0.0);
            let w_pts = pts.map(|p| center + rot * p);
            self.quad_uv(w_pts, uv, col, n);
        }
    }

    /// Push a textured 3D tapered cylinder/barrel mapped to an atlas quadrant.
    #[allow(clippy::too_many_arguments)]
    fn push_cyl_uv(
        &mut self,
        p0: Vec3,
        p1: Vec3,
        r0: f32,
        r1: f32,
        uv_rect: [f32; 4],
        col: Color,
        sides: usize,
    ) {
        let Some(axis) = (p1 - p0).try_normalize() else {
            return;
        };
        let ref_v = if axis.y.abs() > 0.92 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let u_ax = axis.cross(ref_v).normalize_or_zero();
        let v_ax = axis.cross(u_ax).normalize_or_zero();
        let [u0, v0, u1, v1] = uv_rect;
        for i in 0..sides {
            let a0 = i as f32 * TAU / sides as f32;
            let a1 = (i + 1) as f32 * TAU / sides as f32;
            let d0 = u_ax * a0.cos() + v_ax * a0.sin();
            let d1 = u_ax * a1.cos() + v_ax * a1.sin();
            let n = ((d0 + d1) * 0.5).normalize_or_zero().extend(0.0);
            let s0 = u0 + (u1 - u0) * (i as f32 / sides as f32);
            let s1 = u0 + (u1 - u0) * ((i + 1) as f32 / sides as f32);
            self.quad_uv(
                [p0 + d0 * r0, p0 + d1 * r0, p1 + d1 * r1, p1 + d0 * r1],
                [vec2(s0, v1), vec2(s1, v1), vec2(s1, v0), vec2(s0, v0)],
                col,
                n,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn billboard(
        &mut self,
        center: Vec3,
        cam_right: Vec3,
        cam_up: Vec3,
        size: Vec2,
        spin: f32,
        uv_rect: Rect,
        col: Color,
    ) {
        let (s, c_a) = spin.sin_cos();
        let rx = (cam_right * c_a + cam_up * s) * (size.x * 0.5);
        let ry = (-cam_right * s + cam_up * c_a) * (size.y * 0.5);
        let p = [
            center - rx - ry,
            center + rx - ry,
            center + rx + ry,
            center - rx + ry,
        ];
        // Note: v=0 is top (+ry), v=1 is bottom (-ry).
        let uv = [
            vec2(uv_rect.x, uv_rect.y + uv_rect.h),
            vec2(uv_rect.x + uv_rect.w, uv_rect.y + uv_rect.h),
            vec2(uv_rect.x + uv_rect.w, uv_rect.y),
            vec2(uv_rect.x, uv_rect.y),
        ];
        self.quad_uv(p, uv, col, Vec4::ZERO);
    }

    fn ground_disc(
        &mut self,
        center: Vec3,
        radius: f32,
        spin: f32,
        tilt: Quat,
        uv_rect: Rect,
        col: Color,
    ) {
        let rot = tilt * Quat::from_rotation_y(spin);
        let rx = rot * (Vec3::X * radius);
        let rz = rot * (Vec3::Z * radius);
        let p = [
            center - rx - rz,
            center + rx - rz,
            center + rx + rz,
            center - rx + rz,
        ];
        let uv = [
            vec2(uv_rect.x, uv_rect.y),
            vec2(uv_rect.x + uv_rect.w, uv_rect.y),
            vec2(uv_rect.x + uv_rect.w, uv_rect.y + uv_rect.h),
            vec2(uv_rect.x, uv_rect.y + uv_rect.h),
        ];
        self.quad_uv(p, uv, col, Vec4::ZERO);
    }

    /// Oriented 3D crescent wave slash moving along `fwd` with roll angle `roll`.
    fn crescent_blade(&mut self, center: Vec3, fwd: Vec3, size: f32, roll: f32, col: Color) {
        let f = fwd.normalize_or_zero();
        if f.length_squared() < 0.001 {
            return;
        }
        let side_ref = f.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let up_ref = side_ref.cross(f).normalize();
        let (s, c_a) = roll.sin_cos();
        let right = f * (size * 0.55);
        let up = (up_ref * c_a + side_ref * s) * (size * 0.62);
        let p = [
            center - right - up,
            center + right - up,
            center + right + up,
            center - right + up,
        ];
        let uv = [
            vec2(UV_CRESCENT.x, UV_CRESCENT.y + UV_CRESCENT.h),
            vec2(UV_CRESCENT.x + UV_CRESCENT.w, UV_CRESCENT.y + UV_CRESCENT.h),
            vec2(UV_CRESCENT.x + UV_CRESCENT.w, UV_CRESCENT.y),
            vec2(UV_CRESCENT.x, UV_CRESCENT.y),
        ];
        self.quad_uv(p, uv, col, Vec4::ZERO);
    }

    /// Camera-facing scrolling plasma beam ribbon (plus orthogonal rib for 3D volume).
    fn beam_ribbon(
        &mut self,
        a: Vec3,
        b: Vec3,
        width: f32,
        cam_pos: Vec3,
        uv_len: f32,
        col: Color,
    ) {
        let axis = b - a;
        let len = axis.length();
        if len < 0.05 {
            return;
        }
        let dir_v = axis / len;
        let mid = (a + b) * 0.5;
        let view = (cam_pos - mid).normalize_or_zero();
        let side1 = dir_v
            .cross(view)
            .try_normalize()
            .unwrap_or_else(|| dir_v.any_orthonormal_vector());
        let side2 = dir_v.cross(side1).normalize_or_zero();
        let uv = [
            vec2(0., 0.),
            vec2(uv_len, 0.),
            vec2(uv_len, 1.),
            vec2(0., 1.),
        ];
        for side in [side1, side2] {
            let off = side * (width * 0.5);
            self.quad_uv([a - off, b - off, b + off, a + off], uv, col, Vec4::ZERO);
        }
    }

    /// Elongated starburst glint for spark particles oriented along their velocity.
    fn spark_streak(&mut self, pos: Vec3, vel: Vec3, size: f32, cam_pos: Vec3, col: Color) {
        let d = vel.try_normalize().unwrap_or(Vec3::Y);
        let view = (cam_pos - pos).normalize_or_zero();
        let side = d
            .cross(view)
            .try_normalize()
            .unwrap_or_else(|| d.any_orthonormal_vector());
        let along = d * (size * 2.2);
        let across = side * (size * 0.95);
        let p = [
            pos - along - across,
            pos + along - across,
            pos + along + across,
            pos - along + across,
        ];
        let uv = [
            vec2(UV_STARBURST.x, UV_STARBURST.y + UV_STARBURST.h),
            vec2(
                UV_STARBURST.x + UV_STARBURST.w,
                UV_STARBURST.y + UV_STARBURST.h,
            ),
            vec2(UV_STARBURST.x + UV_STARBURST.w, UV_STARBURST.y),
            vec2(UV_STARBURST.x, UV_STARBURST.y),
        ];
        self.quad_uv(p, uv, col, Vec4::ZERO);
    }

    /// Curved translucent hexagonal shield wall guarding a Boxue section.
    #[allow(clippy::too_many_arguments)]
    fn hex_dome_arc(
        &mut self,
        center: Vec2,
        yaw: f32,
        width: f32,
        height: f32,
        r: f32,
        t: f32,
        col: Color,
    ) {
        let base_y = ground(center) + 0.4;
        let segs = 12;
        for i in 0..segs {
            let u0 = i as f32 / segs as f32;
            let u1 = (i + 1) as f32 / segs as f32;
            let a0 = yaw + (u0 - 0.5) * width;
            let a1 = yaw + (u1 - 0.5) * width;
            let p0 = xyz(center + pt(a0.sin(), a0.cos()) * r, base_y);
            let p1 = xyz(center + pt(a1.sin(), a1.cos()) * r, base_y);
            let breathe = 1.0 + 0.04 * (t * 5.0 + u0 * PI).sin();
            let h = height * breathe;
            let uv = [
                vec2(
                    UV_HEX_SHATTER.x + u0 * UV_HEX_SHATTER.w,
                    UV_HEX_SHATTER.y + UV_HEX_SHATTER.h,
                ),
                vec2(
                    UV_HEX_SHATTER.x + u1 * UV_HEX_SHATTER.w,
                    UV_HEX_SHATTER.y + UV_HEX_SHATTER.h,
                ),
                vec2(UV_HEX_SHATTER.x + u1 * UV_HEX_SHATTER.w, UV_HEX_SHATTER.y),
                vec2(UV_HEX_SHATTER.x + u0 * UV_HEX_SHATTER.w, UV_HEX_SHATTER.y),
            ];
            self.quad_uv(
                [p0, p1, p1 + Vec3::Y * h, p0 + Vec3::Y * h],
                uv,
                col,
                Vec4::ZERO,
            );
        }
    }
}

fn col_a(hex: u32, a: f32) -> Color {
    let base = c(hex);
    Color::new(base.r, base.g, base.b, a.clamp(0., 1.))
}

#[inline]
fn smoothstep_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn color_lerp(a: Color, b: Color, t: f32) -> Color {
    let u = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * u,
        a.g + (b.g - a.g) * u,
        a.b + (b.b - a.b) * u,
        a.a + (b.a - a.a) * u,
    )
}

/// Smoothly shaded oval primitive with per-vertex analytical normals via shared-vertex indexed grid.
#[allow(clippy::too_many_arguments)]
fn frog_oval(
    batch: &mut VfxBatch,
    center: Vec3,
    r: Vec3,
    segs_u: usize,
    segs_v: usize,
    col: Color,
    solid: f32,
    xf: impl Fn(Vec3) -> Vec3,
    nf: impl Fn(Vec3) -> Vec3,
) {
    let uv = vec2(0.14, 0.14);
    batch.push_smooth_grid(segs_u, segs_v, |i, j| {
        let a = i as f32 * TAU / segs_u as f32;
        let b = (j as f32 / segs_v as f32 - 0.5) * PI;
        let v = vec3(a.sin() * b.cos(), b.sin(), a.cos() * b.cos());
        let p = xf(center + v * r);
        let n_local = if j == 0 {
            Vec3::NEG_Y
        } else if j == segs_v {
            Vec3::Y
        } else {
            (v / r).normalize_or_zero()
        };
        (p, uv, col, nf(n_local).extend(solid))
    });
}

/// Seamless curved tube lofted along a quadratic Bezier with parallel-transported Bishop frames,
/// smooth analytical per-vertex normals, smooth per-vertex color gradient, and optional dome tip cap.
#[allow(clippy::too_many_arguments)]
fn frog_smooth_tube(
    batch: &mut VfxBatch,
    p0: Vec3,
    ctrl: Vec3,
    p1: Vec3,
    segs_t: usize,
    segs_r: usize,
    cap_end: bool,
    radius_fn: impl Fn(f32) -> f32,
    color_fn: impl Fn(f32) -> Color,
    xf: impl Fn(Vec3) -> Vec3,
    nf: impl Fn(Vec3) -> Vec3,
) {
    let bez_pos = |t: f32| {
        let u = 1.0 - t;
        p0 * (u * u) + ctrl * (2.0 * u * t) + p1 * (t * t)
    };
    let bez_vel = |t: f32| (ctrl - p0) * (2.0 * (1.0 - t)) + (p1 - ctrl) * (2.0 * t);

    let mut samples: [RingSample; 24] = std::array::from_fn(|_| RingSample {
        pos: Vec3::ZERO,
        tan: Vec3::Y,
        n_f: Vec3::X,
        b_f: Vec3::Z,
        r: 0.0,
        dr_dt: 0.0,
        speed: 1.0,
        col: WHITE,
    });
    debug_assert!(segs_t < samples.len());
    let mut prev_t = Vec3::Y;
    let mut frame_n = Vec3::X;
    for (k, slot) in samples.iter_mut().take(segs_t + 1).enumerate() {
        let t = k as f32 / segs_t as f32;
        let pos = bez_pos(t);
        let vel = bez_vel(t);
        let speed = vel.length().max(0.001);
        let tan = vel / speed;
        let (n_f, b_f) = if k == 0 {
            let n0 = tan.any_orthonormal_vector();
            let b0 = tan.cross(n0).normalize_or_zero();
            (n0, b0)
        } else {
            let q = Quat::from_rotation_arc(prev_t, tan);
            let n_rot = q * frame_n;
            let b_rot = tan.cross(n_rot).normalize_or_zero();
            let n_orth = b_rot.cross(tan).normalize_or_zero();
            (n_orth, b_rot)
        };
        prev_t = tan;
        frame_n = n_f;
        let t0 = (t - 0.005).max(0.0);
        let t1 = (t + 0.005).min(1.0);
        let r = radius_fn(t).max(0.01);
        let dr_dt = (radius_fn(t1) - radius_fn(t0)) / (t1 - t0).max(0.001);
        *slot = RingSample {
            pos,
            tan,
            n_f,
            b_f,
            r,
            dr_dt,
            speed,
            col: color_fn(t),
        };
    }

    let cap_rings = if cap_end { 4usize } else { 0usize };
    let total_rows = segs_t + cap_rings;
    let end = &samples[segs_t];
    let uv = vec2(0.14, 0.14);

    batch.push_smooth_grid(segs_r, total_rows, |i, j| {
        let u = i as f32 * TAU / segs_r as f32;
        let (su, cu) = u.sin_cos();
        if j <= segs_t {
            let s = &samples[j];
            let radial = s.n_f * cu + s.b_f * su;
            let p_local = s.pos + radial * s.r;
            let n_local = (radial * s.speed - s.tan * s.dr_dt).normalize_or_zero();
            (xf(p_local), uv, s.col, nf(n_local).extend(1.0))
        } else {
            let cj = j - segs_t;
            let phi = (cj as f32 / cap_rings as f32) * (PI * 0.5);
            let (sp, cp) = phi.sin_cos();
            let radial = end.n_f * cu + end.b_f * su;
            let p_local = end.pos + radial * (end.r * cp) + end.tan * (end.r * sp);
            let n_local = if cj == cap_rings {
                end.tan
            } else {
                (radial * cp + end.tan * sp).normalize_or_zero()
            };
            (xf(p_local), uv, end.col, nf(n_local).extend(1.0))
        }
    });
}

fn fill_frog_skin_mesh(batch: &mut VfxBatch, rig: &frog::FrogRig, detail: bool) {
    let pose = naiwa::Pose::new(rig);
    for part in naiwa::parts(detail) {
        batch.reserve(part.vertices.len(), part.indices.len());
        let base = batch.vertices.len() as u16;
        batch
            .vertices
            .extend(part.vertices.iter().map(|v| pose.vertex(v)));
        batch.indices.extend(part.indices.iter().map(|i| base + *i));
    }
}

// Keep the original 137,658 triangles for portraits and zoomed views.
// Select cheaper batches from each juvenile's actual projected height.
fn visible_minis(
    raid: &Raid,
    cam_pos: Vec3,
    forward: Vec3,
    focal: f32,
    lite: bool,
) -> impl Iterator<Item = (&MiniFrog, usize)> + Clone {
    // A swarm may surround the camera. Give the biggest on-axis subject the
    // full mesh and cap the other close subjects at the second level.
    let visible = raid.mini_frogs().iter().filter_map(move |mf| {
        let delta = mf.center() - cam_pos;
        let depth = delta.dot(forward);
        let distance = delta.length().max(0.1);
        if distance > 230. || depth < -0.6 * mf.height() {
            return None;
        }
        let height = mf.height() * focal / distance;
        let score = height * (depth / distance).clamp(0., 1.);
        Some((mf, height, score))
    });
    let focus = visible
        .clone()
        .filter(|(_, h, _)| little::level(*h, lite) == 0)
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(mf, _, _)| mf.id);
    visible.map(move |(mf, height, _)| (mf, little::level(height, lite || Some(mf.id) != focus)))
}

fn fill_mini_frogs_mesh(
    batch: &mut VfxBatch,
    raid: &Raid,
    cam_pos: Vec3,
    forward: Vec3,
    focal: f32,
    lite: bool,
) {
    for (mf, lod) in visible_minis(raid, cam_pos, forward, focal, lite) {
        let pose = little::Hop::new(mf);
        for part in little::parts(lod) {
            batch.reserve(part.vertices.len(), part.indices.len());
            let base = batch.vertices.len() as u16;
            batch
                .vertices
                .extend(part.vertices.iter().map(|v| pose.vertex(v, part.material)));
            batch.indices.extend(part.indices.iter().map(|i| base + *i));
        }
    }
}

/// Fitted thermal silhouette capsules over Assimilated Classmates so they blaze cyan-gold-hot in IR mode.
fn fill_assimilated_thermal_mesh(batch: &mut VfxBatch, raid: &Raid, cam_pos: Vec3) {
    let id_nf = |n: Vec3| n;
    for st in raid.assimilated_students() {
        let base_gy = ground(st.pos);
        let root = xyz(st.pos, base_gy);
        if root.distance_squared(cam_pos) > 260.0 * 260.0 {
            continue;
        }
        let rot = Quat::from_rotation_y(-st.yaw);
        let xf = |p: Vec3| root + rot * p;
        let nf = |n: Vec3| (rot * n).normalize_or_zero();
        let sway = (st.phase * 5.0).sin() * 0.08;
        let tint = color_lerp(
            c(0x40ffe8),
            c(0xffdf4a),
            (st.hit_flash * 4.0).clamp(0.0, 1.0),
        );
        // Torso & shoulders silhouette.
        frog_oval(
            batch,
            vec3(0.0, 1.05, 0.0),
            vec3(0.28, 0.44, 0.21),
            8,
            6,
            tint,
            1.0,
            xf,
            nf,
        );
        // Head.
        frog_oval(
            batch,
            vec3(sway * 0.4, 1.62, 0.02),
            vec3(0.18, 0.20, 0.18),
            8,
            6,
            tint,
            1.0,
            xf,
            nf,
        );
        // Legs.
        for side in [-0.11f32, 0.11f32] {
            let stride = (st.phase * 6.0).sin() * 0.16 * side.signum();
            frog_oval(
                batch,
                vec3(side, 0.36, stride),
                vec3(0.10, 0.38, 0.11),
                6,
                4,
                tint,
                1.0,
                xf,
                nf,
            );
        }
        // Parasite frog-hat core sitting on head.
        frog_oval(
            batch,
            vec3(sway * 0.4, 1.88, 0.0),
            vec3(0.24, 0.13, 0.24),
            8,
            5,
            c(0xffe654),
            1.0,
            xf,
            id_nf,
        );
    }
}

// 2x2 atlas UV quadrants with slight inset to avoid mip bleeding across seams.
const QUAD_TL: [f32; 4] = [0.02, 0.02, 0.48, 0.48];
const QUAD_TR: [f32; 4] = [0.52, 0.02, 0.98, 0.48];
const QUAD_BL: [f32; 4] = [0.02, 0.52, 0.48, 0.98];
const QUAD_BR: [f32; 4] = [0.52, 0.52, 0.98, 0.98];

/// Supply the equipment viewer with the same geometry used at run time.
/// No GPU resource is needed until the menu submits the projected triangles.
pub(crate) fn case_mesh(id: usize, knife: bool) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(None);
    if knife {
        blades::display(&mut batch, id as u8);
    } else {
        let pose = WeaponPose {
            origin: Vec3::ZERO,
            rot: Quat::from_rotation_y(-PI * 0.5),
            scale: 1.,
            muzzle: Vec3::ZERO,
            grip_r: Vec3::ZERO,
            grip_l: Vec3::ZERO,
            optic: None,
            pump_slide: 0.,
        };
        arsenal::paint(&mut batch, &pose, id, 0.);
    }
    batch.finish_collected()
}

pub(crate) fn painted_blade(id: u8, skin: u8) -> Vec<Mesh> {
    if skin == 0 {
        return case_mesh(id as usize, true);
    }
    let mut batch = VfxBatch::new_collector(None);
    blades::display_skin(&mut batch, id, skin);
    batch.finish_collected()
}

pub(crate) fn glove_sample(id: u8) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(None);
    let hand = hands::Hand::free(
        Vec3::ZERO,
        hands::Frame {
            x: Vec3::X,
            y: Vec3::Y,
            z: Vec3::Z,
        },
        0.,
    );
    hand.paint(&mut batch, hand.wrist + vec3(-0.14, -0.16, 0.10), id);
    batch.finish_collected()
}

pub(crate) fn fitting_mesh(blade: u8, glove: u8, skin: u8, elapsed: Option<f32>) -> Vec<Mesh> {
    let r = Raid::fitting(blade, glove, skin, elapsed);
    let view = Some((Vec3::ZERO, Vec3::NEG_Z, Vec3::X, Vec3::Y));
    let mut batch = VfxBatch::new_collector(None);
    fill_fp_viewmodel_meshes(&mut batch, &r, view);
    fill_fp_arms_meshes(&mut batch, &r, view);
    batch.finish_collected()
}

pub(super) struct WeaponPose {
    pub origin: Vec3,
    pub rot: Quat,
    pub scale: f32,
    pub muzzle: Vec3,
    pub grip_r: Vec3,
    pub grip_l: Vec3,
    pub optic: Option<Vec3>,
    pub pump_slide: f32,
}

type ViewBasis = (Vec3, Vec3, Vec3, Vec3);

fn fp_basis(raid: &Raid, view: Option<ViewBasis>) -> ViewBasis {
    view.unwrap_or_else(|| {
        let (sp, cp) = (0.06 + raid.player_pitch).clamp(-1.35, 1.35).sin_cos();
        let cf = xyz(dir(raid.player_yaw) * cp, -sp).normalize_or_zero();
        let cr = cf.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let cu = cr.cross(cf).normalize_or_zero();
        (xyz(raid.player, raid.player_eye_h), cf, cr, cu)
    })
}

pub(super) fn compute_weapon_pose(
    raid: &Raid,
    kind: FirearmKind,
    first_person: bool,
    cam_override: Option<(Vec3, Vec3, Vec3, Vec3)>,
) -> WeaponPose {
    let pump_slide = if kind == FirearmKind::Shotgun {
        (raid.pump_anim * PI).sin() * 0.13
    } else {
        0.0
    };
    let (_, _, muzzle_loc) = kind.fp_pose();
    let gun = raid.gun_id(kind);
    let muzzle_loc = gun.map_or(muzzle_loc, arsenal::muzzle);
    let (gr_loc, gl_base) = kind.grip_locals();
    let gl_loc = vec3(gl_base.x, gl_base.y, gl_base.z + pump_slide);

    let (origin, rot, scale) = if first_person {
        let (cam_pos, cam_fwd, cam_right, cam_up) = fp_basis(raid, cam_override);
        let cam_rot = Quat::from_mat3(&Mat3::from_cols(cam_right, cam_up, -cam_fwd));
        let ads_k = ease(raid.ads);
        let (hip_off, ads_off, _) = kind.fp_pose();
        let mut off = hip_off.lerp(ads_off, ads_k);
        let walk_w = (raid.speed / 6.5).clamp(0.0, 1.0);
        let bob_s = 1.0 - 0.94 * ads_k;
        let sway_s = 1.0 - 0.92 * ads_k;
        off.x += (raid.stride - 0.32).cos() * 0.012 * walk_w * bob_s + raid.sway.x * sway_s;
        off.y += (2. * raid.stride - 0.52).cos() * 0.008 * walk_w * bob_s
            + (raid.time * 2.1).sin() * 0.0025 * bob_s
            + raid.sway.y * sway_s;
        let bolt = sniper::BoltPose::new(raid, kind);
        // Shoulder the rifle slightly left to expose the working side during the cycle.
        off += bolt.shoulder * vec3(-0.175, 0.045, 0.068);
        let draw_u = 1.0 - ease(raid.equip_anim);
        // Turn the model about its receiver. Hands, muzzle and optic
        // use the same transform as the magazine throughout the motion.
        let t = raid.inspection();
        let inspect = ease((t / 0.38).min(1.)) * ease(((2.1 - t) / 0.38).clamp(0., 1.));
        let load = (raid.reload_progress() * PI).sin();
        let tilt = (t * 3.8).sin();
        if gun == Some(3) {
            off.x += 0.15 * ads_k;
        }
        off +=
            inspect * vec3(-0.065, 0.123 + tilt * 0.018, 0.166) + load * vec3(-0.075, 0.137, 0.059);
        off.y -= draw_u * 0.24;
        off.z -= raid.recoil_z * (1.0 - 0.45 * ads_k);
        let run = raid.run_pose();
        let swing = raid.stride.sin();
        off += run
            * vec3(
                -0.043 + 0.021 * swing,
                -0.055 + 0.012 * (2. * raid.stride).cos(),
                0.036 - 0.018 * swing,
            );
        let o = cam_pos + cam_right * off.x + cam_up * off.y + cam_fwd * off.z;
        let r = cam_rot
            * Quat::from_rotation_y(run * (0.54 + 0.075 * swing))
            * Quat::from_rotation_z(run * (-0.36 + 0.07 * raid.stride.cos()))
            * Quat::from_rotation_x(run * 0.14)
            * Quat::from_rotation_y(inspect * (0.93 + 0.16 * tilt) + load * 0.36)
            * Quat::from_rotation_z(inspect * (-0.17 + 0.33 * tilt) + load * 0.73)
            * Quat::from_rotation_z(0.34 * bolt.shoulder)
            * Quat::from_rotation_y(0.095 * bolt.shoulder)
            * Quat::from_rotation_x(raid.recoil_pitch * (1.0 - 0.55 * ads_k) - draw_u * 0.42)
            * Quat::from_rotation_z(
                raid.recoil_roll * (1.0 - 0.85 * ads_k) - draw_u * 0.18
                    + raid.sway.x * 1.1 * sway_s
                    + raid.stride.sin() * walk_w * bob_s * 0.019,
            );
        (o, r, 0.82)
    } else {
        let aim_yaw = raid.player_face;
        let aim_pitch = raid.player_pitch.clamp(-0.95, 0.95);
        let fwd = dir(aim_yaw);
        let right = fwd.perp();
        // Pivot around the firing shoulder. The body uses these same grip
        // transforms, including recoil and the sliding shotgun fore-end.
        let pace = (raid.speed / 6.5).min(1.) * (1. - 0.85 * ease(raid.ads));
        let sway = (raid.stride - 0.21).cos() * pace;
        let rise = (raid.stride * 2. - 0.38).cos() * pace;
        let shoulder = xyz(
            raid.player + right * (0.132 + 0.021 * sway + raid.lean * 0.34) + fwd * 0.055,
            raid.shoulder_height() - 0.082 + 0.023 * rise + 0.004 * (raid.time * 1.86).sin(),
        );
        let r = Quat::from_rotation_y(-aim_yaw)
            * Quat::from_rotation_x(-aim_pitch + raid.recoil_pitch * 0.65 + 0.016 * rise)
            * Quat::from_rotation_z(-0.035 * sway + raid.recoil_roll - raid.lean * 0.14);
        let o = shoulder + r * vec3(0., 0., -0.25 + raid.recoil_z * 0.55);
        (o, r, 0.82)
    };

    WeaponPose {
        origin,
        rot,
        scale,
        muzzle: origin + rot * (muzzle_loc * scale),
        grip_r: origin + rot * (gr_loc * scale),
        grip_l: origin + rot * (gl_loc * scale),
        optic: kind.optic_local().map(|p| origin + rot * (p * scale)),
        pump_slide,
    }
}

fn solve_two_bone_ik(sh: Vec3, hand: Vec3, upper: f32, fore: f32, pole_hint: Vec3) -> Vec3 {
    let d_vec = hand - sh;
    let d = d_vec.length().clamp(0.05, upper + fore - 0.004);
    let dir_v = d_vec / d_vec.length().max(0.001);
    let cos_a = ((upper * upper + d * d - fore * fore) / (2.0 * upper * d)).clamp(-0.99, 0.99);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let pole_perp = (pole_hint - dir_v * pole_hint.dot(dir_v))
        .try_normalize()
        .unwrap_or_else(|| dir_v.any_orthonormal_vector());
    sh + dir_v * (upper * cos_a) + pole_perp * (upper * sin_a)
}

fn draw_reflex_frame(
    b: &mut VfxBatch,
    origin: Vec3,
    rot: Quat,
    scale: f32,
    center: Vec3,
    accent: Color,
) {
    let pt_w = |p: Vec3| origin + rot * (p * scale);
    // Open tactical holo/reflex sight housing (base rail + left/right walls + top hood) with clear window!
    b.push_box_uv(
        pt_w(center + vec3(0., -0.022, 0.)),
        vec3(0.054, 0.012, 0.14) * scale,
        rot,
        QUAD_BR,
        accent,
    );
    b.push_box_uv(
        pt_w(center + vec3(-0.025, 0.002, 0.)),
        vec3(0.008, 0.044, 0.068) * scale,
        rot,
        QUAD_TL,
        Color::new(0.24, 0.27, 0.30, 1.0),
    );
    b.push_box_uv(
        pt_w(center + vec3(0.025, 0.002, 0.)),
        vec3(0.008, 0.044, 0.068) * scale,
        rot,
        QUAD_TL,
        Color::new(0.24, 0.27, 0.30, 1.0),
    );
    b.push_box_uv(
        pt_w(center + vec3(0., 0.024, 0.)),
        vec3(0.056, 0.008, 0.068) * scale,
        rot,
        QUAD_TL,
        accent,
    );
}

fn push_textured_firearm(
    batch: &mut VfxBatch,
    kind: FirearmKind,
    origin: Vec3,
    rot: Quat,
    scale: f32,
    spin: f32,
    pump_slide: f32,
) {
    let pt_w = |p: Vec3| origin + rot * (p * scale);
    let box_part = |b: &mut VfxBatch, p: Vec3, sz: Vec3, uv: [f32; 4], tint: Color| {
        b.push_box_uv(pt_w(p), sz * scale, rot, uv, tint);
    };
    let cyl_part = |b: &mut VfxBatch,
                    a: Vec3,
                    e: Vec3,
                    r0: f32,
                    r1: f32,
                    uv: [f32; 4],
                    tint: Color,
                    sides: usize| {
        b.push_cyl_uv(pt_w(a), pt_w(e), r0 * scale, r1 * scale, uv, tint, sides);
    };
    match kind {
        FirearmKind::AssaultRifle => {
            box_part(
                batch,
                vec3(0., 0.04, 0.0),
                vec3(0.088, 0.12, 0.64),
                QUAD_TL,
                WHITE,
            );
            cyl_part(
                batch,
                vec3(0., 0.06, -0.30),
                vec3(0., 0.06, -0.82),
                0.026,
                0.021,
                QUAD_TL,
                WHITE,
                10,
            );
            box_part(
                batch,
                vec3(0., 0.055, -0.46),
                vec3(0.075, 0.082, 0.30),
                QUAD_TL,
                Color::new(0.86, 0.90, 0.95, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.095, -0.06),
                vec3(0.058, 0.23, 0.115),
                QUAD_TL,
                Color::new(0.72, 0.85, 0.92, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.08, 0.16),
                vec3(0.055, 0.17, 0.085),
                QUAD_TR,
                Color::new(0.45, 0.48, 0.52, 1.0),
            );
            box_part(
                batch,
                vec3(0., 0.015, 0.39),
                vec3(0.078, 0.145, 0.28),
                QUAD_TL,
                Color::new(0.75, 0.78, 0.82, 1.0),
            );
            draw_reflex_frame(
                batch,
                origin,
                rot,
                scale,
                vec3(0., 0.127, -0.08),
                c(kind.color()),
            );
        }
        FirearmKind::Smg => {
            // Compact tactical SMG with vertical extended stick mag & foregrip
            box_part(
                batch,
                vec3(0., 0.04, 0.02),
                vec3(0.082, 0.11, 0.44),
                QUAD_TL,
                WHITE,
            );
            cyl_part(
                batch,
                vec3(0., 0.055, -0.18),
                vec3(0., 0.055, -0.50),
                0.024,
                0.022,
                QUAD_TL,
                WHITE,
                10,
            );
            box_part(
                batch,
                vec3(0., -0.14, -0.08),
                vec3(0.044, 0.30, 0.068),
                QUAD_TL,
                Color::new(0.72, 0.88, 1.0, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.07, -0.22),
                vec3(0.044, 0.13, 0.055),
                QUAD_TR,
                Color::new(0.42, 0.45, 0.50, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.06, 0.14),
                vec3(0.050, 0.14, 0.075),
                QUAD_TR,
                Color::new(0.45, 0.48, 0.52, 1.0),
            );
            box_part(
                batch,
                vec3(0., 0.02, 0.29),
                vec3(0.058, 0.11, 0.20),
                QUAD_TL,
                Color::new(0.68, 0.72, 0.78, 1.0),
            );
            draw_reflex_frame(
                batch,
                origin,
                rot,
                scale,
                vec3(0., 0.117, -0.02),
                c(kind.color()),
            );
        }
        FirearmKind::Shotgun => {
            box_part(
                batch,
                vec3(0., 0.045, 0.06),
                vec3(0.095, 0.115, 0.44),
                QUAD_TL,
                WHITE,
            );
            cyl_part(
                batch,
                vec3(0., 0.082, -0.14),
                vec3(0., 0.082, -0.78),
                0.033,
                0.031,
                QUAD_TL,
                WHITE,
                10,
            );
            cyl_part(
                batch,
                vec3(0., 0.022, -0.14),
                vec3(0., 0.022, -0.70),
                0.028,
                0.026,
                QUAD_TL,
                Color::new(0.82, 0.82, 0.85, 1.0),
                10,
            );
            // Animated wooden pump forend slides backward along +Z during pump cycle
            box_part(
                batch,
                vec3(0., 0.018, -0.37 + pump_slide),
                vec3(0.095, 0.092, 0.28),
                QUAD_TR,
                Color::new(1.0, 0.95, 0.88, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.005, 0.39),
                vec3(0.088, 0.148, 0.33),
                QUAD_TR,
                WHITE,
            );
            draw_reflex_frame(
                batch,
                origin,
                rot,
                scale,
                vec3(0., 0.115, -0.08),
                c(kind.color()),
            );
        }
        FirearmKind::SniperRifle => {
            // Long-barrel anti-materiel sniper rifle with large optical scope & muzzle brake
            box_part(
                batch,
                vec3(0., 0.035, 0.05),
                vec3(0.088, 0.11, 0.68),
                QUAD_TL,
                WHITE,
            );
            cyl_part(
                batch,
                vec3(0., 0.06, -0.28),
                vec3(0., 0.06, -1.16),
                0.028,
                0.022,
                QUAD_TL,
                WHITE,
                10,
            );
            box_part(
                batch,
                vec3(0., 0.06, -1.18),
                vec3(0.072, 0.055, 0.12),
                QUAD_TL,
                Color::new(0.75, 0.82, 0.90, 1.0),
            );
            cyl_part(
                batch,
                vec3(0., 0.155, 0.12),
                vec3(0., 0.155, -0.34),
                0.036,
                0.044,
                QUAD_TL,
                Color::new(0.82, 0.92, 1.0, 1.0),
                10,
            );
            box_part(
                batch,
                vec3(0., 0.155, -0.35),
                vec3(0.048, 0.048, 0.04),
                QUAD_BR,
                c(kind.color()),
            );
            box_part(
                batch,
                vec3(0., -0.075, -0.02),
                vec3(0.058, 0.16, 0.14),
                QUAD_TL,
                Color::new(0.62, 0.68, 0.74, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.06, 0.22),
                vec3(0.052, 0.15, 0.08),
                QUAD_TR,
                Color::new(0.45, 0.48, 0.52, 1.0),
            );
            box_part(
                batch,
                vec3(0., 0.01, 0.50),
                vec3(0.082, 0.15, 0.34),
                QUAD_TL,
                Color::new(0.70, 0.74, 0.80, 1.0),
            );
        }
        FirearmKind::Minigun => {
            // Heavy six-barrel rotary Gatling minigun with ammo drum & top carry handle
            cyl_part(
                batch,
                vec3(0., 0.03, 0.24),
                vec3(0., 0.03, -0.18),
                0.135,
                0.135,
                QUAD_TL,
                WHITE,
                12,
            );
            for i in 0..6 {
                let a = spin + i as f32 * TAU / 6.;
                let off = vec3(a.cos() * 0.065, 0.03 + a.sin() * 0.065, 0.);
                cyl_part(
                    batch,
                    off + vec3(0., 0., -0.16),
                    off + vec3(0., 0., -0.92),
                    0.019,
                    0.019,
                    QUAD_TL,
                    WHITE,
                    6,
                );
            }
            // Glowing golden heat clamp rings around barrel cluster
            cyl_part(
                batch,
                vec3(0., 0.03, -0.44),
                vec3(0., 0.03, -0.50),
                0.095,
                0.095,
                QUAD_BL,
                c(kind.color()),
                12,
            );
            cyl_part(
                batch,
                vec3(0., 0.03, -0.78),
                vec3(0., 0.03, -0.84),
                0.095,
                0.095,
                QUAD_BL,
                c(kind.color()),
                12,
            );
            box_part(
                batch,
                vec3(0., 0.18, 0.06),
                vec3(0.045, 0.04, 0.30),
                QUAD_TL,
                Color::new(0.75, 0.78, 0.82, 1.0),
            );
            box_part(
                batch,
                vec3(0., 0.02, 0.26),
                vec3(0.06, 0.13, 0.08),
                QUAD_TR,
                Color::new(0.45, 0.48, 0.52, 1.0),
            );
            cyl_part(
                batch,
                vec3(0., -0.13, 0.04),
                vec3(0., -0.13, -0.12),
                0.10,
                0.10,
                QUAD_BR,
                WHITE,
                10,
            );
        }
        FirearmKind::GrenadeLauncher => {
            // 6-chamber revolving drum grenade launcher with chunky stubby barrel
            cyl_part(
                batch,
                vec3(0., 0.04, 0.10),
                vec3(0., 0.04, -0.18),
                0.115,
                0.115,
                QUAD_BL,
                WHITE,
                12,
            );
            cyl_part(
                batch,
                vec3(0., 0.07, -0.16),
                vec3(0., 0.07, -0.64),
                0.056,
                0.058,
                QUAD_TL,
                WHITE,
                10,
            );
            box_part(
                batch,
                vec3(0., 0.02, 0.30),
                vec3(0.078, 0.14, 0.28),
                QUAD_TL,
                Color::new(0.68, 0.72, 0.76, 1.0),
            );
            box_part(
                batch,
                vec3(0., -0.09, 0.12),
                vec3(0.052, 0.16, 0.08),
                QUAD_TR,
                Color::new(0.45, 0.45, 0.48, 1.0),
            );
            draw_reflex_frame(
                batch,
                origin,
                rot,
                scale,
                vec3(0., 0.156, -0.06),
                c(kind.color()),
            );
        }
        FirearmKind::RocketLauncher => {
            cyl_part(
                batch,
                vec3(0., 0.06, 0.58),
                vec3(0., 0.06, -0.66),
                0.088,
                0.096,
                QUAD_BL,
                WHITE,
                12,
            );
            cyl_part(
                batch,
                vec3(0., 0.06, -0.64),
                vec3(0., 0.06, -0.92),
                0.088,
                0.016,
                QUAD_TL,
                c(0xe85032),
                12,
            );
            cyl_part(
                batch,
                vec3(0., 0.06, 0.56),
                vec3(0., 0.06, 0.66),
                0.105,
                0.092,
                QUAD_TL,
                Color::new(0.75, 0.78, 0.75, 1.0),
                10,
            );
            box_part(
                batch,
                vec3(0., -0.065, 0.05),
                vec3(0.072, 0.165, 0.095),
                QUAD_TL,
                Color::new(0.65, 0.68, 0.72, 1.0),
            );
            draw_reflex_frame(
                batch,
                origin,
                rot,
                scale,
                vec3(0.10, 0.112, -0.14),
                c(kind.color()),
            );
        }
        FirearmKind::Flamethrower => {
            // Heavy industrial flamethrower with dual pressurized fuel canisters & brass nozzle
            box_part(
                batch,
                vec3(0., 0.04, 0.02),
                vec3(0.11, 0.11, 0.52),
                QUAD_TL,
                WHITE,
            );
            cyl_part(
                batch,
                vec3(0., 0.05, -0.22),
                vec3(0., 0.05, -0.84),
                0.036,
                0.048,
                QUAD_BL,
                Color::new(1.0, 0.78, 0.45, 1.0),
                10,
            );
            box_part(
                batch,
                vec3(0., -0.06, 0.20),
                vec3(0.054, 0.15, 0.08),
                QUAD_TR,
                Color::new(0.45, 0.48, 0.52, 1.0),
            );
            for sx in [-0.075, 0.075] {
                cyl_part(
                    batch,
                    vec3(sx, -0.09, 0.16),
                    vec3(sx, -0.09, -0.18),
                    0.055,
                    0.055,
                    QUAD_BL,
                    c(0xe86428),
                    10,
                );
            }
            box_part(
                batch,
                vec3(0., 0.06, -0.86),
                vec3(0.065, 0.065, 0.08),
                QUAD_BR,
                c(kind.color()),
            );
        }
    }
}

fn fill_fp_viewmodel_meshes(
    batch: &mut VfxBatch,
    raid: &Raid,
    cam_override: Option<(Vec3, Vec3, Vec3, Vec3)>,
) {
    let Mount::Grip(view) = Mount::sample(raid, fp_basis(raid, cam_override)) else {
        return;
    };
    if raid.blade_active() && !raid.finished() && !raid.player_in_vehicle {
        blades::render(batch, raid, true, Some(view));
        return;
    }
    let Some(kind) = raid.equipped_firearm else {
        return;
    };
    if raid.finished() || raid.player_in_vehicle || raid.is_scoped_view(true) {
        return;
    }
    let pose = compute_weapon_pose(raid, kind, true, Some(view));
    let barrel_spin = if kind == FirearmKind::Minigun && raid.muzzle_flash > 0. {
        raid.time * 28.
    } else {
        0.
    };
    if let Some(id) = raid.gun_id(kind) {
        arsenal::paint(batch, &pose, id, raid.reload_progress());
    } else {
        push_textured_firearm(
            batch,
            kind,
            pose.origin,
            pose.rot,
            pose.scale,
            barrel_spin,
            pose.pump_slide,
        );
    }
    sniper::hardware(batch, raid, kind, &pose);
}

#[allow(dead_code)]
pub(super) fn build_fp_viewmodel_meshes(
    raid: &Raid,
    tex: Option<&Texture2D>,
    cam_override: Option<(Vec3, Vec3, Vec3, Vec3)>,
) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(tex);
    fill_fp_viewmodel_meshes(&mut batch, raid, cam_override);
    batch.finish_collected()
}

/// Place both gloved hands on the live weapon anchors, then fit the jacket
/// sleeves to the wrists. Scoped views hide the entire assembly.
fn fill_fp_arms_meshes(
    batch: &mut VfxBatch,
    raid: &Raid,
    cam_override: Option<(Vec3, Vec3, Vec3, Vec3)>,
) {
    let knife = raid.blade_active();
    let blade = raid.blade_pose();
    if !knife && raid.equipped_firearm.is_none() {
        return;
    }
    let kind = raid.equipped_firearm.unwrap_or(FirearmKind::Smg);
    if raid.finished() || raid.player_in_vehicle || raid.is_scoped_view(true) {
        return;
    }
    let basis @ (cam_pos, cam_fwd, cam_right, cam_up) = fp_basis(raid, cam_override);
    let cam = hands::Frame {
        x: cam_right,
        y: cam_up,
        z: -cam_fwd,
    };
    let view = match Mount::sample(raid, basis) {
        Mount::Brace { t, rise, edge } => {
            for side in [-1., 1.] {
                let hand = hands::Hand::brace(cam_pos, cam, side, t, rise, edge);
                let shoulder = cam_pos + cam_right * (side * 0.31) - cam_up * 0.3 - cam_fwd * 0.08;
                let pole = cam_right * (side * 0.78) - cam_up * 0.66 - cam_fwd * 0.22;
                let elbow = solve_two_bone_ik(shoulder, hand.wrist, 0.34, 0.29, pole);
                sleeve::paint(batch, shoulder, elbow, hand.wrist, cam, side);
                hand.paint(batch, elbow, raid.outfit().0);
            }
            return;
        }
        Mount::Grip(view) => view,
    };
    let pose = if knife {
        blades::pose(raid, true, Some(view))
    } else {
        compute_weapon_pose(raid, kind, true, Some(view))
    };
    let w_right = pose.rot * Vec3::X;
    let w_up = pose.rot * Vec3::Y;
    let ads_k = ease(raid.ads);

    let grip_cam = hands::Frame {
        x: view.2,
        y: view.3,
        z: -view.1,
    };

    for side in [-1.0f32, 1.0f32] {
        let is_right = side > 0.;
        let sh = cam_pos
            + cam_right
                * (side
                    * if is_right {
                        0.38 - 0.08 * ads_k
                    } else {
                        0.34 - 0.06 * ads_k
                    })
            - cam_up * (0.34 - 0.04 * ads_k)
            - cam_fwd * 0.14;
        let palm = if knife {
            if is_right { pose.grip_r } else { pose.grip_l }
        } else if is_right {
            sniper::BoltPose::new(raid, kind).palm(&pose)
        } else if let Some(id) = raid.gun_id(kind) {
            arsenal::hand(&pose, id, raid.reload_progress())
        } else {
            pose.grip_l - w_up * 0.026 - w_right * 0.022
        };
        let pole = cam_right * (side * 0.68) - cam_up * 0.85 - cam_fwd * 0.25;
        let elbow = solve_two_bone_ik(sh, palm, 0.34, 0.32, pole);
        let fore_dir = (palm - elbow).try_normalize().unwrap_or(cam_fwd);
        let mut hand = hands::Hand::new(
            &pose,
            palm,
            palm - fore_dir * 0.067,
            is_right,
            grip_cam,
            blade.as_ref(),
        );
        let (sh, elbow) = if is_right && knife {
            let basis = Quat::from_mat3(&Mat3::from_cols(view.2, view.3, -view.1));
            blades::weapon_arm(view.0, basis, hand.wrist)
        } else {
            let free = blade.as_ref().is_some_and(|m| m.kind != 10);
            (sh, hand.support_arm(sh, pole, free))
        };
        #[cfg(test)]
        {
            let bend = hand
                .axis()
                .angle_between((hand.wrist - elbow).normalize())
                .to_degrees();
            assert!(
                bend < 36.,
                "wrist angle {bend} side {side} knife {:?} gun {kind:?}",
                blade.as_ref().map(|k| k.kind)
            );
        }
        sleeve::paint(batch, sh, elbow, hand.wrist, cam, side);
        hand.paint(batch, elbow, raid.outfit().0);
    }
}

#[allow(dead_code)]
pub(super) fn build_fp_arms_meshes(
    raid: &Raid,
    tex: Option<&Texture2D>,
    cam_override: Option<(Vec3, Vec3, Vec3, Vec3)>,
) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(tex);
    fill_fp_arms_meshes(&mut batch, raid, cam_override);
    batch.finish_collected()
}

fn field_equipment(raid: &Raid, cam: &Camera3D, first: bool, batch: &mut VfxBatch) {
    let d = (cam.target - cam.position).normalize_or_zero();
    let right = d.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
    let up = right.cross(d).normalize_or_zero();
    for (i, p) in AMMO_STATIONS.into_iter().enumerate() {
        if raid.extracting() {
            break;
        }
        let base = xyz(p, ground(p) + 0.88);
        if raid.station_cd[i] > 0. || base.distance_squared(cam.position) > 210. * 210. {
            continue;
        }
        let center = base + Vec3::Y * (1.4 + 0.10 * (raid.time * 3.).sin());
        let marker_scale = (base.distance(cam.position) * 0.018).clamp(0.5, 1.6);
        for (size, col) in [(0.19, 0x064e47), (0.12, 0x43ffd0)] {
            for axis in [right, up] {
                let half = axis * (marker_scale * (0.55 + size));
                let side = d.cross(axis) * (marker_scale * size);
                batch.quad_uv(
                    [
                        center - half - side,
                        center + half - side,
                        center + half + side,
                        center - half + side,
                    ],
                    [Vec2::ZERO; 4],
                    c(col),
                    Vec4::ZERO,
                );
            }
        }
    }
    let Some(kind) = raid.equipped_firearm else {
        return;
    };
    if !raid.laser
        || raid.player_in_vehicle
        || raid.finished()
        || raid.ir_blend() > 0.35
        || (first && raid.mantle.is_some())
    {
        return;
    }
    let gun = compute_weapon_pose(raid, kind, first, Some((cam.position, d, right, up)));
    let start = gun.muzzle + gun.rot * vec3(0.034, -0.037, 0.06);
    let end = cam.position + d * (raid.aim_range - 0.04);
    if (end - start).dot(d) <= 0. {
        return;
    }
    // Maintain a thin, readable line in sunlight without washing out the optic.
    let side = (end - start).cross(d).try_normalize().unwrap_or(right);
    let half_width = |pos: Vec3| side * (pos.distance(cam.position) * cam.fovy * 0.0011).max(0.001);
    let a = half_width(start);
    let b = half_width(end);
    batch.quad_uv(
        [start - a, end - b, end + b, start + a],
        [Vec2::ZERO; 4],
        col_a(0xff161a, 0.78),
        Vec4::ZERO,
    );
    if raid.aim_range < 119.99 {
        let r = (raid.aim_range * cam.fovy * 0.0035).max(0.006);
        batch.billboard(
            end,
            right,
            up,
            Vec2::splat(2. * r),
            PI * 0.25,
            UV_FULL,
            c(0xff1d16),
        );
        batch.billboard(
            end - d * 0.002,
            right,
            up,
            Vec2::splat(r),
            0.,
            UV_FULL,
            c(0xffe4ac),
        );
    }
}

fn fill_firearms_meshes(
    batch: &mut VfxBatch,
    raid: &Raid,
    first_person: bool,
    cam_pos: Option<Vec3>,
) {
    for (i, p) in AMMO_STATIONS.into_iter().enumerate() {
        if raid.extracting() {
            break;
        }
        let base = xyz(p, ground(p));
        if cam_pos.is_some_and(|eye| eye.distance_squared(base) > 210. * 210.) {
            continue;
        }
        let accent = if raid.station_cd[i] > 0. {
            0x7b858a
        } else {
            0x42ffca
        };
        let mut part = |x, y, z, w, h, d, col| {
            batch.push_box_uv(
                base + vec3(x, y, z),
                vec3(w, h, d),
                Quat::IDENTITY,
                QUAD_TL,
                c(col),
            )
        };
        part(0., 0.36, 0., 1.52, 0.72, 0.96, 0x326455);
        part(0., 0.78, 0., 1.60, 0.14, 1.04, accent);
        for x in [-0.58, 0.58] {
            part(x, 0.43, 0., 0.11, 0.88, 1.07, 0x27363a);
        }
        for x in [-0.17, 0., 0.17] {
            part(x, 0.38, 0., 0.09, 0.36, 0.99, 0xffce65);
        }
    }
    // 1. Tactical ordnance crates & hovering spinning 3D firearms across campus.
    for pk in &raid.pickups {
        if pk.picked {
            continue;
        }
        let gy = ground(pk.pos);
        if let Some(cp) = cam_pos
            && xyz(pk.pos, gy).distance_squared(cp) > 210.0 * 210.0
        {
            continue;
        }
        let crate_rot = Quat::from_rotation_y(-0.3);
        batch.push_box_uv(
            xyz(pk.pos, gy + 0.30),
            vec3(1.26, 0.56, 0.78),
            crate_rot,
            QUAD_BR,
            WHITE,
        );
        // Subtle tinted top lid strip indicating weapon category.
        batch.push_box_uv(
            xyz(pk.pos, gy + 0.60),
            vec3(1.18, 0.07, 0.72),
            crate_rot,
            QUAD_TL,
            c(pk.kind.color()),
        );
        let hover_y = gy + 1.24 + (raid.time * 3.1 + pk.pos.x).sin() * 0.14;
        let spin_q = Quat::from_rotation_y(-(raid.time * 1.8 + pk.pos.x * 0.1))
            * Quat::from_rotation_x(0.14);
        push_textured_firearm(
            batch,
            pk.kind,
            xyz(pk.pos, hover_y),
            spin_q,
            1.55,
            raid.time * 4.,
            0.0,
        );
    }

    // 2. Third-person player-held textured 3D firearm (first-person uses depth-cleared viewmodel pass).
    if !first_person
        && raid.ir_blend() <= 0.35
        && let Some(kind) = raid.equipped_firearm
        && !raid.finished()
        && !raid.player_in_vehicle
    {
        let pose = compute_weapon_pose(raid, kind, false, None);
        let barrel_spin = if kind == FirearmKind::Minigun && raid.muzzle_flash > 0. {
            raid.time * 28.
        } else {
            0.
        };
        if let Some(id) = raid.gun_id(kind) {
            arsenal::paint(batch, &pose, id, raid.reload_progress());
        } else {
            push_textured_firearm(
                batch,
                kind,
                pose.origin,
                pose.rot,
                pose.scale,
                barrel_spin,
                pose.pump_slide,
            );
        }
        sniper::hardware(batch, raid, kind, &pose);
    }

    if !first_person && raid.blade_active() && !raid.finished() && !raid.player_in_vehicle {
        blades::render(batch, raid, false, None);
    }
    // 3. Textured in-flight rockets & grenades.
    for pr in &raid.firearm_projs {
        if let Some(cp) = cam_pos
            && pr.pos.distance_squared(cp) > 190.0 * 190.0
        {
            continue;
        }
        if pr.kind == FirearmKind::RocketLauncher {
            let d = pr.vel.normalize_or_zero();
            batch.push_cyl_uv(
                pr.pos - d * 0.68,
                pr.pos + d * 0.12,
                0.13,
                0.13,
                QUAD_BL,
                WHITE,
                10,
            );
            batch.push_cyl_uv(
                pr.pos + d * 0.10,
                pr.pos + d * 0.36,
                0.13,
                0.02,
                QUAD_TL,
                c(0xe85032),
                10,
            );
        } else if pr.kind == FirearmKind::GrenadeLauncher {
            let q = Quat::from_rotation_x(pr.age * 11.) * Quat::from_rotation_z(pr.age * 7.);
            batch.push_box_uv(pr.pos, vec3(0.24, 0.24, 0.34), q, QUAD_BL, c(0xb5f062));
        }
    }
}

#[allow(dead_code)]
pub(super) fn build_firearms_meshes(
    raid: &Raid,
    tex: Option<&Texture2D>,
    first_person: bool,
) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(tex);
    fill_firearms_meshes(&mut batch, raid, first_person, None);
    batch.finish_collected()
}

fn fill_rubble_meshes(batch: &mut VfxBatch, raid: &Raid, cam_pos: Option<Vec3>) {
    // 1. Tumbling rigid concrete / facade / shattered glass / scorched brick collapse chunks.
    for ch in &raid.chunks {
        if let Some(cp) = cam_pos {
            let d2 = ch.pos.distance_squared(cp);
            if d2 > 165.0 * 165.0 || (ch.size.max_element() < 1.0 && d2 > 95.0 * 95.0) {
                continue;
            }
        }
        let fade = ((ch.life - ch.age) / 1.1).clamp(0.08, 1.0);
        let sz = ch.size * (0.45 + 0.55 * fade);
        let q = Quat::from_euler(EulerRot::YXZ, ch.rot.y, ch.rot.x, ch.rot.z);
        let uv = match ch.mat_idx % 4 {
            0 => QUAD_TL, // Fractured reinforced concrete with rebar
            1 => QUAD_TR, // Scorched beige campus facade stone
            2 => QUAD_BL, // Shattered teal-blue glass curtain wall
            _ => QUAD_BR, // Scorched rubble bricks
        };
        batch.push_box_uv(ch.pos, sz, q, uv, WHITE);
    }
    // 2. Persistent textured collapsed floor slabs, masonry piles, & glass panels on demolished Boxue sections.
    for (i, &lv) in raid.collapse.iter().enumerate() {
        if lv <= 0.08 {
            continue;
        }
        let pos = section(i);
        let gy = ground(pos);
        if let Some(cp) = cam_pos
            && xyz(pos, gy).distance_squared(cp) > 220.0 * 220.0
        {
            continue;
        }
        let base_yaw = Quat::from_rotation_y(-(i as f32) * 1.1);
        for j in 0..10 {
            let a = j as f32 * 2.39;
            let r = (j % 4) as f32 * 1.55 + 0.9;
            let local = vec3(
                a.sin() * r,
                (0.45 + (j % 3) as f32 * 0.38) * lv,
                a.cos() * r * 0.8,
            );
            let h = (0.85 + (j % 3) as f32 * 0.55) * lv;
            let sz = vec3(1.8 + (j % 2) as f32 * 1.0, h, 1.4 + (j % 3) as f32 * 0.45);
            let q = base_yaw
                * Quat::from_euler(
                    EulerRot::YXZ,
                    a,
                    0.22 * lv * ((j % 3) as f32 - 1.),
                    -0.18 * lv,
                );
            let uv = match j % 4 {
                0 => QUAD_TR,
                1 => QUAD_TL,
                2 => QUAD_BR,
                _ => QUAD_BL,
            };
            batch.push_box_uv(xyz(pos, gy) + base_yaw * local, sz, q, uv, WHITE);
        }
        for k in 0..4 {
            let ang = k as f32 * 1.57 + 0.35;
            let slab_local = vec3(
                ang.sin() * 4.5,
                (1.0 + (k % 2) as f32 * 0.65) * lv,
                ang.cos() * 3.2,
            );
            let q = base_yaw * Quat::from_euler(EulerRot::YXZ, ang, 0.38 * lv, -0.28 * lv);
            batch.push_box_uv(
                xyz(pos, gy) + base_yaw * slab_local,
                vec3(3.6, 0.48, 2.4),
                q,
                if k % 2 == 0 { QUAD_TL } else { QUAD_TR },
                WHITE,
            );
        }
    }
}

#[allow(dead_code)]
pub(super) fn build_rubble_meshes(raid: &Raid, tex: Option<&Texture2D>) -> Vec<Mesh> {
    let mut batch = VfxBatch::new_collector(tex);
    fill_rubble_meshes(&mut batch, raid, None);
    batch.finish_collected()
}

pub(crate) struct VfxAssets {
    rune: Texture2D,
    proj: Texture2D,
    beam: Texture2D,
    smoke: Texture2D,
    boss_skin: Texture2D,
    frog_skin: Texture2D,
    firearms_tex: Texture2D,
    rubble_tex: Texture2D,
    pub(crate) icons: Texture2D,
    pub(crate) ir_overlay: Texture2D,
    pub(crate) emblems: Texture2D,
    sonic_wave: Texture2D,
    pub(crate) terrain_icons: Texture2D,
    additive_mat: Material,
    alpha_mat: Material,
    frog_skin_mat: Material,
    lit_tex_mat: Material,
    resident_skin: std::cell::OnceCell<Option<naiwa::web::Skin>>,
    swarm: std::cell::OnceCell<Option<little::Swarm>>,
    scratch: RefCell<VfxScratch>,
}

impl VfxAssets {
    pub(crate) fn new() -> Self {
        let load = |bytes: &[u8]| {
            let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            tex.set_filter(FilterMode::Linear);
            tex
        };
        let rune = load(raid_asset!("fx_rune_circle.png"));
        let proj = load(raid_asset!("fx_projectile_orb.png"));
        let beam = load(raid_asset!("fx_beam_ribbon.png"));
        let smoke = load(raid_asset!("fx_smoke_explosion.png"));
        let frog_skin = load(raid_asset!("frog_skin.png"));
        let firearms_tex = load(raid_asset!("firearms_atlas.png"));
        let rubble_tex = load(raid_asset!("rubble_atlas.png"));
        let icons = load(raid_asset!("invasion_icons_atlas.png"));
        let ir_overlay = load(raid_asset!("ir_scope_overlay.png"));
        let emblems = load(raid_asset!("boss_emblem_atlas.png"));
        let sonic_wave = load(raid_asset!("fx_sonic_wave.png"));
        let terrain_icons = load(raid_asset!("terrain_traits_atlas.png"));

        let additive_mat = load_material(
            ShaderSource::Glsl {
                vertex: ADDITIVE_VERT,
                fragment: ADDITIVE_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Scroll", UniformType::Float2),
                    UniformDesc::new("WrapX", UniformType::Float1),
                    UniformDesc::new("Boost", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let alpha_mat = load_material(
            ShaderSource::Glsl {
                vertex: ADDITIVE_VERT,
                fragment: ALPHA_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Scroll", UniformType::Float2),
                    UniformDesc::new("Boost", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let frog_skin_mat = load_material(
            ShaderSource::Glsl {
                vertex: FROG_VERT,
                fragment: FROG_SKIN_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("WorldToNaiwa", UniformType::Mat4),
                    UniformDesc::new("Portrait", UniformType::Float4),
                    UniformDesc::new("LightDir", UniformType::Float3),
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("HitFlash", UniformType::Float1),
                    UniformDesc::new("Enrage", UniformType::Float1),
                    UniformDesc::new("Thermal", UniformType::Float1),
                    UniformDesc::new("ThermalRole", UniformType::Float1),
                    UniformDesc::new("Time", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let lit_tex_mat = load_material(
            ShaderSource::Glsl {
                vertex: FROG_VERT,
                fragment: LIT_TEX_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("LightDir", UniformType::Float3),
                    UniformDesc::new("CamPos", UniformType::Float3),
                    UniformDesc::new("SpecPower", UniformType::Float1),
                    UniformDesc::new("Thermal", UniformType::Float1),
                    UniformDesc::new("ThermalRole", UniformType::Float1),
                    UniformDesc::new("Time", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        Self {
            rune,
            proj,
            beam,
            smoke,
            boss_skin: load(raid_asset!("naiwa.png")),
            frog_skin,
            firearms_tex,
            rubble_tex,
            icons,
            ir_overlay,
            emblems,
            sonic_wave,
            terrain_icons,
            additive_mat,
            alpha_mat,
            frog_skin_mat,
            lit_tex_mat,
            resident_skin: std::cell::OnceCell::new(),
            swarm: std::cell::OnceCell::new(),
            scratch: RefCell::new(VfxScratch::new()),
        }
    }

    pub(crate) fn warm_invasion(&self) {
        // Resolve both face meshes and every juvenile detail level while loading.
        let _ = naiwa::parts(true);
        self.resident_skin.get_or_init(naiwa::web::Skin::new);
        self.swarm.get_or_init(little::Swarm::new);
    }

    pub(crate) fn draw_invasion(
        &self,
        raid: &Raid,
        cam: &Camera3D,
        lite: bool,
        first_person: bool,
    ) {
        let t = raid.time;
        let rig = raid.frog_rig();
        let cam_pos = cam.position;
        let cam_fwd = (cam.target - cam.position).normalize_or_zero();
        let cam_right = cam_fwd.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
        let cam_up = cam_right.cross(cam_fwd).normalize_or_zero();
        let enrage_f = if rig.enraged { 1.0f32 } else { 0.0f32 };
        let thermal = raid.ir_blend().clamp(0.0, 1.0);
        let mut scratch = self.scratch.borrow_mut();

        // 1. Opaque sculpted soft-clay Milk-Frog skin pass (zero per-frame heap realloc).
        gl_use_material(&self.frog_skin_mat);
        self.frog_skin_mat.set_uniform("LightDir", LIGHT_DIR);
        self.frog_skin_mat.set_uniform("CamPos", cam_pos);
        self.frog_skin_mat.set_uniform("HitFlash", rig.hit_flash);
        self.frog_skin_mat.set_uniform("Enrage", enrage_f);
        self.frog_skin_mat.set_uniform("Thermal", thermal);
        self.frog_skin_mat.set_uniform("ThermalRole", 0.0f32);
        self.frog_skin_mat.set_uniform("Time", t);
        let mut skin_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.boss_skin));
        let head = rig.upper_point(vec3(0., 23.4, 0.));
        let height = cam
            .render_target
            .as_ref()
            .map_or_else(screen_height, |rt| rt.texture.height());
        let units = 2. * (cam.fovy * 0.5).tan() / (height.max(1.) * rig.total_scale);
        let detail = !lite && head.distance(cam_pos) * units < 0.115;
        let world_to_local = Mat4::from_scale_rotation_translation(
            Vec3::splat(rig.total_scale),
            rig.yaw_quat() * rig.upper_rot_local(),
            rig.upper_point(Vec3::ZERO),
        )
        .inverse();
        let open = if rig.laughing {
            0.63 + 0.15 * rig.laugh_shudder
        } else if rig.beam_fire {
            0.69
        } else if rig.beam_charge {
            0.32
        } else {
            0.
        };
        let closed = if rig.blink || rig.staggered { 1. } else { 0. };
        self.frog_skin_mat
            .set_uniform("WorldToNaiwa", world_to_local);
        self.frog_skin_mat.set_uniform(
            "Portrait",
            vec4(closed, open, units, if detail { 1. } else { 0. }),
        );
        // In the Web build skip CPU skinning and streaming the entire sculpture
        // when even the animated bounds are outside the camera. Keep independent
        // effects, reflections, and simulation active.
        let planes = cfg!(target_arch = "wasm32").then(|| crate::scenery::frustum_planes(cam));
        let visible_sphere = |center: Vec3, radius: f32| {
            planes.as_ref().is_none_or(|p| {
                p.iter()
                    .all(|plane| plane.dot(center.extend(1.)) >= -radius)
            })
        };
        if !raid.extracting()
            && visible_sphere(rig.upper_point(Vec3::Y * 9.), 22. * rig.total_scale)
        {
            if let Some(skin) = self.resident_skin.get_or_init(naiwa::web::Skin::new) {
                skin.draw(
                    cam,
                    &rig,
                    &self.boss_skin,
                    world_to_local,
                    vec4(closed, open, units, if detail { 1. } else { 0. }),
                    thermal,
                );
            } else {
                fill_frog_skin_mesh(&mut skin_batch, &rig, detail);
            }
        }
        skin_batch.return_to(&mut scratch.general);

        // 1b. Little Naiwa uses its own solid eyes, smile and vertex colors.
        if !raid.mini_frogs().is_empty() {
            let focal = height / (2. * (cam.fovy * 0.5).tan());
            let visible = visible_minis(raid, cam_pos, cam_fwd, focal, lite)
                .filter(|(mf, _)| visible_sphere(mf.center(), 2. * mf.height()));
            let swarm = self.swarm.get_or_init(little::Swarm::new);
            if let Some(gpu) = swarm {
                gpu.draw(cam, raid, &self.frog_skin, visible.clone());
            }
            if swarm.is_none() || raid.defending() {
                self.frog_skin_mat.set_uniform("HitFlash", 0.0f32);
                self.frog_skin_mat.set_uniform("Enrage", 0.0f32);
                self.frog_skin_mat.set_uniform("ThermalRole", 2.0f32);
                let mut mf_batch =
                    VfxBatch::with_reused(&mut scratch.general, Some(&self.frog_skin));
                if swarm.is_none() {
                    fill_mini_frogs_mesh(&mut mf_batch, raid, cam_pos, cam_fwd, focal, lite);
                }
                if raid.defending() {
                    let view = geometry::Frustum::new(cam);
                    for (mf, lod) in visible {
                        if view.intersects((mf.center(), Vec3::splat(mf.height()))) {
                            troops::paint(
                                &mut mf_batch,
                                mf,
                                lod,
                                raid.troop(mf.id),
                                raid.heal_flash(mf.id),
                                cam_right,
                                cam_up,
                            );
                        }
                    }
                }
                mf_batch.return_to(&mut scratch.general);
            }
        }

        if raid.dropping() {
            gl_use_default_material();
            return;
        }

        // 1c. In IR thermal mode, overlay vivid pulsing cyan-gold bio-infection silhouettes on Assimilated Classmates.
        if thermal > 0.01 && !raid.assimilated_students().is_empty() {
            self.frog_skin_mat.set_uniform("HitFlash", 0.0f32);
            self.frog_skin_mat.set_uniform("Enrage", 0.0f32);
            self.frog_skin_mat.set_uniform("ThermalRole", 3.0f32);
            let mut st_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.frog_skin));
            fill_assimilated_thermal_mesh(&mut st_batch, raid, cam_pos);
            st_batch.return_to(&mut scratch.general);
        }

        // 2b. PBR-lit textured 3D firearms, tactical crates & distance-culled collapsing rubble slabs.
        gl_use_material(&self.lit_tex_mat);
        self.lit_tex_mat.set_uniform("LightDir", LIGHT_DIR);
        self.lit_tex_mat.set_uniform("CamPos", cam_pos);
        self.lit_tex_mat.set_uniform("SpecPower", 34.0f32);
        self.lit_tex_mat.set_uniform("Thermal", thermal);
        self.lit_tex_mat.set_uniform("ThermalRole", 1.0f32);
        self.lit_tex_mat.set_uniform("Time", t);
        let mut gun_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.firearms_tex));
        fill_firearms_meshes(&mut gun_batch, raid, first_person, Some(cam_pos));
        gun_batch.return_to(&mut scratch.general);

        self.lit_tex_mat.set_uniform("SpecPower", 14.0f32);
        let mut rubble_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.rubble_tex));
        fill_rubble_meshes(&mut rubble_batch, raid, Some(cam_pos));
        rubble_batch.return_to(&mut scratch.general);

        // 3. Additive glowing VFX passes (booms before sprites so inner cores never depth-cull outer flames).
        // `depth_write: true` stays required on miniquad-0.4.11 so `GL_DEPTH_TEST` remains enabled against walls/frog.
        let mut runes = VfxBatch::deferred(&mut scratch.runes, Some(&self.rune));
        let mut sprites = VfxBatch::deferred(&mut scratch.sprites, Some(&self.proj));
        let mut booms = VfxBatch::deferred(&mut scratch.booms, Some(&self.smoke));
        let mut beams = VfxBatch::deferred(&mut scratch.beams, Some(&self.beam));

        let g_tint = raid.group().tint;
        let py = raid.player_h;
        let player_ground = xyz(raid.player, ground(raid.player) + 0.18);
        let forward = dir(raid.player_face);
        let right = forward.perp();
        let frog_p = raid.frog_pos;
        let frog_gy = ground(frog_p);
        let boss_chest = xyz(frog_p, frog_gy + 15.2);

        // Collapse fracture cracks & holographic repair sigils on real Boxue sections.
        for (i, &lv) in raid.collapse.iter().enumerate() {
            if lv <= 0.04 {
                continue;
            }
            let pos = section(i);
            let gy = ground(pos);
            if !raid.broken[i] {
                runes.ground_disc(
                    xyz(pos, gy + 0.24),
                    8.0,
                    t * 1.4,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(COLORS[0], 0.85),
                );
                booms.billboard(
                    xyz(pos, gy + 5.0 * lv),
                    cam_right,
                    cam_up,
                    Vec2::splat(9.5 * lv),
                    t * 0.9,
                    UV_HEX_SHATTER,
                    col_a(COLORS[0], 0.55),
                );
                for k in 0..3 {
                    let a = t * 1.6 + k as f32 * TAU / 3.;
                    let base_p = xyz(pos + dir(a) * 4.5, gy + 0.3);
                    beams.beam_ribbon(
                        base_p,
                        base_p + Vec3::Y * (16. * lv),
                        1.6,
                        cam_pos,
                        1.5,
                        col_a(COLORS[0], 0.72),
                    );
                }
            } else if lv > 0.35 {
                runes.ground_disc(
                    xyz(pos, gy + 0.20),
                    6.8 * lv,
                    -t * 0.5,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff6b2c, 0.55),
                );
            }
        }

        // Crystal Shield Guard: translucent curved hexagonal barrier wall.
        if raid.guard {
            if raid.smash() && (0.65..0.65 + SMASH_HIT + 0.3).contains(&raid.cycle) {
                let target = building_anchor(raid.section_id);
                let to_center = (frog_p - target).normalize_or_zero();
                let yaw = to_center.x.atan2(to_center.y);
                booms.hex_dome_arc(target, yaw, 1.65, 20., 8.6, t, col_a(COLORS[0], 0.82));
                runes.ground_disc(
                    xyz(target, ground(target) + 0.32),
                    9.4,
                    t * 1.2,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(COLORS[0], 0.75),
                );
            } else {
                booms.hex_dome_arc(section(0), 0.35, 1.25, 17., 8.6, t, col_a(COLORS[0], 0.62));
                booms.hex_dome_arc(section(1), -0.35, 1.25, 17., 8.6, t, col_a(COLORS[0], 0.62));
            }
        }

        // Milk-Frog aura: magma rings when enraged, dizzy starbursts when staggered, boulder magma halo.
        if rig.enraged && !rig.won {
            let waist = rig.upper_point(vec3(0., 13.8, 0.3));
            let chest = rig.upper_point(vec3(0., 17.4, 0.3));
            runes.ground_disc(
                waist,
                12.8,
                t * 1.25,
                Quat::from_rotation_z(0.28),
                UV_FULL,
                col_a(0xff5a2c, 0.55),
            );
            sprites.ground_disc(
                chest,
                11.4,
                -t * 2.1,
                Quat::from_rotation_z(-0.32),
                UV_VORTEX,
                col_a(0xffcf54, 0.60),
            );
        }
        if rig.staggered && !rig.won {
            let head = rig.upper_point(vec3(0., 27.6, 0.6));
            for k in 0..5 {
                let a = t * 5.0 + k as f32 * TAU / 5.;
                let p = head
                    + vec3(
                        a.sin() * 4.5,
                        (t * 8. + k as f32).sin() * 0.4,
                        a.cos() * 4.5,
                    );
                sprites.billboard(
                    p,
                    cam_right,
                    cam_up,
                    Vec2::splat(2.8),
                    t * 6. + k as f32,
                    UV_STARBURST,
                    col_a(0xffe066, 0.95),
                );
            }
        }
        if rig.smash_u > 0.05 {
            let bp = rig.upper_point(rig.boulder_pos);
            let pulse = 0.5 + 0.5 * (t * 14.).sin();
            booms.billboard(
                bp,
                cam_right,
                cam_up,
                Vec2::splat(13.5 + 2.8 * pulse),
                t * 1.3,
                UV_MAGMA,
                col_a(0xff9230, 0.65 + 0.25 * rig.charge_u),
            );
            sprites.ground_disc(
                bp,
                8.0 + 1.5 * rig.charge_u,
                t * 2.6,
                Quat::from_rotation_x(0.45),
                UV_VORTEX,
                col_a(0xffe070, 0.72),
            );
        }

        // Boss Weak-Point Core (`弱点光核`) — pulses blazing white-hot in IR thermal mode!
        if let Some(wp_pos) = raid.weak_spot_world() {
            let pulse = 1.0 + 0.16 * (t * 11.).sin();
            let face_cam = Quat::from_rotation_arc(Vec3::Y, (cam_pos - wp_pos).normalize_or_zero());
            if thermal > 0.05 {
                let hot_boost = 1.0 + 0.45 * thermal;
                sprites.billboard(
                    wp_pos - cam_fwd * 0.22,
                    cam_right,
                    cam_up,
                    Vec2::splat(6.2 * pulse * hot_boost),
                    t * 4.2,
                    UV_STARBURST,
                    col_a(0xffffff, 0.98),
                );
                sprites.billboard(
                    wp_pos - cam_fwd * 0.34,
                    cam_right,
                    cam_up,
                    Vec2::splat(3.9 * pulse * hot_boost),
                    -t * 2.5,
                    UV_COMET_ORB,
                    col_a(0xfffde6, 1.0),
                );
                runes.ground_disc(
                    wp_pos,
                    3.8 * pulse * hot_boost,
                    -t * 3.0,
                    face_cam,
                    UV_FULL,
                    col_a(0xffe97a, 0.95),
                );
            } else {
                runes.ground_disc(
                    wp_pos,
                    3.1 * pulse,
                    t * 2.4,
                    face_cam,
                    UV_FULL,
                    col_a(0xffd84a, 0.95),
                );
                sprites.billboard(
                    wp_pos - cam_fwd * 0.12,
                    cam_right,
                    cam_up,
                    Vec2::splat(4.4 * pulse),
                    -t * 3.0,
                    UV_STARBURST,
                    col_a(0xff5238, 0.92),
                );
                sprites.billboard(
                    wp_pos - cam_fwd * 0.25,
                    cam_right,
                    cam_up,
                    Vec2::splat(2.6 * pulse),
                    t * 1.8,
                    UV_COMET_ORB,
                    col_a(0xfff4bc, 0.96),
                );
            }
        }

        // Boss Mobility / Displacement Telegraphs (Leap arc + ring, ChargeDash lane, BlinkHop trail).
        let (_, _, mob_from, mob_to) = raid.boss_mobility_state();
        match rig.mobility {
            BossMobility::Leap => {
                let dist = mob_from.distance(mob_to).max(1.0);
                let peak_h = if rig.air_h > 0.5 {
                    let denom = (rig.mobility_u * (1.0 - rig.mobility_u) * 4.0).max(0.28);
                    (rig.air_h / denom).clamp(9.0, 22.0)
                } else {
                    (dist * 0.28).clamp(9.0, 14.0)
                };
                let from_gy = ground(mob_from);
                let to_gy = ground(mob_to);
                let pulse = 1.0 + 0.10 * (t * 14.0).sin();
                // Dynamic ground aura right underneath the airborne frog tracking `rig.air_h`.
                if rig.air_h > 0.5 {
                    let air_r = 9.0 + (rig.air_h * 0.25).clamp(0.0, 9.0);
                    runes.ground_disc(
                        xyz(frog_p, frog_gy + 0.26),
                        air_r,
                        -t * 1.9,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(0xff8e30, 0.62),
                    );
                }
                // Takeoff rune + glowing landing target ring shrinking onto impact.
                runes.ground_disc(
                    xyz(mob_from, from_gy + 0.30),
                    9.5,
                    t * 1.8,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xffa638, 0.72),
                );
                runes.ground_disc(
                    xyz(mob_to, to_gy + 0.32),
                    15.5 * pulse,
                    -t * 2.4,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff4224, 0.96),
                );
                sprites.ground_disc(
                    xyz(mob_to, to_gy + 0.38),
                    (15.5 * (1.0 - rig.mobility_u * 0.75)).max(2.5),
                    t * 3.4,
                    Quat::IDENTITY,
                    UV_VORTEX,
                    col_a(0xffdf5a, 0.92),
                );
                // Graceful ground-to-ground parabolic arc sweeping cleanly under the Frog's feet.
                let segs = 12usize;
                let mut prev = xyz(mob_from, from_gy + 0.45);
                for s in 1..=segs {
                    let u = s as f32 / segs as f32;
                    let p2 = mob_from.lerp(mob_to, u);
                    let py_arc = from_gy + (to_gy - from_gy) * u + (u * PI).sin() * peak_h + 0.45;
                    let cur = xyz(p2, py_arc);
                    let col_hex = if u <= rig.mobility_u {
                        0xffe478
                    } else {
                        0xff5a2c
                    };
                    let alpha = if u <= rig.mobility_u { 0.92 } else { 0.62 };
                    beams.beam_ribbon(
                        prev,
                        cur,
                        if u <= rig.mobility_u { 2.4 } else { 1.4 },
                        cam_pos,
                        0.7,
                        col_a(col_hex, alpha),
                    );
                    prev = cur;
                }
            }
            BossMobility::ChargeDash => {
                let from_p = xyz(mob_from, ground(mob_from) + 0.55);
                let to_p = xyz(mob_to, ground(mob_to) + 0.55);
                beams.beam_ribbon(from_p, to_p, 9.5, cam_pos, 2.6, col_a(0xff3e24, 0.76));
                runes.ground_disc(
                    to_p,
                    11.5,
                    t * 3.2,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff6b2c, 0.92),
                );
                sprites.billboard(
                    xyz(frog_p, frog_gy + 7.5),
                    cam_right,
                    cam_up,
                    Vec2::splat(16.0),
                    t * 4.0,
                    UV_VORTEX,
                    col_a(0xffcf54, 0.85),
                );
            }
            BossMobility::BlinkHop => {
                let from_p = xyz(mob_from, ground(mob_from) + 6.0);
                let to_p = xyz(mob_to, ground(mob_to) + 6.0);
                beams.beam_ribbon(from_p, to_p, 4.6, cam_pos, 2.2, col_a(0x63e8ff, 0.88));
                runes.ground_disc(
                    xyz(mob_from, ground(mob_from) + 0.30),
                    8.2,
                    t * 4.0,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0x63e8ff, 0.75),
                );
                sprites.ground_disc(
                    xyz(mob_to, ground(mob_to) + 0.34),
                    9.6 * (1.0 - rig.mobility_u * 0.4),
                    -t * 4.5,
                    Quat::IDENTITY,
                    UV_VORTEX,
                    col_a(0xffe070, 0.88),
                );
            }
            BossMobility::None => {}
        }

        // Mini Milk-Frogs subtle threat rings (amber-hot beacons in IR thermal mode).
        for mf in raid.mini_frogs() {
            let m_gy = mf.floor();
            let m_pos = xyz(mf.pos, m_gy + 0.22);
            if m_pos.distance_squared(cam_pos) > 220.0 * 220.0 {
                continue;
            }
            let r_ring = if mf.elite { 1.5 } else { 1.12 };
            let ring_col = if thermal > 0.05 {
                0xffcf48
            } else if mf.elite {
                0xff6a28
            } else {
                0xffc448
            };
            runes.ground_disc(
                m_pos,
                r_ring,
                t * 2.2 + mf.id as f32,
                Quat::IDENTITY,
                UV_FULL,
                col_a(
                    ring_col,
                    if mf.elite || thermal > 0.05 {
                        0.85
                    } else {
                        0.48
                    },
                ),
            );
            if mf.elite {
                sprites.ground_disc(
                    xyz(mf.pos, m_gy + 0.28),
                    r_ring * 0.76,
                    -t * 3.2 + mf.id as f32,
                    Quat::IDENTITY,
                    UV_VORTEX,
                    col_a(0xff7224, 0.75),
                );
            }
        }

        // Assimilated Classmates: glowing green-gold frog-parasite halo/hat ring + shield dome
        // (shifts vividly cyan-gold-hot in IR thermal mode so players rescue them immediately!).
        for st in raid.assimilated_students() {
            let s_gy = ground(st.pos);
            let s_root = xyz(st.pos, s_gy);
            if s_root.distance_squared(cam_pos) > 260.0 * 260.0 {
                continue;
            }
            let shield_u = (st.shield_hp / st.max_shield_hp.max(1.0)).clamp(0.0, 1.0);
            let pulse = 0.5 + 0.5 * (t * 6.5 + st.id as f32 * 1.4).sin();
            let halo_col = if thermal > 0.05 { 0x35fff0 } else { 0x8eff48 };
            let accent_col = if thermal > 0.05 { 0xffe44d } else { 0xffd24a };
            // Parasite halo/hat ring hovering above student head.
            let hat_pos = s_root + Vec3::Y * (2.02 + 0.08 * pulse);
            runes.ground_disc(
                hat_pos,
                0.72 + 0.08 * pulse,
                t * 3.2 + st.id as f32,
                Quat::IDENTITY,
                UV_FULL,
                col_a(halo_col, 0.96),
            );
            sprites.billboard(
                hat_pos + Vec3::Y * 0.28,
                cam_right,
                cam_up,
                Vec2::splat(0.95 + 0.25 * pulse),
                -t * 2.6,
                UV_STARBURST,
                col_a(accent_col, 0.90),
            );
            // Infection shield dome & ground rescue marker ring.
            runes.ground_disc(
                s_root + Vec3::Y * 0.18,
                1.65 + 0.18 * pulse,
                -t * 1.8 + st.id as f32,
                Quat::IDENTITY,
                UV_FULL,
                col_a(halo_col, 0.85),
            );
            if shield_u > 0.05 {
                booms.billboard(
                    s_root + Vec3::Y * 1.15,
                    cam_right,
                    cam_up,
                    Vec2::splat(2.1 + 0.45 * shield_u),
                    t * 1.4,
                    UV_HEX_SHATTER,
                    col_a(halo_col, 0.40 + 0.28 * shield_u),
                );
            }
            if thermal > 0.05 {
                beams.beam_ribbon(
                    s_root + Vec3::Y * 2.1,
                    s_root + Vec3::Y * 6.5,
                    0.34,
                    cam_pos,
                    1.2,
                    col_a(0x35fff0, 0.65 * thermal),
                );
            }
        }

        // Whole-Campus Building Fire & Under-Attack Warning Rings (all 14 zones).
        for b in raid.campus_buildings() {
            let b_gy = ground(b.center);
            let b_pos = xyz(b.center, b_gy + 0.35);
            let d2 = b_pos.distance_squared(cam_pos);
            if d2 > 440.0 * 440.0 {
                continue;
            }
            if b.under_attack > 0.05 {
                let wr = (b.radius * 0.68).clamp(10.0, 42.0);
                let pulse = 1.0 + 0.08 * (t * 9.0).sin();
                runes.ground_disc(
                    b_pos,
                    wr * pulse,
                    t * 1.5 + b.id as f32,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff4224, 0.78 * (b.under_attack.clamp(0.0, 1.0))),
                );
            }
            let fire_lv = if b.broken {
                b.fire_intensity.max(0.65)
            } else {
                b.fire_intensity
            };
            if fire_lv > 0.05 {
                let spread = (b.radius * 0.38).clamp(4.0, 22.0);
                let count = if d2 > 210.0 * 210.0 { 2usize } else { 4usize };
                for k in 0..count {
                    let ang = k as f32 * 1.65 + b.id as f32 * 0.9;
                    let off = pt(ang.sin(), ang.cos()) * (spread * (0.45 + 0.25 * (k % 2) as f32));
                    let bob = (t * (1.8 + k as f32 * 0.3) + b.id as f32).sin() * 1.6;
                    let h_off = b.height * (0.28 + 0.16 * (k % 3) as f32) + bob;
                    let fp = xyz(b.center + off, b_gy + h_off);
                    let f_sz = (8.5 + 8.5 * fire_lv) * (0.85 + 0.15 * (t * 6.0 + k as f32).sin());
                    let fire_col = if thermal > 0.05 { 0xffea72 } else { 0xff7b24 };
                    booms.billboard(
                        fp,
                        cam_right,
                        cam_up,
                        Vec2::splat(f_sz),
                        t * 1.6 + k as f32,
                        if k % 2 == 0 { UV_FIREBALL } else { UV_MAGMA },
                        col_a(fire_col, 0.65 + 0.30 * fire_lv),
                    );
                }
            }
        }

        // Collectible Field Energy Crystals scattered across Boxue forecourt.
        for cr in &raid.crystals {
            let base_y = ground(cr.pos);
            let hover_y = base_y + 1.35 + (t * 3.8 + cr.pos.x * 0.4).sin() * 0.26;
            let col = cr.kind.color();
            let fade = cr.life.min(1.5) / 1.5;
            let hover_pos = xyz(cr.pos, hover_y);
            runes.ground_disc(
                xyz(cr.pos, base_y + 0.18),
                1.85,
                t * 1.5,
                Quat::IDENTITY,
                UV_FULL,
                col_a(col, 0.85 * fade),
            );
            sprites.billboard(
                hover_pos,
                cam_right,
                cam_up,
                Vec2::splat(2.25),
                t * 2.2,
                UV_COMET_ORB,
                col_a(col, 0.95 * fade),
            );
            sprites.billboard(
                hover_pos - cam_fwd * 0.12,
                cam_right,
                cam_up,
                Vec2::splat(1.55),
                -t * 3.1,
                UV_STARBURST,
                col_a(0xffffff, 0.85 * fade),
            );
        }

        // Collectible Campus Firearms glowing beacon pads & tall vertical locator pillars.
        for pk in &raid.pickups {
            if pk.picked {
                continue;
            }
            let by = ground(pk.pos);
            let col = pk.kind.color();
            let pulse = 1.0 + 0.14 * (t * 4.2 + pk.pos.x * 0.3).sin();
            let base_p = xyz(pk.pos, by + 0.20);
            runes.ground_disc(
                base_p,
                2.35 * pulse,
                t * 1.4,
                Quat::IDENTITY,
                UV_FULL,
                col_a(col, 0.90),
            );
            beams.beam_ribbon(
                base_p,
                base_p + Vec3::Y * 9.5,
                0.65,
                cam_pos,
                1.4,
                col_a(col, 0.42),
            );
            sprites.billboard(
                xyz(pk.pos, by + 1.9 + 0.2 * (t * 3.0).sin()),
                cam_right,
                cam_up,
                Vec2::splat(1.75),
                t * 2.4,
                UV_STARBURST,
                col_a(col, 0.82),
            );
        }

        // Live Firearm tracer streaks, sniper hyper-trails, flame streams & rocket exhaust plumes.
        for pr in &raid.firearm_projs {
            if raid.extracting() && pr.kind == FirearmKind::SniperRifle {
                sprites.billboard(
                    pr.pos,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.22),
                    0.52,
                    UV_STARBURST,
                    col_a(0xffe2a3, 0.92),
                );
                continue;
            }
            if pr.kind == FirearmKind::Flamethrower {
                let u = (pr.age / pr.life).clamp(0., 1.);
                let sz = 1.6 + u * 2.8;
                let fade = (1. - u * 0.85).clamp(0.15, 1.0);
                booms.billboard(
                    pr.pos,
                    cam_right,
                    cam_up,
                    Vec2::splat(sz),
                    t * 12. + pr.age * 8.,
                    UV_FIREBALL,
                    col_a(0xff7b24, fade),
                );
                sprites.billboard(
                    pr.pos - cam_fwd * 0.1,
                    cam_right,
                    cam_up,
                    Vec2::splat(sz * 0.55),
                    -t * 14.,
                    UV_COMET_ORB,
                    col_a(0xffe488, fade * 0.85),
                );
                continue;
            }
            let tail_dt = match pr.kind {
                FirearmKind::RocketLauncher => 0.085,
                FirearmKind::SniperRifle => 0.075,
                FirearmKind::GrenadeLauncher => 0.06,
                _ => 0.042,
            };
            let tail = pr.pos - pr.vel * tail_dt;
            let width = match pr.kind {
                FirearmKind::RocketLauncher => 1.35,
                FirearmKind::SniperRifle => 0.72,
                FirearmKind::GrenadeLauncher => 0.65,
                _ => 0.34,
            };
            beams.beam_ribbon(
                tail,
                pr.pos,
                width,
                cam_pos,
                2.2,
                col_a(pr.kind.color(), 0.95),
            );
            if pr.kind == FirearmKind::RocketLauncher {
                booms.billboard(
                    tail,
                    cam_right,
                    cam_up,
                    Vec2::splat(2.4),
                    t * 10.,
                    UV_FIREBALL,
                    col_a(0xffa638, 0.92),
                );
            } else {
                sprites.billboard(
                    pr.pos,
                    cam_right,
                    cam_up,
                    Vec2::splat(if pr.kind == FirearmKind::SniperRifle {
                        1.45
                    } else {
                        0.92
                    }),
                    t * 12.,
                    UV_STARBURST,
                    col_a(0xfff4cf, 0.9),
                );
            }
        }
        if !first_person
            && raid.muzzle_flash > 0.
            && !raid.player_in_vehicle
            && let Some(fk) = raid.equipped_firearm
        {
            let mp = compute_weapon_pose(raid, fk, false, None).muzzle;
            let k = (raid.muzzle_flash / 0.09).clamp(0., 1.);
            sprites.billboard(
                mp,
                cam_right,
                cam_up,
                Vec2::splat(1.4 * k),
                t * 22.,
                UV_STARBURST,
                col_a(fk.color(), k),
            );
        }

        // Boss Cream Meteor telegraphs & anime fireball meteors.
        if t >= INTRO
            && raid.stage == 0
            && (0.65..0.65 + HIT).contains(&raid.cycle)
            && !raid.finished()
        {
            let u = (raid.cycle - 0.65) / HIT;
            for p in raid.splashes() {
                let gy = ground(p);
                runes.ground_disc(
                    xyz(p, gy + 0.22),
                    7.6,
                    t * 1.4,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff4224, 0.86),
                );
                sprites.ground_disc(
                    xyz(p, gy + 0.26),
                    7.6 * (1. - u * 0.88),
                    -t * 2.6,
                    Quat::IDENTITY,
                    UV_VORTEX,
                    col_a(0xffd85c, 0.88),
                );
                let globe = xyz(frog_p, frog_gy + 28.).lerp(xyz(p, gy + 1.2), u)
                    + Vec3::Y * (u * (1. - u) * 24.);
                booms.billboard(
                    globe,
                    cam_right,
                    cam_up,
                    Vec2::splat(7.4),
                    t * 4.5,
                    UV_FIREBALL,
                    col_a(0xffb848, 0.96),
                );
                sprites.billboard(
                    globe - cam_fwd * 0.25,
                    cam_right,
                    cam_up,
                    Vec2::splat(4.0),
                    -t * 5.0,
                    UV_COMET_ORB,
                    col_a(0xfff4cf, 0.92),
                );
            }
        }

        // Boss Stomp danger sigil.
        if t >= INTRO && raid.stomp() && (0.65..1.55).contains(&raid.cycle) && !raid.finished() {
            let u = (raid.cycle - 0.65) / 0.9;
            runes.ground_disc(
                xyz(frog_p, frog_gy + 0.24),
                13.5 + u * 2.5,
                t * 1.6,
                Quat::IDENTITY,
                UV_FULL,
                col_a(0xff4526, 0.9),
            );
            sprites.ground_disc(
                xyz(frog_p, frog_gy + 0.28),
                13.5 * (1. - u * 0.8),
                -t * 3.0,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(0xffd258, 0.9),
            );
        }

        // Boss Sweeping Cream-Laser Beam (Phase 2).
        if t >= INTRO && raid.beam_stage() && !raid.finished() {
            let tip = raid.beam_tip();
            let mouth = rig.mouth_world();
            let ground_tip = xyz(tip, ground(tip) + 0.9);
            if raid.beam_charging() {
                let u = ((raid.cycle - 0.65) / (BEAM_START - 0.65)).clamp(0., 1.);
                let charge_face =
                    Quat::from_rotation_arc(Vec3::Y, (cam_pos - mouth).normalize_or_zero());
                runes.ground_disc(
                    mouth,
                    1.8 + 4.2 * u,
                    t * 4.0,
                    charge_face,
                    UV_FULL,
                    col_a(0xff8a30, 0.85),
                );
                sprites.billboard(
                    mouth,
                    cam_right,
                    cam_up,
                    Vec2::splat(3.5 + 5.2 * u),
                    t * 5.,
                    UV_STARBURST,
                    col_a(0xfff0aa, 0.95),
                );
                beams.beam_ribbon(mouth, ground_tip, 1.2, cam_pos, 4.0, col_a(0xff4526, 0.55));
                runes.ground_disc(
                    xyz(tip, ground(tip) + 0.26),
                    4.0,
                    t * 2.2,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xff4526, 0.85),
                );
            } else if raid.beam_firing() {
                beams.beam_ribbon(mouth, ground_tip, 7.6, cam_pos, 3.6, col_a(0xff7224, 0.95));
                beams.beam_ribbon(
                    mouth - cam_fwd * 0.15,
                    ground_tip - cam_fwd * 0.15,
                    4.0,
                    cam_pos,
                    3.6,
                    col_a(0xfff4cf, 1.0),
                );
                booms.billboard(
                    ground_tip,
                    cam_right,
                    cam_up,
                    Vec2::splat(13.0 + 2.2 * (t * 28.).sin()),
                    t * 3.5,
                    UV_FIREBALL,
                    col_a(0xffa638, 0.95),
                );
                sprites.billboard(
                    mouth - cam_fwd * 0.25,
                    cam_right,
                    cam_up,
                    Vec2::splat(9.5),
                    -t * 4.5,
                    UV_STARBURST,
                    col_a(0xfff4cf, 0.95),
                );
            }
        }

        // Boss Charged Building Smash lock-on sigil & plasma tether.
        if t >= INTRO && raid.charging() && !raid.finished() {
            let u = (raid.cycle - 0.65) / SMASH_HIT;
            let danger = if raid.guard { COLORS[0] } else { 0xff3c26 };
            let target = raid.target;
            let gy = ground(target);
            runes.ground_disc(
                xyz(target, gy + 0.25),
                9.6,
                t * 1.4,
                Quat::IDENTITY,
                UV_FULL,
                col_a(danger, 0.95),
            );
            sprites.ground_disc(
                xyz(target, gy + 0.30),
                9.6 * (1. - u * 0.78),
                -t * 2.6,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(0xffdb54, 0.88),
            );
            let boulder_w = rig.upper_point(rig.boulder_pos);
            beams.beam_ribbon(
                boulder_w,
                xyz(target, gy + 7.5),
                1.9,
                cam_pos,
                2.8,
                col_a(danger, 0.72),
            );
        }

        // Expanding shockwave vortex rings on impact & Phase 2 transition.
        if raid.impact > 0. {
            let age = 1.65 - raid.impact;
            let r = (raid.wave_speed * age).max(1.0);
            let ring_col = if raid.blast {
                if raid.guard && raid.smash() {
                    COLORS[0]
                } else {
                    0xff6234
                }
            } else {
                0xffefbe
            };
            let fade = (raid.impact / 1.65).clamp(0., 1.);
            sprites.ground_disc(
                xyz(raid.impact_at, ground(raid.impact_at) + 0.32),
                r * 1.18,
                age * 2.8,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(ring_col, fade * 0.9),
            );
            if raid.blast {
                runes.ground_disc(
                    xyz(raid.impact_at, ground(raid.impact_at) + 0.26),
                    r * 1.05,
                    -age * 1.6,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(0xffd258, fade * 0.65),
                );
            }
        }
        if raid.rage_fx > 0. {
            let age = 1.45 - raid.rage_fx;
            let fade = (raid.rage_fx / 1.45).clamp(0., 1.);
            sprites.ground_disc(
                xyz(frog_p, frog_gy + 0.45),
                8. + age * 38.,
                age * 2.5,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(0xff5424, fade),
            );
            booms.billboard(
                xyz(frog_p, frog_gy + 16.),
                cam_right,
                cam_up,
                Vec2::splat(18. + age * 20.),
                age * 1.5,
                UV_MAGMA,
                col_a(0xffa238, fade * 0.75),
            );
        }

        // Player & squad choreographed projectiles (NO flat line sticks!).
        for shot in &raid.shots {
            let u = (shot.age / 0.38).clamp(0., 1.);
            let curve_off = Vec3::X * (shot.curve * u * (1. - u));
            let pos = |uu: f32| {
                let c_o = Vec3::X * (shot.curve * uu * (1. - uu));
                shot.from.lerp(boss_chest, uu) + Vec3::Y * (4.4 * uu * (1. - uu)) + c_o
            };
            let p = pos(u);
            let p_prev = pos((u - 0.11).max(0.));
            let dir_v = (p - p_prev)
                .try_normalize()
                .unwrap_or_else(|| (boss_chest - shot.from).normalize_or_zero());
            match shot.style {
                ShotStyle::Blade => {
                    sprites.crescent_blade(
                        p,
                        dir_v,
                        3.0,
                        shot.age * 14. + shot.curve * 0.4,
                        col_a(shot.tint, 0.96),
                    );
                    sprites.billboard(
                        p_prev,
                        cam_right,
                        cam_up,
                        Vec2::splat(1.2),
                        shot.age * 8.,
                        UV_STARBURST,
                        col_a(0xffffff, 0.65),
                    );
                }
                ShotStyle::Comet => {
                    booms.billboard(
                        p,
                        cam_right,
                        cam_up,
                        Vec2::splat(3.4),
                        shot.age * 9.,
                        UV_FIREBALL,
                        col_a(shot.tint, 0.92),
                    );
                    sprites.billboard(
                        p - cam_fwd * 0.15,
                        cam_right,
                        cam_up,
                        Vec2::splat(2.5),
                        -shot.age * 6.,
                        UV_COMET_ORB,
                        col_a(0xfff4cf, 0.95),
                    );
                    beams.beam_ribbon(p_prev, p, 1.35, cam_pos, 0.85, col_a(shot.tint, 0.72));
                }
                ShotStyle::Arc => {
                    let tail = pos((u - 0.24).max(0.));
                    beams.beam_ribbon(tail, p, 1.55, cam_pos, 1.6, col_a(shot.tint, 0.94));
                    sprites.billboard(
                        p,
                        cam_right,
                        cam_up,
                        Vec2::splat(2.1),
                        shot.age * 15.,
                        UV_STARBURST,
                        col_a(0xffffff, 0.95),
                    );
                }
                ShotStyle::Orb => {
                    let _ = curve_off;
                    sprites.billboard(
                        p,
                        cam_right,
                        cam_up,
                        Vec2::splat(2.1),
                        shot.age * 10.,
                        UV_COMET_ORB,
                        col_a(shot.tint, 0.95),
                    );
                    sprites.billboard(
                        p_prev,
                        cam_right,
                        cam_up,
                        Vec2::splat(1.1),
                        -shot.age * 8.,
                        UV_STARBURST,
                        col_a(0xfff4d4, 0.7),
                    );
                }
            }
        }

        // Player Plasma Beam E-skill flash.
        if raid.career.beam_fx > 0. {
            let k = (raid.career.beam_fx / 0.72).clamp(0., 1.);
            let muzzle = xyz(
                raid.player + forward * (if first_person { 1.1 } else { 0.8 }),
                py + 1.38,
            );
            let aim_quat =
                Quat::from_rotation_arc(Vec3::Y, (boss_chest - muzzle).normalize_or_zero());
            runes.ground_disc(
                muzzle,
                2.3 * (0.7 + 0.5 * k),
                t * 6.0,
                aim_quat,
                UV_FULL,
                col_a(g_tint, k),
            );
            beams.beam_ribbon(
                muzzle,
                boss_chest,
                5.0 * k,
                cam_pos,
                4.2,
                col_a(g_tint, k * 0.96),
            );
            beams.beam_ribbon(
                muzzle - cam_fwd * 0.15,
                boss_chest - cam_fwd * 0.15,
                2.1 * k,
                cam_pos,
                4.2,
                col_a(0xffffff, k),
            );
            sprites.billboard(
                boss_chest - cam_fwd * 0.25,
                cam_right,
                cam_up,
                Vec2::splat(9.0 * k),
                t * 7.,
                UV_STARBURST,
                col_a(0xfff4cf, k),
            );
        }

        // Choreographed player cast sigils & E skill categories.
        if let Some((kind, u)) = raid.cast_pose() {
            let col = raid.cast_color;
            let fade = (1. - u).clamp(0.1, 1.);
            let hand_r = xyz(
                raid.player
                    + forward * (if first_person { 0.82 } else { 0.62 })
                    + right * (if first_person { 0.34 } else { 0.22 }),
                py + if first_person { 1.24 } else { 1.38 },
            );
            let muzzle_q =
                Quat::from_rotation_arc(Vec3::Y, (boss_chest - hand_r).normalize_or_zero());
            match kind {
                traversal::CastKind::Fire => {
                    runes.ground_disc(
                        hand_r,
                        0.58 * (0.65 + 0.4 * (1. - u)),
                        t * 8.0,
                        muzzle_q,
                        UV_FULL,
                        col_a(col, fade * 0.78),
                    );
                    sprites.billboard(
                        hand_r,
                        cam_right,
                        cam_up,
                        Vec2::splat(0.95 * (1. - u * 0.5)),
                        t * 10.,
                        UV_STARBURST,
                        col_a(0xfff8dc, fade * 0.85),
                    );
                }
                traversal::CastKind::Skill => {
                    runes.ground_disc(
                        player_ground,
                        3.0 + u * 2.2,
                        t * 2.6,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(col, fade * 0.95),
                    );
                    runes.ground_disc(
                        player_ground + Vec3::Y * 0.08,
                        4.4 - u * 0.9,
                        -t * 3.4,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(0xffffff, fade * 0.62),
                    );
                    match raid.skill_fx_kind {
                        SkillFxKind::ShieldDome => {
                            let shield_p = xyz(raid.player, py + 1.15);
                            if !first_person {
                                booms.billboard(
                                    shield_p,
                                    cam_right,
                                    cam_up,
                                    Vec2::splat(3.6),
                                    t * 1.4,
                                    UV_HEX_SHATTER,
                                    col_a(col, fade * 0.8),
                                );
                            }
                            runes.ground_disc(
                                xyz(raid.player, py + 0.4),
                                2.8,
                                t * 4.5,
                                Quat::IDENTITY,
                                UV_FULL,
                                col_a(col, fade * 0.9),
                            );
                        }
                        SkillFxKind::PlasmaCannon => {
                            let front = xyz(raid.player + forward * 1.4, py + 1.38);
                            runes.ground_disc(
                                front,
                                2.2,
                                t * 6.0,
                                muzzle_q,
                                UV_FULL,
                                col_a(col, fade),
                            );
                            beams.beam_ribbon(
                                front,
                                boss_chest,
                                3.8 * fade,
                                cam_pos,
                                3.5,
                                col_a(col, fade * 0.88),
                            );
                        }
                        SkillFxKind::VortexQuake => {
                            sprites.ground_disc(
                                xyz(frog_p, frog_gy + 0.4),
                                4.0 + u * 18.0,
                                t * 5.0,
                                Quat::IDENTITY,
                                UV_VORTEX,
                                col_a(col, fade * 0.95),
                            );
                            booms.billboard(
                                xyz(frog_p, frog_gy + 7.5),
                                cam_right,
                                cam_up,
                                Vec2::splat(11.0 + u * 8.0),
                                t * 2.0,
                                UV_MAGMA,
                                col_a(col, fade * 0.85),
                            );
                        }
                        SkillFxKind::BladeBarrage => {
                            for k in -1..=1 {
                                let portal = xyz(
                                    raid.player + right * (k as f32 * 1.35) + forward * 0.35,
                                    py + 1.85 + (k == 0) as i32 as f32 * 0.35,
                                );
                                runes.ground_disc(
                                    portal,
                                    0.95,
                                    t * 6.0 + k as f32,
                                    muzzle_q,
                                    UV_FULL,
                                    col_a(col, fade * 0.95),
                                );
                                if u < 0.65 {
                                    sprites.crescent_blade(
                                        portal + xyz(forward * (u * 3.5), 0.),
                                        (boss_chest - portal).normalize_or_zero(),
                                        2.2,
                                        t * 9. + k as f32,
                                        col_a(col, fade),
                                    );
                                }
                            }
                        }
                        SkillFxKind::RestoreSigil => {
                            let rise = player_ground + Vec3::Y * (u * 3.6);
                            runes.ground_disc(
                                rise,
                                2.4,
                                t * 3.5,
                                Quat::IDENTITY,
                                UV_FULL,
                                col_a(col, fade * 0.95),
                            );
                            sprites.billboard(
                                xyz(raid.player, py + 1.9 + u * 1.4),
                                cam_right,
                                cam_up,
                                Vec2::splat(2.4),
                                t * 4.,
                                UV_STARBURST,
                                col_a(0xfff4cf, fade),
                            );
                        }
                    }
                }
                traversal::CastKind::Support => {
                    let crest = xyz(raid.player + forward * 0.3 + right * 0.3, py + 2.25);
                    runes.ground_disc(
                        player_ground,
                        2.8,
                        t * 2.2,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(col, fade * 0.85),
                    );
                    sprites.billboard(
                        crest,
                        cam_right,
                        cam_up,
                        Vec2::splat(2.3),
                        t * 3.0,
                        UV_STARBURST,
                        col_a(col, fade),
                    );
                }
                traversal::CastKind::Ultimate => {
                    // Giant 18m golden campus magic circle unfurling across Boxue forecourt!
                    let r_ult = 18.0 * ease(u * 2.2);
                    runes.ground_disc(
                        xyz(frog_p, frog_gy + 0.35),
                        r_ult,
                        t * 1.6,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(GOLD, fade),
                    );
                    runes.ground_disc(
                        xyz(frog_p, frog_gy + 0.42),
                        r_ult * 0.72,
                        -t * 2.8,
                        Quat::IDENTITY,
                        UV_FULL,
                        col_a(0xfff4cf, fade * 0.78),
                    );
                    if !first_person {
                        runes.ground_disc(
                            player_ground,
                            3.8,
                            t * 4.5,
                            Quat::IDENTITY,
                            UV_FULL,
                            col_a(GOLD, fade),
                        );
                    }
                    // 6 converging plasma streams from student squads onto the Milk-Frog.
                    for (i, &sc) in COLORS.iter().enumerate() {
                        let sp_pos = squad(i, t, frog_p);
                        let sp = xyz(sp_pos, ground(sp_pos) + 1.8);
                        beams.beam_ribbon(
                            sp,
                            boss_chest,
                            2.8 * fade,
                            cam_pos,
                            3.0,
                            col_a(sc, fade * 0.92),
                        );
                    }
                    sprites.billboard(
                        boss_chest,
                        cam_right,
                        cam_up,
                        Vec2::splat(16.0 + u * 10.0),
                        t * 5.,
                        UV_STARBURST,
                        col_a(0xfff4cf, fade),
                    );
                }
                traversal::CastKind::None => {}
            }
        }

        // Active status rings on player (kept unobtrusive at ground level in 1P).
        if raid.active[0] > 0. || raid.dodging() {
            let tint = if raid.dodging() { 0xffffff } else { COLORS[0] };
            runes.ground_disc(
                player_ground,
                2.1,
                t * 3.0,
                Quat::IDENTITY,
                UV_FULL,
                col_a(tint, 0.72),
            );
        }
        if raid.career.counter > 0. {
            runes.ground_disc(
                player_ground + Vec3::Y * 0.08,
                2.35,
                -t * 2.8,
                Quat::IDENTITY,
                UV_FULL,
                col_a(0xffe066, 0.8),
            );
        }
        if raid.career.overdrive > 0. {
            sprites.ground_disc(
                player_ground + Vec3::Y * 0.06,
                2.6,
                t * 4.0,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(g_tint, 0.78),
            );
        }
        if raid.active[2] > 0. {
            sprites.ground_disc(
                xyz(frog_p, frog_gy + 0.34),
                17.5,
                -t * 2.2,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(COLORS[2], 0.78),
            );
        }
        // Smart Lock-on (`5 智能锁定`) rotating rune target on boss chest.
        if raid.active[4] > 0. {
            let face_cam =
                Quat::from_rotation_arc(Vec3::Y, (cam_pos - boss_chest).normalize_or_zero());
            runes.ground_disc(
                boss_chest,
                10.5,
                t * 1.9,
                face_cam,
                UV_FULL,
                col_a(COLORS[4], 0.8),
            );
        }

        // Victory celebration golden vortex.
        if raid.outcome == Result::Won {
            let pulse = 12. + 4. * (t * 2.5).sin();
            runes.ground_disc(
                xyz(frog_p, frog_gy + 0.38),
                pulse,
                t * 1.2,
                Quat::IDENTITY,
                UV_FULL,
                col_a(GOLD, 0.85),
            );
            sprites.ground_disc(
                xyz(frog_p, frog_gy + 0.45),
                pulse * 1.1,
                -t * 1.8,
                Quat::IDENTITY,
                UV_VORTEX,
                col_a(0x79f1c6, 0.72),
            );
        }

        // Transient Impact Bursts (fireballs, starbursts, crit gold flares, hex shatters).
        for b in &raid.bursts {
            let u = (b.age / b.life).clamp(0., 1.);
            let fade = (1. - u).powf(1.2);
            let sz = b.size * (0.65 + 0.95 * ease(u * 1.6));
            match b.kind {
                BurstKind::Starburst => {
                    sprites.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 3.5,
                        UV_STARBURST,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::CritGold => {
                    sprites.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz * 1.35),
                        b.age * 5.0,
                        UV_STARBURST,
                        col_a(0xffd84a, fade),
                    );
                    let q = Quat::from_rotation_arc(Vec3::Y, (cam_pos - b.pos).normalize_or_zero());
                    runes.ground_disc(
                        b.pos,
                        sz * 0.72,
                        -b.age * 4.0,
                        q,
                        UV_FULL,
                        col_a(0xff5238, fade),
                    );
                }
                BurstKind::Fireball => {
                    booms.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 2.2,
                        UV_FIREBALL,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::Vortex => {
                    sprites.ground_disc(
                        b.pos,
                        sz * 0.75,
                        b.age * 4.5,
                        Quat::IDENTITY,
                        UV_VORTEX,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::HexShatter => {
                    booms.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 1.8,
                        UV_HEX_SHATTER,
                        col_a(b.color, fade),
                    );
                }
            }
        }

        // Spark & Orb particles via textured sprites (distance-culled for runtime perf).
        for p in &raid.particles {
            let d2 = p.pos.distance_squared(cam_pos);
            let u = (p.age / p.life).clamp(0., 1.);
            let fade = (1. - u).max(0.05);
            match p.kind {
                ParticleKind::Spark
                    if (!lite || p.size > 0.32)
                        && d2 < 120.0 * 120.0
                        && (p.size >= 0.36 || d2 < 75.0 * 75.0) =>
                {
                    sprites.spark_streak(
                        p.pos,
                        p.vel,
                        p.size * (0.7 + 0.6 * fade),
                        cam_pos,
                        col_a(p.color, fade),
                    );
                }
                ParticleKind::Orb if d2 < 150.0 * 150.0 => {
                    sprites.billboard(
                        p.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(p.size * 3.0 * fade),
                        p.age * 4.0,
                        UV_COMET_ORB,
                        col_a(p.color, fade),
                    );
                }
                _ => {}
            }
        }

        // Cyan-emerald Cover Barrier shimmer on player's side facing the Boss during Sonic Laugh or Beam.
        if raid.in_building_cover() && (raid.sonic_laugh_active() || raid.beam_stage()) {
            let to_boss = (frog_p - raid.player).normalize_or_zero();
            let yaw = to_boss.x.atan2(to_boss.y);
            let shield_col = if thermal > 0.05 { 0x62fff0 } else { 0x3ef0be };
            booms.hex_dome_arc(
                raid.player,
                yaw,
                1.55,
                3.6,
                2.35,
                t * 1.4,
                col_a(shield_col, 0.85),
            );
            runes.ground_disc(
                player_ground + Vec3::Y * 0.08,
                2.6,
                t * 2.2,
                Quat::IDENTITY,
                UV_FULL,
                col_a(shield_col, 0.82),
            );
        }

        // Flush additive batches: ground runes -> scrolling beams -> outer booms -> inner sprites.
        gl_use_material(&self.additive_mat);
        self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
        self.additive_mat.set_uniform("WrapX", 0.0f32);
        self.additive_mat.set_uniform("Boost", 1.35f32);
        runes.return_to(&mut scratch.runes);

        // 3b. Expanding 3D Sonic Wave acoustic shockwaves & mouth vibration rings (`捧腹魔笑 · 毁灭音波`).
        if !raid.sonic_waves().is_empty() || raid.sonic_laugh_active() {
            let mut sonic_batch = VfxBatch::deferred(&mut scratch.general, Some(&self.sonic_wave));
            let mouth_p = rig.mouth_world();
            if raid.sonic_laugh_active() {
                let face_q =
                    Quat::from_rotation_arc(Vec3::Y, (cam_pos - mouth_p).normalize_or_zero());
                let u_scale = 0.75 + 0.55 * (rig.sonic_laugh_u * PI).sin();
                for k in 0..3 {
                    let ph = (t * 2.4 + k as f32 * 0.33).fract();
                    let r_m = (2.6 + ph * 14.5) * u_scale;
                    let fade_m = (1.0 - ph).powf(0.85) * 0.92;
                    let m_hex = if thermal > 0.05 {
                        0xfff0ff
                    } else if k % 2 == 0 {
                        0xff5ad8
                    } else {
                        0xffcf54
                    };
                    sonic_batch.ground_disc(
                        mouth_p + rig.upper_normal(Vec3::Z) * (1.2 + ph * 5.0),
                        r_m,
                        t * 2.0 + k as f32,
                        face_q,
                        UV_FULL,
                        col_a(m_hex, fade_m),
                    );
                }
            }
            for sw in raid.sonic_waves() {
                let u = (sw.age / sw.life.max(0.01)).clamp(0.0, 1.0);
                let fade = (1.0 - u).powf(0.75).clamp(0.06, 1.0);
                let ring_hex = if thermal > 0.05 { 0xfce6ff } else { 0xff68c8 };
                // Ground-hugging wide horizontal acoustic shockwave ring + secondary elevated ring.
                let gy_sw = ground(sw.origin.xz());
                sonic_batch.ground_disc(
                    xyz(sw.origin.xz(), gy_sw + 0.55),
                    sw.radius,
                    sw.age * 1.4,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(ring_hex, fade * 0.95),
                );
                sonic_batch.ground_disc(
                    xyz(sw.origin.xz(), gy_sw + 6.5 + 8.0 * u),
                    sw.radius * 0.86,
                    -sw.age * 1.9,
                    Quat::IDENTITY,
                    UV_FULL,
                    col_a(
                        if thermal > 0.05 { 0xffe488 } else { 0xffb848 },
                        fade * 0.72,
                    ),
                );
                // Vertical outward-facing mouth wave disc for dramatic silhouette from side views.
                let yaw_q =
                    Quat::from_rotation_arc(Vec3::Y, (cam_pos - sw.origin).normalize_or_zero());
                sonic_batch.ground_disc(
                    sw.origin + Vec3::Y * 4.0,
                    (sw.radius * 0.42).clamp(6.0, 26.0),
                    sw.age * 2.2,
                    yaw_q,
                    UV_FULL,
                    col_a(0xff8ee0, fade * 0.55),
                );
            }
            self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
            self.additive_mat.set_uniform("WrapX", 0.0f32);
            self.additive_mat
                .set_uniform("Boost", if thermal > 0.05 { 1.75f32 } else { 1.55f32 });
            sonic_batch.return_to(&mut scratch.general);
        }

        self.additive_mat.set_uniform("Scroll", vec2(-t * 2.6, 0.0));
        self.additive_mat.set_uniform("WrapX", 1.0f32);
        self.additive_mat.set_uniform("Boost", 1.45f32);
        beams.return_to(&mut scratch.beams);

        self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
        self.additive_mat.set_uniform("WrapX", 0.0f32);
        self.additive_mat
            .set_uniform("Boost", if thermal > 0.05 { 1.55f32 } else { 1.35f32 });
        booms.return_to(&mut scratch.booms);
        sprites.return_to(&mut scratch.sprites);

        // 4. Soft alpha-blended billowing demolition dust / smoke clouds after additive passes
        // so smoke puffs cannot depth-cull flames, beams, or sparks behind them.
        let mut smoke_batch = VfxBatch::deferred(&mut scratch.general, Some(&self.smoke));
        if raid.extracting() {
            let flying = raid
                .firearm_projs
                .iter()
                .filter(|pr| pr.kind == FirearmKind::SniperRifle)
                .map(|pr| extraction::Wake::from_shot(pr, pr.pos));
            for shot in raid.sniper_wakes().iter().copied().chain(flying) {
                sniper::wake(&mut smoke_batch, shot, cam, lite);
            }
        }
        for p in &raid.particles {
            if p.kind != ParticleKind::Smoke {
                continue;
            }
            if p.pos.distance_squared(cam_pos) > 190.0 * 190.0 {
                continue;
            }
            let u = (p.age / p.life).clamp(0., 1.);
            let alpha = (1. - u).powf(0.85) * (0.72 - 0.30 * thermal);
            let sz = p.size * (1.2 + 2.4 * u);
            let spin = p.age * 0.8 + p.pos.x * 0.13;
            smoke_batch.billboard(
                p.pos,
                cam_right,
                cam_up,
                Vec2::splat(sz),
                spin,
                UV_SMOKE,
                col_a(p.color, alpha),
            );
        }
        // Persistent rising smoke plumes on damaged / collapsed campus landmark buildings.
        for b in raid.campus_buildings() {
            let smoke_lv = if b.broken {
                0.92
            } else {
                b.fire_intensity.max(b.collapse * 0.85)
            };
            if smoke_lv <= 0.08 {
                continue;
            }
            let b_gy = ground(b.center);
            let base_p = xyz(b.center, b_gy + b.height * 0.55);
            let d2 = base_p.distance_squared(cam_pos);
            if d2 > 460.0 * 460.0 {
                continue;
            }
            let count = if d2 > 220.0 * 220.0 { 2usize } else { 3usize };
            for k in 0..count {
                let cycle = (t * 0.28 + k as f32 * 0.33 + b.id as f32 * 0.17).fract();
                let spread = (b.radius * 0.28).clamp(3.0, 14.0);
                let px = base_p.x + (k as f32 * 2.1 + b.id as f32).sin() * spread + cycle * 6.0;
                let pz = base_p.z + (k as f32 * 2.1 + b.id as f32).cos() * spread * 0.7;
                let py_plume = base_p.y + cycle * (24.0 + b.height * 0.45);
                let sz = (12.0 + cycle * 22.0) * (0.65 + 0.55 * smoke_lv);
                let alpha = (1.0 - cycle).powf(0.9) * (0.58 * smoke_lv) * (1.0 - 0.35 * thermal);
                let smoke_hex = if thermal > 0.1 { 0xff9a44 } else { 0x454144 };
                smoke_batch.billboard(
                    vec3(px, py_plume, pz),
                    cam_right,
                    cam_up,
                    Vec2::splat(sz),
                    t * 0.35 + k as f32,
                    UV_SMOKE,
                    col_a(smoke_hex, alpha),
                );
            }
        }
        // Subtle dust plume where sweeping beam drags across the plaza.
        if raid.beam_firing() {
            let tip = raid.beam_tip();
            smoke_batch.billboard(
                xyz(tip, ground(tip) + 2.4),
                cam_right,
                cam_up,
                Vec2::splat(9.5),
                t * 2.5,
                UV_SMOKE,
                col_a(0xd8cab2, 0.55),
            );
        }
        gl_use_material(&self.alpha_mat);
        self.alpha_mat.set_uniform("Scroll", Vec2::ZERO);
        self.alpha_mat.set_uniform("Boost", 1.15f32);
        smoke_batch.return_to(&mut scratch.general);
        let mut equipment = VfxBatch::with_reused(&mut scratch.general, None);
        field_equipment(raid, cam, first_person, &mut equipment);
        equipment.return_to(&mut scratch.general);

        // 5. Dedicated depth-cleared First-Person foreground pass:
        // two-handed gripping arms + textured firearm + muzzle flash + holographic optic dot.
        if first_person
            && thermal <= 0.25
            && (raid.equipped_firearm.is_some() || raid.blade_active())
            && !raid.player_in_vehicle
            && !raid.finished()
            && !raid.is_scoped_view(true)
        {
            let cam_basis = Some((cam_pos, cam_fwd, cam_right, cam_up));
            unsafe {
                let mut gl = macroquad::window::get_internal_gl();
                gl.flush();
                gl.quad_context.clear(None, Some(1.0), None);
            }
            gl_use_material(&self.frog_skin_mat);
            self.frog_skin_mat.set_uniform("LightDir", LIGHT_DIR);
            self.frog_skin_mat.set_uniform("CamPos", cam_pos);
            self.frog_skin_mat.set_uniform("HitFlash", 0.0f32);
            self.frog_skin_mat.set_uniform("Enrage", 0.0f32);
            self.frog_skin_mat.set_uniform("Thermal", thermal);
            self.frog_skin_mat.set_uniform("ThermalRole", 4.0f32);
            self.frog_skin_mat.set_uniform("Time", t);
            let mut arms_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.frog_skin));
            fill_fp_arms_meshes(&mut arms_batch, raid, cam_basis);
            arms_batch.return_to(&mut scratch.general);

            gl_use_material(&self.lit_tex_mat);
            self.lit_tex_mat.set_uniform("LightDir", LIGHT_DIR);
            self.lit_tex_mat.set_uniform("CamPos", cam_pos);
            self.lit_tex_mat.set_uniform("SpecPower", 38.0f32);
            self.lit_tex_mat.set_uniform("Thermal", thermal);
            self.lit_tex_mat.set_uniform("ThermalRole", 4.0f32);
            self.lit_tex_mat.set_uniform("Time", t);
            let mut vm_batch =
                VfxBatch::with_reused(&mut scratch.general, Some(&self.firearms_tex));
            fill_fp_viewmodel_meshes(&mut vm_batch, raid, cam_basis);
            vm_batch.return_to(&mut scratch.general);

            let Some(fk) = raid.equipped_firearm.filter(|_| raid.mantle.is_none()) else {
                gl_use_default_material();
                return;
            };
            let fp_pose = compute_weapon_pose(raid, fk, true, cam_basis);
            let mut fp_fx = VfxBatch::deferred(&mut scratch.sprites, Some(&self.proj));
            if raid.muzzle_flash > 0. {
                let k = (raid.muzzle_flash / 0.09).clamp(0., 1.);
                fp_fx.billboard(
                    fp_pose.muzzle,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.55 * k),
                    t * 22.,
                    UV_STARBURST,
                    col_a(fk.color(), k),
                );
            }
            if raid.ads > 0.30
                && let Some(optic_p) = fp_pose.optic
            {
                let da = ((raid.ads - 0.30) / 0.35).clamp(0., 1.);
                let dot_hex = if thermal > 0.1 { 0xffe45e } else { fk.color() };
                fp_fx.billboard(
                    optic_p,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.015),
                    0.,
                    UV_COMET_ORB,
                    col_a(dot_hex, da),
                );
                fp_fx.billboard(
                    optic_p,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.008),
                    0.,
                    UV_COMET_ORB,
                    col_a(0xffffff, da),
                );
            }
            gl_use_material(&self.additive_mat);
            self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
            self.additive_mat.set_uniform("WrapX", 0.0f32);
            self.additive_mat.set_uniform("Boost", 1.55f32);
            fp_fx.return_to(&mut scratch.sprites);
        }

        gl_use_default_material();
    }

    #[cfg(pro_edition)]
    pub(crate) fn draw_freeplay(
        &self,
        raid: &Raid,
        cam: &Camera3D,
        lite: bool,
        first_person: bool,
    ) {
        let t = raid.time;
        let cam_pos = cam.position;
        let cam_fwd = (cam.target - cam.position).normalize_or_zero();
        let cam_right = cam_fwd.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
        let cam_up = cam_right.cross(cam_fwd).normalize_or_zero();
        let thermal = raid.ir_blend().clamp(0.0, 1.0);
        let mut scratch = self.scratch.borrow_mut();

        // 1. PBR-lit firearms, supply crates & collapsing rubble slabs (no frog, no minions).
        gl_use_material(&self.lit_tex_mat);
        self.lit_tex_mat.set_uniform("LightDir", LIGHT_DIR);
        self.lit_tex_mat.set_uniform("CamPos", cam_pos);
        self.lit_tex_mat.set_uniform("SpecPower", 34.0f32);
        self.lit_tex_mat.set_uniform("Thermal", thermal);
        self.lit_tex_mat.set_uniform("ThermalRole", 1.0f32);
        self.lit_tex_mat.set_uniform("Time", t);
        let mut gun_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.firearms_tex));
        fill_firearms_meshes(&mut gun_batch, raid, first_person, Some(cam_pos));
        gun_batch.return_to(&mut scratch.general);

        self.lit_tex_mat.set_uniform("SpecPower", 14.0f32);
        let mut rubble_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.rubble_tex));
        fill_rubble_meshes(&mut rubble_batch, raid, Some(cam_pos));
        rubble_batch.return_to(&mut scratch.general);

        // 2. Supply crate beacons, building fireballs, tracers, flames, explosions & sparks.
        let mut runes = VfxBatch::deferred(&mut scratch.runes, Some(&self.rune));
        let mut sprites = VfxBatch::deferred(&mut scratch.sprites, Some(&self.proj));
        let mut booms = VfxBatch::deferred(&mut scratch.booms, Some(&self.smoke));
        let mut beams = VfxBatch::deferred(&mut scratch.beams, Some(&self.beam));

        for b in raid.campus_buildings() {
            let fire_lv = if b.broken {
                b.fire_intensity.max(0.65)
            } else {
                b.fire_intensity
            };
            if fire_lv <= 0.05 {
                continue;
            }
            let b_gy = ground(b.center);
            let b_pos = xyz(b.center, b_gy + 0.35);
            let d2 = b_pos.distance_squared(cam_pos);
            if d2 > 440.0 * 440.0 {
                continue;
            }
            let spread = (b.radius * 0.38).clamp(4.0, 22.0);
            let count = if d2 > 210.0 * 210.0 { 2usize } else { 4usize };
            for k in 0..count {
                let ang = k as f32 * 1.65 + b.id as f32 * 0.9;
                let off = pt(ang.sin(), ang.cos()) * (spread * (0.45 + 0.25 * (k % 2) as f32));
                let bob = (t * (1.8 + k as f32 * 0.3) + b.id as f32).sin() * 1.6;
                let h_off = b.height * (0.28 + 0.16 * (k % 3) as f32) + bob;
                let fp = xyz(b.center + off, b_gy + h_off);
                let f_sz = (8.5 + 8.5 * fire_lv) * (0.85 + 0.15 * (t * 6.0 + k as f32).sin());
                let fire_col = if thermal > 0.05 { 0xffea72 } else { 0xff7b24 };
                booms.billboard(
                    fp,
                    cam_right,
                    cam_up,
                    Vec2::splat(f_sz),
                    t * 1.6 + k as f32,
                    if k % 2 == 0 { UV_FIREBALL } else { UV_MAGMA },
                    col_a(fire_col, 0.65 + 0.30 * fire_lv),
                );
            }
        }

        for pk in &raid.pickups {
            if pk.picked {
                continue;
            }
            let by = ground(pk.pos);
            let col = pk.kind.color();
            let pulse = 1.0 + 0.14 * (t * 4.2 + pk.pos.x * 0.3).sin();
            let base_p = xyz(pk.pos, by + 0.20);
            runes.ground_disc(
                base_p,
                2.35 * pulse,
                t * 1.4,
                Quat::IDENTITY,
                UV_FULL,
                col_a(col, 0.85),
            );
            beams.beam_ribbon(
                base_p,
                base_p + Vec3::Y * 8.5,
                0.55,
                cam_pos,
                1.4,
                col_a(col, 0.38),
            );
            sprites.billboard(
                xyz(pk.pos, by + 1.9 + 0.2 * (t * 3.0).sin()),
                cam_right,
                cam_up,
                Vec2::splat(1.75),
                t * 2.4,
                UV_STARBURST,
                col_a(col, 0.82),
            );
        }

        for pr in &raid.firearm_projs {
            if pr.kind == FirearmKind::Flamethrower {
                let u = (pr.age / pr.life).clamp(0., 1.);
                let sz = 1.6 + u * 2.8;
                let fade = (1. - u * 0.85).clamp(0.15, 1.0);
                booms.billboard(
                    pr.pos,
                    cam_right,
                    cam_up,
                    Vec2::splat(sz),
                    t * 12. + pr.age * 8.,
                    UV_FIREBALL,
                    col_a(0xff7b24, fade),
                );
                sprites.billboard(
                    pr.pos - cam_fwd * 0.1,
                    cam_right,
                    cam_up,
                    Vec2::splat(sz * 0.55),
                    -t * 14.,
                    UV_COMET_ORB,
                    col_a(0xffe488, fade * 0.85),
                );
                continue;
            }
            let tail_dt = match pr.kind {
                FirearmKind::RocketLauncher => 0.085,
                FirearmKind::SniperRifle => 0.075,
                FirearmKind::GrenadeLauncher => 0.06,
                _ => 0.042,
            };
            let tail = pr.pos - pr.vel * tail_dt;
            let width = match pr.kind {
                FirearmKind::RocketLauncher => 1.35,
                FirearmKind::SniperRifle => 0.72,
                FirearmKind::GrenadeLauncher => 0.65,
                _ => 0.34,
            };
            beams.beam_ribbon(
                tail,
                pr.pos,
                width,
                cam_pos,
                2.2,
                col_a(pr.kind.color(), 0.95),
            );
            if pr.kind == FirearmKind::RocketLauncher {
                booms.billboard(
                    tail,
                    cam_right,
                    cam_up,
                    Vec2::splat(2.4),
                    t * 10.,
                    UV_FIREBALL,
                    col_a(0xffa638, 0.92),
                );
            } else {
                sprites.billboard(
                    pr.pos,
                    cam_right,
                    cam_up,
                    Vec2::splat(if pr.kind == FirearmKind::SniperRifle {
                        1.45
                    } else {
                        0.92
                    }),
                    t * 12.,
                    UV_STARBURST,
                    col_a(0xfff4cf, 0.9),
                );
            }
        }
        if !first_person
            && raid.muzzle_flash > 0.
            && !raid.player_in_vehicle
            && let Some(fk) = raid.equipped_firearm
        {
            let mp = compute_weapon_pose(raid, fk, false, None).muzzle;
            let k = (raid.muzzle_flash / 0.09).clamp(0., 1.);
            sprites.billboard(
                mp,
                cam_right,
                cam_up,
                Vec2::splat(1.4 * k),
                t * 22.,
                UV_STARBURST,
                col_a(fk.color(), k),
            );
        }

        for b in &raid.bursts {
            let u = (b.age / b.life).clamp(0., 1.);
            let fade = (1. - u).powf(1.2);
            let sz = b.size * (0.65 + 0.95 * ease(u * 1.6));
            match b.kind {
                BurstKind::Starburst => {
                    sprites.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 3.5,
                        UV_STARBURST,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::CritGold => {
                    sprites.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz * 1.35),
                        b.age * 5.0,
                        UV_STARBURST,
                        col_a(0xffd84a, fade),
                    );
                }
                BurstKind::Fireball => {
                    booms.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 2.2,
                        UV_FIREBALL,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::Vortex => {
                    sprites.ground_disc(
                        b.pos,
                        sz * 0.75,
                        b.age * 4.5,
                        Quat::IDENTITY,
                        UV_VORTEX,
                        col_a(b.color, fade),
                    );
                }
                BurstKind::HexShatter => {
                    booms.billboard(
                        b.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(sz),
                        b.age * 1.8,
                        UV_HEX_SHATTER,
                        col_a(b.color, fade),
                    );
                }
            }
        }
        for p in &raid.particles {
            let d2 = p.pos.distance_squared(cam_pos);
            let u = (p.age / p.life).clamp(0., 1.);
            let fade = (1. - u).max(0.05);
            match p.kind {
                ParticleKind::Spark if (!lite || p.size > 0.32) && d2 < 120.0 * 120.0 => {
                    sprites.spark_streak(
                        p.pos,
                        p.vel,
                        p.size * (0.7 + 0.6 * fade),
                        cam_pos,
                        col_a(p.color, fade),
                    );
                }
                ParticleKind::Orb if d2 < 150.0 * 150.0 => {
                    sprites.billboard(
                        p.pos,
                        cam_right,
                        cam_up,
                        Vec2::splat(p.size * 3.0 * fade),
                        p.age * 4.0,
                        UV_COMET_ORB,
                        col_a(p.color, fade),
                    );
                }
                _ => {}
            }
        }

        gl_use_material(&self.additive_mat);
        self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
        self.additive_mat.set_uniform("WrapX", 0.0f32);
        self.additive_mat.set_uniform("Boost", 1.35f32);
        runes.return_to(&mut scratch.runes);
        self.additive_mat.set_uniform("Scroll", vec2(-t * 2.6, 0.0));
        self.additive_mat.set_uniform("WrapX", 1.0f32);
        self.additive_mat.set_uniform("Boost", 1.45f32);
        beams.return_to(&mut scratch.beams);
        self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
        self.additive_mat.set_uniform("WrapX", 0.0f32);
        self.additive_mat.set_uniform("Boost", 1.40f32);
        booms.return_to(&mut scratch.booms);
        sprites.return_to(&mut scratch.sprites);

        let mut smoke_batch = VfxBatch::deferred(&mut scratch.general, Some(&self.smoke));
        for p in &raid.particles {
            if p.kind != ParticleKind::Smoke || p.pos.distance_squared(cam_pos) > 190.0 * 190.0 {
                continue;
            }
            let u = (p.age / p.life).clamp(0., 1.);
            let alpha = (1. - u).powf(0.85) * (0.72 - 0.30 * thermal);
            smoke_batch.billboard(
                p.pos,
                cam_right,
                cam_up,
                Vec2::splat(p.size * (1.2 + 2.4 * u)),
                p.age * 0.8,
                UV_SMOKE,
                col_a(p.color, alpha),
            );
        }
        gl_use_material(&self.alpha_mat);
        self.alpha_mat.set_uniform("Scroll", Vec2::ZERO);
        self.alpha_mat.set_uniform("Boost", 1.15f32);
        smoke_batch.return_to(&mut scratch.general);
        let mut equipment = VfxBatch::with_reused(&mut scratch.general, None);
        field_equipment(raid, cam, first_person, &mut equipment);
        equipment.return_to(&mut scratch.general);

        if first_person
            && thermal <= 0.25
            && let Some(fk) = raid.equipped_firearm
            && !raid.player_in_vehicle
            && !raid.is_scoped_view(true)
        {
            let cam_basis = Some((cam_pos, cam_fwd, cam_right, cam_up));
            unsafe {
                let mut gl = macroquad::window::get_internal_gl();
                gl.flush();
                gl.quad_context.clear(None, Some(1.0), None);
            }
            gl_use_material(&self.frog_skin_mat);
            self.frog_skin_mat.set_uniform("LightDir", LIGHT_DIR);
            self.frog_skin_mat.set_uniform("CamPos", cam_pos);
            self.frog_skin_mat.set_uniform("HitFlash", 0.0f32);
            self.frog_skin_mat.set_uniform("Enrage", 0.0f32);
            self.frog_skin_mat.set_uniform("Thermal", thermal);
            self.frog_skin_mat.set_uniform("ThermalRole", 4.0f32);
            self.frog_skin_mat.set_uniform("Time", t);
            let mut arms_batch = VfxBatch::with_reused(&mut scratch.general, Some(&self.frog_skin));
            fill_fp_arms_meshes(&mut arms_batch, raid, cam_basis);
            arms_batch.return_to(&mut scratch.general);

            gl_use_material(&self.lit_tex_mat);
            self.lit_tex_mat.set_uniform("LightDir", LIGHT_DIR);
            self.lit_tex_mat.set_uniform("CamPos", cam_pos);
            self.lit_tex_mat.set_uniform("SpecPower", 38.0f32);
            self.lit_tex_mat.set_uniform("Thermal", thermal);
            self.lit_tex_mat.set_uniform("ThermalRole", 4.0f32);
            self.lit_tex_mat.set_uniform("Time", t);
            let mut vm_batch =
                VfxBatch::with_reused(&mut scratch.general, Some(&self.firearms_tex));
            fill_fp_viewmodel_meshes(&mut vm_batch, raid, cam_basis);
            vm_batch.return_to(&mut scratch.general);

            let fp_pose = compute_weapon_pose(raid, fk, true, cam_basis);
            let mut fp_fx = VfxBatch::deferred(&mut scratch.sprites, Some(&self.proj));
            if raid.muzzle_flash > 0. {
                let k = (raid.muzzle_flash / 0.09).clamp(0., 1.);
                fp_fx.billboard(
                    fp_pose.muzzle,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.55 * k),
                    t * 22.,
                    UV_STARBURST,
                    col_a(fk.color(), k),
                );
            }
            if raid.ads > 0.30
                && let Some(optic_p) = fp_pose.optic
            {
                let da = ((raid.ads - 0.30) / 0.35).clamp(0., 1.);
                fp_fx.billboard(
                    optic_p,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.015),
                    0.,
                    UV_COMET_ORB,
                    col_a(fk.color(), da),
                );
                fp_fx.billboard(
                    optic_p,
                    cam_right,
                    cam_up,
                    Vec2::splat(0.008),
                    0.,
                    UV_COMET_ORB,
                    col_a(0xffffff, da),
                );
            }
            gl_use_material(&self.additive_mat);
            self.additive_mat.set_uniform("Scroll", Vec2::ZERO);
            self.additive_mat.set_uniform("WrapX", 0.0f32);
            self.additive_mat.set_uniform("Boost", 1.55f32);
            fp_fx.return_to(&mut scratch.sprites);
        }

        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frog_sculpted_meshes_are_finite_across_all_expressions() {
        let states = [
            (false, false, false, false), // Smug Normal
            (true, false, false, false),  // Enraged
            (false, false, true, false),  // Laughing
            (false, true, false, false),  // Staggered / Dizzy
            (false, false, false, true),  // Blinking
        ];
        let mut counts = Vec::new();
        for (enraged, staggered, laughing, blink) in states {
            let mut r = Raid {
                time: if blink { 0.05 } else { 5.0 },
                ..Default::default()
            };
            if enraged {
                r.hp = MAX_HP * 0.35;
                r.phase2 = true;
            }
            if staggered {
                r.stagger_timer = 1.5;
                r.interrupted = true;
            }
            if laughing {
                r.laugh_timer = 1.5;
            }
            let mut batch = VfxBatch::new_collector(None);
            let rig = r.frog_rig();
            fill_frog_skin_mesh(&mut batch, &rig, true);
            let center = rig.upper_point(Vec3::Y * 9.);
            let skin_meshes = batch.finish_collected();
            assert!(!skin_meshes.is_empty());
            for m in &skin_meshes {
                assert!(!m.indices.is_empty());
                assert!(m.indices.len() <= MAX_BATCH_INDICES);
                assert!(m.vertices.iter().all(|v| v.position.is_finite()
                    && v.position.distance(center) < 22. * rig.total_scale
                    && v.normal.is_finite()
                    && v.uv.is_finite()));
            }
            for mesh in &skin_meshes {
                assert!(
                    mesh.indices
                        .iter()
                        .all(|&i| (i as usize) < mesh.vertices.len())
                );
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|v| v.uv.min_element() >= 0. && v.uv.max_element() <= 1.)
                );
            }
            counts.push(
                skin_meshes
                    .iter()
                    .map(|m| m.indices.len() / 3)
                    .sum::<usize>(),
            );
        }
        assert!(counts.iter().all(|n| *n >= 62594 && *n == counts[0]));
    }

    #[test]
    fn textured_firearms_and_rubble_meshes_are_valid() {
        let mut r = Raid {
            time: INTRO + 2.0,
            ..Default::default()
        };
        r.broken[0] = true;
        r.collapse[0] = 0.85;
        r.spawn_collapse_chunks(0, 12, 1.0);
        for fk in FirearmKind::ALL {
            r.equipped_firearm = Some(fk);
            for fp in [false, true] {
                let f_meshes = build_firearms_meshes(&r, None, fp);
                assert!(!f_meshes.is_empty());
                for m in &f_meshes {
                    assert!(m.vertices.iter().all(|v| v.position.is_finite()
                        && v.normal.is_finite()
                        && (0.0..=1.0).contains(&v.uv.x)
                        && (0.0..=1.0).contains(&v.uv.y)));
                }
            }
        }
        let r_meshes = build_rubble_meshes(&r, None);
        assert!(!r_meshes.is_empty());
        for m in &r_meshes {
            assert!(m.vertices.iter().all(|v| v.position.is_finite()
                && v.normal.is_finite()
                && (0.0..=1.0).contains(&v.uv.x)
                && (0.0..=1.0).contains(&v.uv.y)));
        }
    }

    #[test]
    fn fp_viewmodel_arms_and_firearms_are_finite_for_all_8_weapons() {
        let cam_basis = Some((vec3(0., 1.66, -210.), vec3(0., 0., -1.), Vec3::X, Vec3::Y));
        for fk in FirearmKind::ALL {
            for ads in [0.0f32, 1.0f32] {
                let mut r = Raid {
                    time: INTRO + 2.0,
                    equipped_firearm: Some(fk),
                    player_first_person: true,
                    ads,
                    pump_anim: if fk == FirearmKind::Shotgun { 0.5 } else { 0.0 },
                    ..Default::default()
                };
                if ads > 0.7 && fk.is_scoped() {
                    assert!(build_fp_viewmodel_meshes(&r, None, cam_basis).is_empty());
                    assert!(build_fp_arms_meshes(&r, None, cam_basis).is_empty());
                } else {
                    let vm = build_fp_viewmodel_meshes(&r, None, cam_basis);
                    let arms = build_fp_arms_meshes(&r, None, cam_basis);
                    assert!(!vm.is_empty(), "{fk:?} ads={ads} vm empty");
                    assert!(!arms.is_empty(), "{fk:?} ads={ads} arms empty");
                    for m in vm.iter().chain(&arms) {
                        assert!(m.vertices.iter().all(|v| v.position.is_finite()
                            && v.normal.is_finite()
                            && v.uv.is_finite()));
                    }
                    r.pump_anim = 0.0;
                    let pose = compute_weapon_pose(&r, fk, true, cam_basis);
                    assert!(
                        pose.muzzle.is_finite()
                            && pose.grip_r.is_finite()
                            && pose.grip_l.is_finite()
                    );
                }
            }
        }
    }

    #[test]
    fn effect_overflow_waits_for_its_material() {
        let mut scratch = VfxScratch::new();
        let mut batch = VfxBatch::deferred(&mut scratch.sprites, None);
        for _ in 0..=MAX_BATCH_VERTS / 4 {
            batch.quad_uv([Vec3::ZERO; 4], [Vec2::ZERO; 4], WHITE, Vec4::ZERO);
        }
        let chunks = batch.finish_collected();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].vertices.len(), MAX_BATCH_VERTS);
        assert_eq!(chunks[1].vertices.len(), 4);
    }

    #[test]
    fn laser_tracks_crosshair_and_respects_vehicle_scope_and_toggle() {
        let mut r = Raid {
            equipped_firearm: Some(FirearmKind::AssaultRifle),
            aim_range: 13.,
            ..Default::default()
        };
        r.station_cd.fill(1.);
        let cam = Camera3D {
            position: vec3(0., 1.6, 0.),
            target: vec3(0., 1.6, -3.),
            ..Default::default()
        };
        let draw = |raid: &Raid| {
            let mut batch = VfxBatch::new_collector(None);
            field_equipment(raid, &cam, true, &mut batch);
            batch.finish_collected()
        };
        let geometry = draw(&r);
        let v = &geometry[0].vertices;
        let dot = (v[1].position + v[2].position) * 0.5;
        assert!(dot.distance(cam.position - Vec3::Z * 12.96) < 0.001);
        r.laser = false;
        assert!(draw(&r).is_empty());
        r.laser = true;
        r.player_in_vehicle = true;
        assert!(draw(&r).is_empty());
        r.player_in_vehicle = false;
        r.ir_blend = 1.;
        assert!(draw(&r).is_empty());
    }
    #[test]
    fn close_swarm_has_one_full_mesh_and_culls_behind_camera() {
        let mut raid = Raid::default();
        raid.spawn_mini_frogs(MAX_MINIS, false);
        let p = raid.mini_frogs[0].pos;
        for mf in &mut raid.mini_frogs {
            mf.pos = p;
            mf.y = 0.;
        }
        let cam = raid.mini_frogs[0].center() + Vec3::Z * 4.;
        let count = |forward, lite| {
            let mut b = VfxBatch::new_collector(None);
            fill_mini_frogs_mesh(&mut b, &raid, cam, forward, 900., lite);
            b.finish_collected()
                .iter()
                .map(|m| m.indices.len() / 3)
                .sum::<usize>()
        };
        assert_eq!(count(Vec3::Z, false), 0);
        assert_eq!(count(-Vec3::Z, false), 137658 + (MAX_MINIS - 1) * 13068);
        assert_eq!(count(-Vec3::Z, true), MAX_MINIS * 13068);
    }

    #[test]
    fn showcase_mini_frogs_and_assimilated_thermal_meshes_are_finite() {
        let mut r = Raid::default();
        r.setup_battle_showcase(true);
        assert!(r.ir_active() && r.ir_blend() > 0.99);
        assert!(!r.mini_frogs().is_empty());
        assert!(!r.assimilated_students().is_empty());
        let cam_pos = vec3(0., 2., -200.);
        let forward = (r.mini_frogs()[0].center() - cam_pos).normalize();

        let mut mf_batch = VfxBatch::new_collector(None);
        fill_mini_frogs_mesh(&mut mf_batch, &r, cam_pos, forward, 720., false);
        let mf_meshes = mf_batch.finish_collected();
        assert!(!mf_meshes.is_empty());
        for m in &mf_meshes {
            assert!(!m.indices.is_empty());
            assert!(
                m.vertices
                    .iter()
                    .all(|v| v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite())
            );
        }

        let mut st_batch = VfxBatch::new_collector(None);
        fill_assimilated_thermal_mesh(&mut st_batch, &r, cam_pos);
        let st_meshes = st_batch.finish_collected();
        assert!(!st_meshes.is_empty());
        for m in &st_meshes {
            assert!(!m.indices.is_empty());
            assert!(
                m.vertices
                    .iter()
                    .all(|v| v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite())
            );
        }

        // Verify reused scratch buffer keeps capacity and flushes safely across multiple batches.
        let mut scratch = VfxScratch::new();
        let mut b = VfxBatch::with_reused(&mut scratch.general, None);
        b.collected = Some(Vec::new());
        fill_mini_frogs_mesh(&mut b, &r, cam_pos, forward, 720., false);
        let out = b.finish_collected();
        assert!(!out.is_empty());
    }
}
