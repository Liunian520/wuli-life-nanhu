//! Scenic sky dome, seasonal garden & lake flora, hero art sculptures, campus
//! street props, and animated wildlife rendered with WebGL1-safe `#version 100`
//! shaders that match `campus.frag` lighting and atmospheric fog.
use crate::{boxue, campus, lake, landmarks, pt, xyz};
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams,
    UniformDesc, UniformType,
};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const MAX_VERTS: usize = 5500;
const MAX_INDICES: usize = 11000;

/// Water surface elevation matching `crate::lake` (`xyz(p, 0.024)`).
/// (`lake::underside` dips to `-0.055` beneath the arch spandrel; placing
/// surface lotuses and translucent koi slightly above `0.024` keeps them
/// visible instead of occluded behind the opaque water plane.)
const WATER_Y: f32 = 0.024;
const CULL_NORMAL: f32 = 155.0;
const CULL_LITE: f32 = 95.0;
const UV_INSET: f32 = 0.004;
const EAST_LOOKOUT: Vec2 = Vec2::new(104.0, -380.4);

const fn quad_uv(qx: u8, qy: u8) -> [f32; 4] {
    let u0 = qx as f32 * 0.5 + UV_INSET;
    let v0 = qy as f32 * 0.5 + UV_INSET;
    let span = 0.5 - UV_INSET * 2.0;
    [u0, v0, u0 + span, v0 + span]
}

// `flora_garden.png` (2x2 atlas)
const UV_HYDRANGEA: [f32; 4] = quad_uv(0, 0);
const UV_SAKURA: [f32; 4] = quad_uv(1, 0);
const UV_OSMANTHUS: [f32; 4] = quad_uv(0, 1);
const UV_CYPRESS: [f32; 4] = quad_uv(1, 1);

// `flora_lake.png` (2x2 atlas)
const UV_LOTUS: [f32; 4] = quad_uv(0, 0);
const UV_REED: [f32; 4] = quad_uv(1, 0);
const UV_WILLOW: [f32; 4] = quad_uv(0, 1);
const UV_PETAL: [f32; 4] = quad_uv(1, 1);

// `campus_props_atlas.png` (2x2 atlas)
const UV_BANNER: [f32; 4] = quad_uv(0, 0);
const UV_WHALE: [f32; 4] = quad_uv(1, 0);
const UV_SUNBOOK: [f32; 4] = quad_uv(0, 1);
const UV_BOARD: [f32; 4] = quad_uv(1, 1);

// `wildlife_atlas.png` (2x2 atlas)
// TL: egret facing +u; TR: top-down koi facing -v;
// BL: single right wing + body centerline hinge at u=0.250 (sampled by both wings);
// BR: top-down dove facing -v split along u=0.750 for gentle flapping.
const UV_EGRET: [f32; 4] = quad_uv(0, 0);
const UV_KOI: [f32; 4] = quad_uv(1, 0);
const UV_BUTTERFLY_WING: [f32; 4] = [0.245, 0.52, 0.485, 0.96];
const UV_DOVE_L: [f32; 4] = [0.504, 0.504, 0.750, 0.996];
const UV_DOVE_R: [f32; 4] = [0.750, 0.504, 0.996, 0.996];

const WHITE_UV: Vec2 = Vec2::new(0.5, 0.5);
const FULL_UV: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

const SKY_VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec3 CamPos;
varying vec3 v_dir;
void main() {
    vec3 world_pos = position * 400.0 + CamPos;
    vec4 clip = Projection * Model * vec4(world_pos, 1.0);
    gl_Position = vec4(clip.xy, clip.w * 0.9999, clip.w);
    v_dir = position;
}
"#;

const SKY_FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform float Time;
uniform float Mood;
uniform float Thermal;
varying vec3 v_dir;
void main() {
    vec3 d = normalize(v_dir);
    float u = fract(atan(d.z, d.x) / 6.2831853 + 0.5 + Time * 0.0025);
    float v = clamp(0.80 - (asin(clamp(d.y, -1.0, 1.0)) / 1.5707963) * 0.78, 0.02, 0.98);
    vec3 col = texture2D(Texture, vec2(u, v)).rgb;

    float horizon = 1.0 - smoothstep(-0.04, 0.48, d.y);
    if (Mood > 0.5 && Mood < 1.5) {
        // Bright azure day: cool zenith, clean white cumulus, softened golden rim.
        vec3 day_tint = mix(vec3(0.90, 0.98, 1.12), vec3(0.80, 0.94, 1.18), horizon);
        float luma = dot(col, vec3(0.299, 0.587, 0.114));
        col = mix(vec3(luma), col, 0.72) * day_tint;
        col = mix(col, vec3(0.76, 0.89, 0.98), horizon * 0.48);
        col = mix(col, vec3(0.24, 0.56, 0.90), smoothstep(0.32, 0.95, d.y) * 0.34);
    } else if (Mood >= 1.5) {
        // Soft sakura morning: pastel blush-lavender glow across clouds and horizon.
        vec3 morning = mix(vec3(0.96, 0.90, 1.02), vec3(1.06, 0.88, 0.94), horizon);
        col = col * morning;
        col = mix(col, vec3(0.95, 0.83, 0.89), horizon * 0.42);
    } else {
        // Golden sunset: warm amber horizon paired with crisp twilight zenith.
        col *= mix(vec3(0.96, 0.95, 1.05), vec3(1.06, 0.96, 0.88), horizon);
        col = mix(col, vec3(0.95, 0.78, 0.70), horizon * 0.24);
    }

    vec3 sun = normalize(vec3(-1.08, 1.0, 0.64));
    float a = max(0.0, dot(d, sun));
    vec3 sun_col = Mood < 0.5 ? vec3(1.0, 0.78, 0.44) : (Mood < 1.5 ? vec3(1.0, 0.95, 0.80) : vec3(1.0, 0.86, 0.78));
    col += sun_col * (0.26 * pow(a, 10.0) + 0.54 * pow(a, 120.0) + 0.82 * pow(a, 900.0));
    if (Thermal > 0.001) {
        float luma = dot(col, vec3(0.299, 0.587, 0.114));
        vec3 sky_th = mix(vec3(0.068, 0.108, 0.220), vec3(0.022, 0.034, 0.100), smoothstep(-0.02, 0.55, d.y));
        sky_th += vec3(0.042, 0.068, 0.128) * smoothstep(0.32, 0.88, luma);
        sky_th += vec3(0.18, 0.14, 0.28) * pow(a, 32.0);
        col = mix(col, sky_th, Thermal);
    }
    gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const SCENERY_VERT: &str = r#"#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Model;
uniform mat4 Projection;
uniform float Time;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
void main() {
    vec3 p = position;
    float sway = normal.w;
    if (sway > 0.0001) {
        float gust = sin(Time * 2.1 + p.x * 0.19 + p.z * 0.17);
        p.x += gust * sway;
        p.z += gust * sway * 0.62;
    }
    gl_Position = Projection * Model * vec4(p, 1.0);
    v_pos = p;
    v_uv = texcoord;
    v_col = color0 / 255.0;
    v_n = normal.xyz;
}
"#;

const CUTOUT_FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform float Mood;
uniform vec4 View;
uniform float Thermal;
uniform float Heat;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
void main() {
    vec4 t = texture2D(Texture, v_uv);
    if (t.a < 0.42) discard;
    vec3 base = t.rgb * v_col.rgb;
    vec3 sun = normalize(vec3(-1.08, 1.0, 0.64));
    float shade = dot(v_n, v_n) > 0.001
        ? clamp(dot(normalize(v_n), sun) * 0.44 + 0.58, 0.24, 1.0)
        : 0.78;
    vec3 cool_s = Mood < 0.5 ? vec3(0.56, 0.54, 0.68) : (Mood < 1.5 ? vec3(0.54, 0.63, 0.76) : vec3(0.62, 0.58, 0.70));
    vec3 warm_s = Mood < 0.5 ? vec3(1.16, 0.98, 0.84) : (Mood < 1.5 ? vec3(1.09, 1.05, 0.99) : vec3(1.10, 1.00, 0.98));
    vec3 light = mix(cool_s, warm_s, shade);
    vec3 result = base * light;
    float dist = length(v_pos - View.xyz);
    float range = dist * mix(1.0, 0.27, smoothstep(18.0, 200.0, View.y));
    float fog = 1.0 - exp(-0.00078 * range - 0.0000024 * range * range);
    float sat = Mood < 0.5 ? 1.0 : (Mood < 1.5 ? 1.015 : 1.0);
    result = mix(vec3(dot(result, vec3(0.299, 0.587, 0.114))), result, sat);
    result = (result - 0.38) * 1.035 + 0.38;
    vec3 excess = max(result - 0.76, vec3(0.0));
    result = min(result, vec3(0.76)) + excess / (1.0 + 2.8 * excess);
    vec3 fog_col = Mood < 0.5 ? vec3(0.91, 0.78, 0.75) : (Mood < 1.5 ? vec3(0.78, 0.87, 0.95) : vec3(0.93, 0.83, 0.88));
    result = mix(result, fog_col, fog);
    if (Thermal > 0.001) {
        float luma = dot(result, vec3(0.299, 0.587, 0.114));
        vec3 cold = mix(vec3(0.036, 0.064, 0.175), vec3(0.145, 0.245, 0.425), clamp(luma * 0.95 + 0.12, 0.0, 1.0));
        vec3 warm = mix(vec3(0.96, 0.44, 0.12), vec3(1.0, 0.88, 0.40), clamp(luma * 1.2, 0.0, 1.0));
        result = mix(result, mix(cold, warm, Heat), Thermal);
    }
    gl_FragColor = vec4(clamp(result, 0.0, 1.0), 1.0);
}
"#;

const BLEND_FRAG: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform float Mood;
uniform vec4 View;
uniform float Thermal;
uniform float Heat;
varying vec3 v_pos;
varying vec2 v_uv;
varying vec4 v_col;
varying vec3 v_n;
void main() {
    vec4 t = texture2D(Texture, v_uv);
    float a = t.a * v_col.a;
    if (a < 0.06) discard;
    vec3 cool_s = Mood < 0.5 ? vec3(0.56, 0.54, 0.68) : (Mood < 1.5 ? vec3(0.54, 0.63, 0.76) : vec3(0.62, 0.58, 0.70));
    vec3 warm_s = Mood < 0.5 ? vec3(1.16, 0.98, 0.84) : (Mood < 1.5 ? vec3(1.09, 1.05, 0.99) : vec3(1.10, 1.00, 0.98));
    vec3 light = mix(cool_s, warm_s, 0.84);
    vec3 result = t.rgb * v_col.rgb * light;
    float dist = length(v_pos - View.xyz);
    float range = dist * mix(1.0, 0.27, smoothstep(18.0, 200.0, View.y));
    float fog = 1.0 - exp(-0.00078 * range - 0.0000024 * range * range);
    float sat = Mood < 0.5 ? 1.0 : (Mood < 1.5 ? 1.015 : 1.0);
    result = mix(vec3(dot(result, vec3(0.299, 0.587, 0.114))), result, sat);
    result = (result - 0.38) * 1.035 + 0.38;
    vec3 excess = max(result - 0.76, vec3(0.0));
    result = min(result, vec3(0.76)) + excess / (1.0 + 2.8 * excess);
    vec3 fog_col = Mood < 0.5 ? vec3(0.91, 0.78, 0.75) : (Mood < 1.5 ? vec3(0.78, 0.87, 0.95) : vec3(0.93, 0.83, 0.88));
    result = mix(result, fog_col, fog);
    if (Thermal > 0.001) {
        float luma = dot(result, vec3(0.299, 0.587, 0.114));
        vec3 cold = mix(vec3(0.05, 0.09, 0.23), vec3(0.18, 0.30, 0.48), clamp(luma, 0.0, 1.0));
        vec3 warm = mix(vec3(0.98, 0.50, 0.12), vec3(1.0, 0.90, 0.44), clamp(luma, 0.0, 1.0));
        result = mix(result, mix(cold, warm, Heat), Thermal);
    }
    gl_FragColor = vec4(clamp(result, 0.0, 1.0), clamp(a * (1.0 - fog * 0.45), 0.0, 1.0));
}
"#;

fn ground(p: Vec2) -> f32 {
    campus::grade(p).max(boxue::grade(p))
}

fn on_central_promenade(p: Vec2, half_width: f32) -> bool {
    p.x.abs() < half_width && ((35.0..=105.0).contains(&p.y) || (-265.0..=-85.0).contains(&p.y))
}

fn on_bridge_corridor(p: Vec2, margin: f32) -> bool {
    (p.x - lake::CENTER.x).abs() < lake::WIDTH + margin
        && (p.y - lake::CENTER.y).abs() < lake::HALF_RUN + margin
}

fn hash_unit(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00ff_ffff) as f32 / 16_777_216.0
}

fn shade_hex(hex: u32, mul: f32) -> Color {
    let base = Color::from_hex(hex);
    Color::new(
        (base.r * mul).clamp(0.0, 1.0),
        (base.g * mul).clamp(0.0, 1.0),
        (base.b * mul).clamp(0.0, 1.0),
        1.0,
    )
}

fn rgba_hex(hex: u32, a: f32) -> Color {
    let base = Color::from_hex(hex);
    Color::new(base.r, base.g, base.b, a.clamp(0.0, 1.0))
}

#[derive(Clone, Copy)]
struct SceneryStats {
    peak_verts: usize,
    peak_indices: usize,
    total_verts: usize,
    total_indices: usize,
    flushes: usize,
}

struct SceneryScratch {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

struct SceneryBatch<'a> {
    vertices: &'a mut Vec<Vertex>,
    indices: &'a mut Vec<u16>,
    texture: Option<Texture2D>,
    stats: SceneryStats,
}

impl<'a> SceneryBatch<'a> {
    fn new(texture: Option<&Texture2D>, scratch: &'a mut SceneryScratch) -> Self {
        scratch.vertices.clear();
        scratch.indices.clear();
        Self {
            vertices: &mut scratch.vertices,
            indices: &mut scratch.indices,
            texture: texture.cloned(),
            stats: SceneryStats {
                peak_verts: 0,
                peak_indices: 0,
                total_verts: 0,
                total_indices: 0,
                flushes: 0,
            },
        }
    }

    fn reserve(&mut self, verts: usize, inds: usize) {
        if self.vertices.len() + verts > MAX_VERTS || self.indices.len() + inds > MAX_INDICES {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.indices.is_empty() {
            return;
        }
        let v_len = self.vertices.len();
        let i_len = self.indices.len();
        self.stats.peak_verts = self.stats.peak_verts.max(v_len);
        self.stats.peak_indices = self.stats.peak_indices.max(i_len);
        self.stats.total_verts += v_len;
        self.stats.total_indices += i_len;
        self.stats.flushes += 1;

        if let Some(tex) = &self.texture {
            let mesh = Mesh {
                vertices: std::mem::take(self.vertices),
                indices: std::mem::take(self.indices),
                texture: Some(tex.clone()),
            };
            draw_mesh(&mesh);
            // Reclaim heap capacity so subsequent batches incur zero allocations.
            *self.vertices = mesh.vertices;
            *self.indices = mesh.indices;
        }
        self.vertices.clear();
        self.indices.clear();
    }

    fn quad_sway(&mut self, p: [Vec3; 4], uv: [Vec2; 4], col: Color, norm: [Vec4; 4]) {
        self.reserve(4, 6);
        let base = self.vertices.len() as u16;
        for i in 0..4 {
            let mut v = Vertex::new2(p[i], uv[i], col);
            v.normal = norm[i];
            self.vertices.push(v);
        }
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4], col: Color, norm: Vec3, sway: f32) {
        self.quad_sway(p, uv, col, [norm.extend(sway); 4]);
    }

    /// Upright card anchored at `base_center` (bottom edge center), facing perpendicular to `right`.
    #[allow(clippy::too_many_arguments)]
    fn upright_card(
        &mut self,
        base_center: Vec3,
        right: Vec3,
        width: f32,
        height: f32,
        uv_rect: [f32; 4],
        col: Color,
        norm: Vec3,
        sway_top: f32,
        sway_bot: f32,
    ) {
        let half = right * (width * 0.5);
        let top = Vec3::Y * height;
        let [u0, v0, u1, v1] = uv_rect;
        let p = [
            base_center - half,
            base_center + half,
            base_center + half + top,
            base_center - half + top,
        ];
        let uv = [vec2(u0, v1), vec2(u1, v1), vec2(u1, v0), vec2(u0, v0)];
        let n = [
            norm.extend(sway_bot),
            norm.extend(sway_bot),
            norm.extend(sway_top),
            norm.extend(sway_top),
        ];
        self.quad_sway(p, uv, col, n);
    }

    fn crossed_flora(
        &mut self,
        pos: Vec3,
        size: Vec2,
        yaw: f32,
        uv: [f32; 4],
        col: Color,
        sway: f32,
    ) {
        let sunk = pos - Vec3::Y * (size.y * 0.08);
        for offset in [0.0, 1.05, 2.1] {
            let a = yaw + offset;
            let right = vec3(a.cos(), 0.0, a.sin());
            let side = vec3(-a.sin(), 0.0, a.cos());
            let n = (side * 0.34 + Vec3::Y * 0.94).normalize();
            self.upright_card(sunk, right, size.x, size.y, uv, col, n, sway, 0.0);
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
        uv_rect: [f32; 4],
        col: Color,
    ) {
        let (s, c_a) = spin.sin_cos();
        let rx = (cam_right * c_a + cam_up * s) * (size.x * 0.5);
        let ry = (-cam_right * s + cam_up * c_a) * (size.y * 0.5);
        let [u0, v0, u1, v1] = uv_rect;
        let p = [
            center - rx - ry,
            center + rx - ry,
            center + rx + ry,
            center - rx + ry,
        ];
        let uv = [vec2(u0, v1), vec2(u1, v1), vec2(u1, v0), vec2(u0, v0)];
        self.quad(p, uv, col, Vec3::Y, 0.0);
    }

    fn box_solid(&mut self, center: Vec3, size: Vec3, yaw: f32, hex: u32) {
        let rot = Quat::from_rotation_y(-yaw);
        let hx = rot * (Vec3::X * size.x * 0.5);
        let hy = Vec3::Y * (size.y * 0.5);
        let hz = rot * (Vec3::Z * size.z * 0.5);
        let faces = [
            (hx, hz, hy, Vec3::X, 0.84),
            (-hx, hz, hy, -Vec3::X, 0.94),
            (hz, hx, hy, Vec3::Z, 0.91),
            (-hz, hx, hy, -Vec3::Z, 0.82),
            (hy, hx, hz, Vec3::Y, 1.00),
            (-hy, hx, hz, -Vec3::Y, 0.68),
        ];
        for (o, u, v, n_local, k) in faces {
            let q = center + o;
            let n = (rot * n_local).normalize_or_zero();
            self.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                [WHITE_UV; 4],
                shade_hex(hex, k),
                n,
                0.0,
            );
        }
    }

    fn post_solid(&mut self, base: Vec3, height: f32, radius: f32, hex: u32) {
        let segs = 6;
        let col = Color::from_hex(hex);
        for i in 0..segs {
            let a0 = i as f32 * TAU / segs as f32;
            let a1 = (i + 1) as f32 * TAU / segs as f32;
            let d0 = vec3(a0.cos(), 0.0, a0.sin());
            let d1 = vec3(a1.cos(), 0.0, a1.sin());
            let n = (d0 + d1).normalize();
            self.quad(
                [
                    base + d0 * radius,
                    base + d1 * radius,
                    base + d1 * radius + Vec3::Y * height,
                    base + d0 * radius + Vec3::Y * height,
                ],
                [WHITE_UV; 4],
                col,
                n,
                0.0,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum GardenKind {
    Hydrangea,
    Sakura,
    Osmanthus,
    Cypress,
}

impl GardenKind {
    fn from_idx(i: usize) -> Self {
        match i % 4 {
            0 => Self::Hydrangea,
            1 => Self::Sakura,
            2 => Self::Osmanthus,
            _ => Self::Cypress,
        }
    }

    fn uv(self) -> [f32; 4] {
        match self {
            Self::Hydrangea => UV_HYDRANGEA,
            Self::Sakura => UV_SAKURA,
            Self::Osmanthus => UV_OSMANTHUS,
            Self::Cypress => UV_CYPRESS,
        }
    }
}

#[derive(Clone, Copy)]
struct FloraSpot {
    pos: Vec3,
    w: f32,
    h: f32,
    yaw: f32,
    kind: GardenKind,
    tint: u32,
}

#[derive(Clone, Copy)]
struct LotusSpot {
    pos: Vec2,
    radius: f32,
    yaw: f32,
    has_bloom: bool,
}

#[derive(Clone, Copy)]
struct ReedSpot {
    pos: Vec2,
    w: f32,
    h: f32,
    yaw: f32,
}

#[derive(Clone, Copy)]
struct WillowSpot {
    anchor: Vec3,
    w: f32,
    drop: f32,
    yaw: f32,
}

#[derive(Clone, Copy)]
struct SculptureSpot {
    pos: Vec3,
    yaw: f32,
    scale: f32,
    whale: bool,
}

#[derive(Clone, Copy)]
struct BannerSpot {
    pole: Vec3,
    arm_dir: Vec2,
    w: f32,
    h: f32,
    has_pole: bool,
    pole_top: f32,
}

#[derive(Clone, Copy)]
struct HaloSpot {
    pos: Vec3,
    size: f32,
    alpha: f32,
    color: u32,
}

#[derive(Clone, Copy)]
struct BoardSpot {
    pos: Vec3,
    yaw: f32,
}

#[derive(Clone, Copy)]
struct CanopySpot {
    pos: Vec3,
    yaw: f32,
    w: f32,
    d: f32,
}

#[derive(Clone, Copy)]
struct BenchSpot {
    pos: Vec3,
    yaw: f32,
}

#[derive(Clone, Copy)]
struct EgretTrack {
    center: Vec2,
    rx: f32,
    rz: f32,
    alt: f32,
    speed: f32,
    phase: f32,
    size: f32,
}

#[derive(Clone, Copy)]
struct KoiTrack {
    center: Vec2,
    ax: f32,
    az: f32,
    speed: f32,
    phase: f32,
    len: f32,
    tint: u32,
}

#[derive(Clone, Copy)]
struct ButterflyTrack {
    center: Vec3,
    radius: f32,
    speed: f32,
    flap_hz: f32,
    phase: f32,
    span: f32,
    tint: u32,
}

#[derive(Clone, Copy)]
struct DoveTrack {
    center: Vec2,
    rx: f32,
    rz: f32,
    alt: f32,
    speed: f32,
    phase: f32,
    span: f32,
}

struct SceneryData {
    flora: Vec<FloraSpot>,
    lotuses: Vec<LotusSpot>,
    reeds: Vec<ReedSpot>,
    willows: Vec<WillowSpot>,
    sculptures: Vec<SculptureSpot>,
    banners: Vec<BannerSpot>,
    halos: Vec<HaloSpot>,
    boards: Vec<BoardSpot>,
    canopies: Vec<CanopySpot>,
    benches: Vec<BenchSpot>,
    egrets: Vec<EgretTrack>,
    koi: Vec<KoiTrack>,
    butterflies: Vec<ButterflyTrack>,
    doves: Vec<DoveTrack>,
}

impl SceneryData {
    fn bake() -> Self {
        let mut flora = Vec::new();
        let mut push_flora = |pos: Vec3, w: f32, h: f32, yaw: f32, kind: GardenKind, tint: u32| {
            let p2 = pos.xz();
            if on_central_promenade(p2, 6.5) || lake::depth(p2) > 0.01 {
                return;
            }
            flora.push(FloraSpot {
                pos,
                w,
                h,
                yaw,
                kind,
                tint,
            });
        };

        // 1. Houde Square main flowerbeds (matching `library/houde.rs`).
        let lib_x = -3.25_f32;
        for (side_idx, k) in [-1.0_f32, 1.0].iter().enumerate() {
            let bx = lib_x + k * 42.4;
            for i in 0..14 {
                let u = -18.5 + i as f32 * 2.85;
                let row = if i % 2 == 0 { -3.1 } else { 2.8 };
                let p = pt(bx + u, 70.25 + row);
                let h_r = hash_unit((side_idx as u32) * 97 + i as u32 * 31);
                let kind = GardenKind::from_idx(i + side_idx);
                push_flora(
                    xyz(p, ground(p)),
                    2.2 + h_r * 0.9,
                    1.45 + h_r * 0.85,
                    h_r * TAU,
                    kind,
                    0xffffff,
                );
            }
            // Opposite beds along Ligong Avenue (`z = 106.7`).
            for i in 0..8 {
                let p = pt(
                    k * (14.5 + i as f32 * 6.1),
                    106.7 + (i % 2) as f32 * 1.1 - 0.55,
                );
                let h_r = hash_unit(400 + (side_idx as u32) * 53 + i as u32 * 19);
                push_flora(
                    xyz(p, ground(p)),
                    2.4 + h_r * 0.7,
                    1.6 + h_r * 0.7,
                    h_r * TAU,
                    GardenKind::from_idx(i + 2),
                    0xfbf7f0,
                );
            }
            // Library flank beds (`x = -71.4` and `70.75`).
            let fx = if *k < 0.0 { -71.4 } else { 70.75 };
            for (span_idx, (za, zb)) in [(-59.0_f32, -25.0_f32), (-16.0, 14.0), (23.0, 59.0)]
                .into_iter()
                .enumerate()
            {
                for i in 0..4 {
                    let z = za + 4.0 + (zb - za - 8.0) * i as f32 / 3.0;
                    let p = pt(fx, z);
                    let h_r = hash_unit(800 + (side_idx * 30 + span_idx * 11 + i) as u32 * 17);
                    push_flora(
                        xyz(p, ground(p)),
                        2.1 + h_r * 0.6,
                        1.4 + h_r * 0.7,
                        h_r * TAU,
                        GardenKind::from_idx(i + span_idx),
                        0xffffff,
                    );
                }
            }
            // Library stepped stair cheek planters (`z = 47..62`).
            let cheek_x = lib_x + k * 12.45;
            for n in 0..6 {
                let d = 2.5;
                let z = -1.0 + (63.0 - (n as f32 + 0.5) * d);
                let top_y = 0.9 * (n as f32 + 1.0) + 0.56;
                let kind = if n % 2 == 0 {
                    GardenKind::Hydrangea
                } else if n % 3 == 0 {
                    GardenKind::Sakura
                } else {
                    GardenKind::Cypress
                };
                push_flora(
                    vec3(cheek_x, top_y, z),
                    1.65,
                    1.15 + (n % 2) as f32 * 0.35,
                    n as f32 * 1.1 + k * 0.4,
                    kind,
                    0xffffff,
                );
            }
            // Library south stepped terraces (`level = 0..5`).
            for level in 0..5 {
                let r = level as f32;
                let ax = 52.5 + r * 2.7;
                let az = 48.0 + r * 3.0;
                let h = (5.0 - r) * 1.08 + 0.25;
                let w = ax + 2.7 - 20.65;
                let count = ((w - 2.0) / 5.4).floor().max(2.0) as usize;
                for j in 0..count {
                    let frac = (j as f32 + 0.5) / count as f32;
                    let x = lib_x + k * (21.6 + frac * (w - 2.0));
                    let z = -1.0 + az + 1.5;
                    let h_r = hash_unit(1200 + (side_idx * 41 + level * 13 + j * 7) as u32);
                    push_flora(
                        vec3(x, h, z),
                        2.1 + h_r * 0.5,
                        1.45 + h_r * 0.65,
                        h_r * TAU,
                        GardenKind::from_idx(level + j),
                        0xffffff,
                    );
                }
            }
        }

        // 2. Boxue Promenade side beds (`z = -208..-90, |x| >= 11.5`) & 4 forecourt shrub edges.
        for (side_idx, k) in [-1.0_f32, 1.0].iter().enumerate() {
            // Inner Promenade beds near z = -203.5 and -188.0 (`|x| = 12..19`).
            for (bi, bz) in [-203.5_f32, -188.0].into_iter().enumerate() {
                for j in 0..3 {
                    let x = k * (12.2 + j as f32 * 3.1);
                    let p = pt(x, bz);
                    let h_r = hash_unit(1500 + (side_idx * 19 + bi * 7 + j * 3) as u32);
                    push_flora(
                        xyz(p, ground(p)),
                        2.15 + h_r * 0.5,
                        1.5 + h_r * 0.6,
                        h_r * TAU,
                        GardenKind::from_idx(bi + j + side_idx),
                        0xffffff,
                    );
                }
            }
            // Mid beds around `x = ±34.0` (avoid stair opening at `z = -202`).
            for z in [-206.6_f32, -196.2, -191.2, -185.6] {
                for dx in [-4.0_f32, 4.0] {
                    let p = pt(k * (34.0 + dx), z);
                    let h_r = hash_unit(
                        1700 + ((z.abs() as u32) * 13) + side_idx as u32 * 5 + dx.abs() as u32,
                    );
                    push_flora(
                        xyz(p, ground(p)),
                        2.3 + h_r * 0.6,
                        1.55 + h_r * 0.65,
                        h_r * TAU,
                        GardenKind::from_idx((z.abs() as usize) + side_idx),
                        0xffffff,
                    );
                }
            }
            // Outer Boxue beds at `x = ±51.5`.
            for (ri, (z_mid, depth)) in [(-195.75_f32, 24.5_f32), (-139.7, 11.6), (-97.0, 21.5)]
                .into_iter()
                .enumerate()
            {
                let count = (depth / 5.5).round().max(2.0) as usize;
                for j in 0..count {
                    let z = z_mid - depth * 0.36
                        + depth * 0.72 * (j as f32 / (count - 1).max(1) as f32);
                    let x = k * (51.5 + if j % 2 == 0 { -2.4 } else { 2.4 });
                    let p = pt(x, z);
                    let h_r = hash_unit(2100 + (side_idx * 47 + ri * 17 + j * 11) as u32);
                    push_flora(
                        xyz(p, ground(p)),
                        2.35 + h_r * 0.65,
                        1.65 + h_r * 0.8,
                        h_r * TAU,
                        GardenKind::from_idx(ri + j + side_idx * 2),
                        0xffffff,
                    );
                }
            }
            for z in [-127.8_f32, -114.8] {
                let p = pt(k * 51.5, z);
                let h_r = hash_unit(2400 + (z.abs() as u32) + side_idx as u32 * 23);
                push_flora(
                    xyz(p, ground(p)),
                    2.4,
                    1.7,
                    h_r * TAU,
                    GardenKind::Osmanthus,
                    0xffffff,
                );
            }
            // Boxue 4 forecourt shrub edges (`(±19.6, -267.5)` & `(±29.7, -250.5)`).
            for (si, (cx, cz)) in [(19.6_f32, -267.5_f32), (29.7, -250.5)]
                .into_iter()
                .enumerate()
            {
                let center = pt(k * cx, cz);
                for j in 0..5 {
                    let a = j as f32 * TAU / 5.0 + 0.35;
                    let p = center + pt(a.cos(), a.sin()) * 3.4;
                    let h_r = hash_unit(2700 + (side_idx * 31 + si * 11 + j * 5) as u32);
                    push_flora(
                        xyz(p, ground(p)),
                        1.95 + h_r * 0.45,
                        1.35 + h_r * 0.55,
                        a + FRAC_PI_2,
                        GardenKind::from_idx(si + j),
                        0xffffff,
                    );
                }
            }
        }

        // 3. Xiongchu Gate (`landmarks::GATE`, rotated PI/4), Zhuoyue Gate (`landmarks::SOUTH`).
        let gate_rot = Vec2::from_angle(PI * 0.25);
        for side in [-1.0_f32, 1.0] {
            for z_off in [-9.0_f32, 0.0, 9.0] {
                let p = landmarks::GATE + gate_rot.rotate(pt(side * 26.0, z_off));
                let h_r = hash_unit(3100 + ((side > 0.0) as u32) * 37 + (z_off.abs() as u32));
                push_flora(
                    xyz(p, ground(p)),
                    2.6 + h_r * 0.6,
                    2.0 + h_r * 0.8,
                    h_r * TAU,
                    if z_off == 0.0 {
                        GardenKind::Sakura
                    } else {
                        GardenKind::Hydrangea
                    },
                    0xffffff,
                );
            }
            for z_off in [-10.0_f32, -2.0, 7.0] {
                let p = landmarks::SOUTH + pt(side * 26.2, z_off);
                let h_r = hash_unit(3300 + ((side > 0.0) as u32) * 41 + (z_off.abs() as u32));
                push_flora(
                    xyz(p, ground(p)),
                    2.6 + h_r * 0.6,
                    2.05 + h_r * 0.75,
                    h_r * TAU,
                    if z_off < 0.0 {
                        GardenKind::Osmanthus
                    } else {
                        GardenKind::Sakura
                    },
                    0xffffff,
                );
            }
        }

        // 4. Sports Stadium outer apron (east grass edge beyond parking stalls + south ring).
        for i in 0..8 {
            let t = 0.08 + i as f32 * 0.12;
            let p = pt(-307.0 + 36.0 * t + 11.8, 442.0 + 162.0 * t - 2.2);
            let h_r = hash_unit(3500 + i as u32 * 29);
            push_flora(
                xyz(p, ground(p)),
                2.5 + h_r * 0.7,
                1.8 + h_r * 0.8,
                h_r * TAU,
                GardenKind::from_idx(i),
                0xffffff,
            );
        }
        for i in 0..6 {
            let a = (i as f32 - 2.5) * 0.12;
            let p = landmarks::STADIUM + pt(a.sin(), a.cos()) * 116.5;
            if (p.x + 365.0).abs() > 11.0 {
                let h_r = hash_unit(3700 + i as u32 * 17);
                push_flora(
                    xyz(p, ground(p)),
                    2.6,
                    1.9,
                    h_r * TAU,
                    GardenKind::from_idx(i + 1),
                    0xffffff,
                );
            }
        }

        // 5. Zhiyuan dorm entrance garden accents.
        for (idx, (x, z)) in [
            (-384.5_f32, 74.2_f32),
            (-371.5, 74.2),
            (-403.5, 71.0),
            (-403.5, 62.5),
            (-263.5, -45.5),
            (-263.5, -60.0),
            (-264.5, 22.0),
            (-264.5, 36.2),
            (-347.5, 40.5),
            (-360.5, 40.5),
        ]
        .into_iter()
        .enumerate()
        {
            let p = pt(x, z);
            let h_r = hash_unit(3900 + idx as u32 * 23);
            push_flora(
                xyz(p, ground(p)),
                2.05 + h_r * 0.55,
                1.45 + h_r * 0.6,
                h_r * TAU,
                GardenKind::from_idx(idx),
                0xffffff,
            );
        }

        // 6. Floating lotus & lily pads across the 5 `campus::pond` coves.
        let mut lotuses = Vec::new();
        for (ci, (side, j)) in [(1.0_f32, 0usize), (1.0, 2), (1.0, 5), (-1.0, 0), (-1.0, 2)]
            .into_iter()
            .enumerate()
        {
            let (center, radii) = campus::pond(side, j);
            for ring in 0..2 {
                let count = if ring == 0 { 6 } else { 10 };
                let scale = if ring == 0 { 0.42 } else { 0.78 };
                for i in 0..count {
                    let seed = (ci * 97 + ring * 31 + i * 13) as u32 + 5000;
                    let a = i as f32 * TAU / count as f32 + hash_unit(seed) * 0.42;
                    let p = center
                        + pt(a.cos() * radii.x * scale, a.sin() * radii.y * scale)
                        + pt(hash_unit(seed + 1) - 0.5, hash_unit(seed + 2) - 0.5) * 1.4;
                    if lake::depth(p) > 0.14 && !on_bridge_corridor(p, 1.5) {
                        lotuses.push(LotusSpot {
                            pos: p,
                            radius: 1.05 + hash_unit(seed + 3) * 0.85,
                            yaw: hash_unit(seed + 4) * TAU,
                            has_bloom: i % 2 == 0 || ring == 0,
                        });
                    }
                }
            }
        }

        // 7. Wind-swaying shoreline reeds / cattails (`0.02 < lake::depth < 0.35`).
        let mut reeds = Vec::new();
        let mut xi = 0u32;
        let mut x = -208.0_f32;
        while x <= 210.0 {
            let mut zi = 0u32;
            let mut z = -410.0_f32;
            while z <= -314.0 {
                let seed = 6200 + xi * 73 + zi * 29;
                let p = pt(
                    x + (hash_unit(seed) - 0.5) * 2.6,
                    z + (hash_unit(seed + 1) - 0.5) * 2.2,
                );
                let d = lake::depth(p);
                if d > 0.02
                    && d < 0.35
                    && !on_bridge_corridor(p, 1.6)
                    && p.distance(EAST_LOOKOUT) > 6.2
                {
                    reeds.push(ReedSpot {
                        pos: p,
                        w: 1.15 + hash_unit(seed + 2) * 0.75,
                        h: 1.25 + hash_unit(seed + 3) * 0.72,
                        yaw: hash_unit(seed + 4) * TAU,
                    });
                }
                z += 5.5;
                zi += 1;
            }
            x += 6.2;
            xi += 1;
        }

        // 8. Hanging weeping willow curtains around East Lookout and Arch Bridge approaches.
        let mut willows = Vec::new();
        for (wi, &(wx, wz)) in [
            (-18.0_f32, -383.0_f32),
            (24.0, -382.0),
            (-19.0, -405.0),
            (22.0, -407.0),
            (63.0, -374.0),
            (-69.0, -366.0),
            (83.0, -364.0),
            (129.0, -324.0),
            (108.5, -377.5),
            (99.5, -378.5),
        ]
        .iter()
        .enumerate()
        {
            let curtains = if !(4..8).contains(&wi) { 5 } else { 3 };
            for i in 0..curtains {
                let seed = 7400 + (wi * 17 + i * 7) as u32;
                let a = i as f32 * TAU / curtains as f32 + hash_unit(seed) * 0.4;
                let r = 1.6 + hash_unit(seed + 1) * 1.3;
                let p = pt(wx + a.cos() * r, wz + a.sin() * r);
                willows.push(WillowSpot {
                    anchor: xyz(p, 4.7 + hash_unit(seed + 2) * 0.9),
                    w: 1.85 + hash_unit(seed + 3) * 0.85,
                    drop: 2.55 + hash_unit(seed + 4) * 1.05,
                    yaw: a + FRAC_PI_2,
                });
            }
        }

        // 9. Iconic hero sculptures on tiered stone plinths.
        let sculptures = vec![
            SculptureSpot {
                pos: xyz(pt(-19.8, 65.5), ground(pt(-19.8, 65.5))),
                yaw: 0.08,
                scale: 1.0,
                whale: true,
            },
            SculptureSpot {
                pos: xyz(pt(13.3, 65.5), ground(pt(13.3, 65.5))),
                yaw: -0.08,
                scale: 1.0,
                whale: false,
            },
            SculptureSpot {
                pos: xyz(pt(100.8, -382.5), ground(pt(100.8, -382.5))),
                yaw: -0.45,
                scale: 0.64,
                whale: true,
            },
        ];

        // 10. WHUT blue-gold vertical banners & warm lantern halos.
        let mut banners = Vec::new();
        let mut halos = Vec::new();

        // Houde Square lampposts (`x = -3.25 ± (12.6, 36.6, 60.6), z = 79.8`).
        for k in [-1.0_f32, 1.0] {
            for off in [12.6_f32, 36.6, 60.6] {
                let x = lib_x + k * off;
                let z = 79.8;
                banners.push(BannerSpot {
                    pole: vec3(x, 2.7, z),
                    arm_dir: pt(k, 0.0),
                    w: 1.15,
                    h: 2.25,
                    has_pole: false,
                    pole_top: 5.64,
                });
                halos.push(HaloSpot {
                    pos: vec3(x, 5.58, z + 0.72),
                    size: 1.85,
                    alpha: 0.42,
                    color: 0xffdf9a,
                });
            }
            // Library stair light posts (`x = -3.25 ± 10.57, z = 49.0, 58.0`).
            for z in [49.0_f32, 58.0] {
                let z_rel = z + 1.0;
                let run = 15.0 / 36.0;
                let step = ((63.0 - z_rel) / run).ceil().clamp(0.0, 36.0);
                let base_y = (5.4 / 36.0) * step;
                let x = lib_x + k * 10.57;
                banners.push(BannerSpot {
                    pole: vec3(x, base_y + 2.35, z),
                    arm_dir: pt(k, 0.0),
                    w: 0.92,
                    h: 1.85,
                    has_pole: false,
                    pole_top: base_y + 5.88,
                });
                halos.push(HaloSpot {
                    pos: vec3(x - k * 0.14, base_y + 5.1, z),
                    size: 1.65,
                    alpha: 0.38,
                    color: 0xffe4aa,
                });
            }
            // Boxue Promenade avenue posts (`x = ±11.2, z = -182, -152, -122, -92`).
            for z in [-182.0_f32, -152.0, -122.0, -92.0] {
                let x = k * 11.2;
                banners.push(BannerSpot {
                    pole: vec3(x, 2.75, z),
                    arm_dir: pt(k, 0.0),
                    w: 1.12,
                    h: 2.2,
                    has_pole: true,
                    pole_top: 5.55,
                });
                halos.push(HaloSpot {
                    pos: vec3(x, 5.65, z),
                    size: 1.85,
                    alpha: 0.40,
                    color: 0xffe2a0,
                });
            }
            // Boxue flag masts (`x = ±37.5, z = -157, -125, -93`).
            for z in boxue::MAST_Z {
                let x = k * boxue::MAST_X;
                for dir_x in [-1.0_f32, 1.0] {
                    banners.push(BannerSpot {
                        pole: vec3(x, 6.2, z),
                        arm_dir: pt(dir_x, 0.0),
                        w: 1.45,
                        h: 3.1,
                        has_pole: false,
                        pole_top: 15.45,
                    });
                }
                halos.push(HaloSpot {
                    pos: vec3(x, 15.27, z),
                    size: 2.75,
                    alpha: 0.46,
                    color: 0xffdf96,
                });
            }
            // Longyun Bridge approach lamps (`lake::CENTER + (±15.75, ±24.56)`).
            for j in [-1.0_f32, 1.0] {
                let p = lake::CENTER + pt(k * (lake::WIDTH + 0.55), j * 24.56);
                banners.push(BannerSpot {
                    pole: vec3(p.x, 3.25, p.y),
                    arm_dir: pt(k, 0.0),
                    w: 1.18,
                    h: 2.35,
                    has_pole: false,
                    pole_top: 7.4,
                });
                for arm in [-1.0_f32, 1.0] {
                    halos.push(HaloSpot {
                        pos: vec3(p.x + arm * 2.14, 8.18, p.y),
                        size: 2.25,
                        alpha: 0.44,
                        color: 0xffdfa2,
                    });
                }
            }
        }

        // 11. Six double-sided wooden student club bulletin boards.
        let boards = [
            (pt(-19.2, 74.5), 0.22),
            (pt(12.7, 74.5), -0.22),
            (pt(-22.0, -138.0), FRAC_PI_2 - 0.14),
            (pt(22.0, -138.0), -FRAC_PI_2 + 0.14),
            (pt(-386.5, 69.5), 0.25),
            (pt(95.5, -334.0), -0.35),
        ]
        .into_iter()
        .map(|(p, yaw)| BoardSpot {
            pos: xyz(p, ground(p)),
            yaw,
        })
        .collect();

        // 12. Four blue-roofed campus bicycle parking canopies on open outer aprons.
        let canopies = [
            (pt(-68.0, 98.5), 0.0, 8.0, 3.6),
            (pt(69.5, 98.5), 0.0, 8.0, 3.6),
            (pt(-108.0, 56.0), 0.0, 8.8, 3.8),
            (pt(116.0, 54.0), 0.0, 8.8, 3.8),
        ]
        .into_iter()
        .map(|(p, yaw, w, d)| CanopySpot {
            pos: xyz(p, ground(p)),
            yaw,
            w,
            d,
        })
        .collect();

        // 13. Slatted redwood park benches beside Boxue terraces and Longyun Lake walks.
        let benches = [
            (pt(-24.8, -162.0), FRAC_PI_2),
            (pt(-24.8, -140.0), FRAC_PI_2),
            (pt(-24.8, -108.0), FRAC_PI_2),
            (pt(24.8, -162.0), -FRAC_PI_2),
            (pt(24.8, -140.0), -FRAC_PI_2),
            (pt(24.8, -108.0), -FRAC_PI_2),
            (pt(-19.5, -194.0), FRAC_PI_2),
            (pt(19.5, -194.0), -FRAC_PI_2),
            (pt(-44.0, -372.0), -0.32),
            (pt(-36.0, -342.0), 0.18),
            (pt(46.0, -343.0), -0.15),
            (pt(72.0, -356.0), -0.52),
        ]
        .into_iter()
        .map(|(p, yaw)| BenchSpot {
            pos: xyz(p, ground(p)),
            yaw,
        })
        .collect();

        // 14. Six gliding white egrets over the 5 Longyun Lake coves.
        let egrets = (0..6)
            .map(|i| {
                let (side, j) = match i {
                    0 => (1.0, 0),
                    1 => (1.0, 2),
                    2 => (1.0, 5),
                    3 => (-1.0, 0),
                    4 => (-1.0, 2),
                    _ => (1.0, 0),
                };
                let (center, radii) = campus::pond(side, j);
                let center = if i == 5 {
                    lake::CENTER + pt(20.0, 4.0)
                } else {
                    center
                };
                EgretTrack {
                    center,
                    rx: (radii.x * 1.15).max(14.0),
                    rz: (radii.y * 1.25).max(10.0),
                    alt: 7.2 + (i % 3) as f32 * 2.4 + hash_unit(8100 + i as u32) * 1.4,
                    speed: 0.24 + (i % 3) as f32 * 0.05,
                    phase: i as f32 * 1.17,
                    size: 1.55 + (i % 2) as f32 * 0.25,
                }
            })
            .collect();

        // 15. Eighteen swimming golden koi fish near Arch Bridge & East Lookout.
        let mut koi = Vec::new();
        let koi_zones = [
            (pt(49.0, -390.5), 6.5, 3.6, 5),
            (pt(-53.0, -385.5), 6.2, 3.4, 5),
            (pt(113.0, -364.0), 6.4, 5.2, 8),
        ];
        for (zi, (center, ax, az, count)) in koi_zones.into_iter().enumerate() {
            for i in 0..count {
                let seed = 8500 + (zi * 31 + i * 11) as u32;
                let off = pt(
                    (hash_unit(seed) - 0.5) * 3.0,
                    (hash_unit(seed + 1) - 0.5) * 2.2,
                );
                let c = center + off;
                koi.push(KoiTrack {
                    center: c,
                    ax: ax * (0.55 + hash_unit(seed + 2) * 0.45),
                    az: az * (0.55 + hash_unit(seed + 3) * 0.45),
                    speed: 0.34 + hash_unit(seed + 4) * 0.22,
                    phase: hash_unit(seed + 5) * TAU,
                    len: 0.92 + hash_unit(seed + 6) * 0.46,
                    tint: match i % 3 {
                        0 => 0xffffff,
                        1 => 0xffe4b5,
                        _ => 0xffcfb0,
                    },
                });
            }
        }

        // 16. Twenty-four flapping swallowtail butterflies over campus flowerbeds.
        let bf_centers = [
            pt(-38.0, 70.0),
            pt(-48.0, 68.5),
            pt(32.0, 70.0),
            pt(46.0, 71.0),
            pt(-20.0, 64.5),
            pt(13.5, 64.5),
            pt(-15.5, 55.0),
            pt(9.5, 55.0),
            pt(-14.5, -195.0),
            pt(14.5, -195.0),
            pt(-34.0, -196.0),
            pt(34.0, -196.0),
            pt(-51.5, -140.0),
            pt(51.5, -140.0),
            pt(-20.0, -267.0),
            pt(20.0, -267.0),
            pt(-30.0, -250.0),
            pt(30.0, -250.0),
            pt(49.0, -390.5),
            pt(-53.0, -385.5),
            pt(113.0, -364.0),
            pt(104.0, -378.0),
            pt(-110.0, -353.0),
            pt(188.0, -331.0),
        ];
        let butterflies = bf_centers
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                let seed = 9100 + i as u32 * 19;
                let base_y = if lake::depth(p) > 0.01 {
                    WATER_Y + 0.9
                } else {
                    ground(p) + 0.95
                };
                ButterflyTrack {
                    center: xyz(p, base_y + hash_unit(seed) * 0.95),
                    radius: 2.1 + hash_unit(seed + 1) * 1.9,
                    speed: 0.45 + hash_unit(seed + 2) * 0.35,
                    flap_hz: 10.5 + hash_unit(seed + 3) * 4.5,
                    phase: hash_unit(seed + 4) * TAU,
                    span: 0.19 + hash_unit(seed + 5) * 0.08,
                    tint: match i % 3 {
                        0 => 0xffffff,
                        1 => 0xe6f8ff,
                        _ => 0xfff4de,
                    },
                }
            })
            .collect();

        // 17. Ten white campus doves circling above Houde Square, Boxue Plaza, and Longyun Lake.
        let doves = (0..10)
            .map(|i| {
                let (center, alt, rx, rz) = match i {
                    0..=2 => (pt(-3.25, 72.0), 15.5 + (i as f32) * 2.2, 22.0, 14.0),
                    3..=5 => (pt(0.0, -155.0), 18.0 + ((i - 3) as f32) * 2.5, 28.0, 18.0),
                    _ => (
                        lake::CENTER + pt(0.0, 8.0),
                        14.0 + ((i - 6) as f32) * 2.1,
                        32.0,
                        18.0,
                    ),
                };
                DoveTrack {
                    center,
                    rx: rx + (i % 3) as f32 * 4.5,
                    rz: rz + (i % 2) as f32 * 4.0,
                    alt,
                    speed: 0.28 + (i % 4) as f32 * 0.045,
                    phase: i as f32 * 0.71,
                    span: 0.62 + (i % 3) as f32 * 0.09,
                }
            })
            .collect();

        Self {
            flora,
            lotuses,
            reeds,
            willows,
            sculptures,
            banners,
            halos,
            boards,
            canopies,
            benches,
            egrets,
            koi,
            butterflies,
            doves,
        }
    }
}

fn build_sky_mesh(tex: Option<&Texture2D>) -> Mesh {
    let segs_u = 32usize;
    let segs_v = 16usize;
    let mut vertices = Vec::with_capacity((segs_u + 1) * (segs_v + 1));
    let mut indices = Vec::with_capacity(segs_u * segs_v * 6);
    for j in 0..=segs_v {
        let phi = (j as f32 / segs_v as f32 - 0.5) * PI;
        let (sp, cp) = phi.sin_cos();
        for i in 0..=segs_u {
            let theta = i as f32 / segs_u as f32 * TAU;
            let (st, ct) = theta.sin_cos();
            let p = vec3(cp * ct, sp, cp * st);
            vertices.push(Vertex::new2(
                p,
                vec2(i as f32 / segs_u as f32, 1.0 - j as f32 / segs_v as f32),
                WHITE,
            ));
        }
    }
    let stride = (segs_u + 1) as u16;
    for j in 0..segs_v {
        for i in 0..segs_u {
            let i0 = j as u16 * stride + i as u16;
            let i1 = i0 + 1;
            let i2 = i0 + stride + 1;
            let i3 = i0 + stride;
            indices.extend([i0, i1, i2, i0, i2, i3]);
        }
    }
    Mesh {
        vertices,
        indices,
        texture: tex.cloned(),
    }
}

fn build_glow_texture() -> Texture2D {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / (size as f32 * 0.5) - 1.0;
            let v = (y as f32 + 0.5) / (size as f32 * 0.5) - 1.0;
            let r = (u * u + v * v).sqrt();
            let alpha = (1.0 - r).max(0.0).powf(2.2);
            let idx = (y * size + x) * 4;
            rgba[idx] = 255;
            rgba[idx + 1] = 255;
            rgba[idx + 2] = 255;
            rgba[idx + 3] = (alpha * 255.0).round() as u8;
        }
    }
    let tex = Texture2D::from_rgba8(size as u16, size as u16, &rgba);
    tex.set_filter(FilterMode::Linear);
    tex
}

pub(crate) struct SceneryAssets {
    flora_garden: Texture2D,
    flora_lake: Texture2D,
    props: Texture2D,
    wildlife: Texture2D,
    white: Texture2D,
    glow: Texture2D,
    sky_mat: Material,
    cutout_mat: Material,
    blend_mat: Material,
    sky_mesh: Mesh,
    data: SceneryData,
    scratch: RefCell<SceneryScratch>,
}

impl SceneryAssets {
    pub(crate) fn new() -> Self {
        let load = |bytes: &[u8]| {
            let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            tex.set_filter(FilterMode::Linear);
            tex
        };
        let sky = load(include_bytes!("../assets/sky_panorama.png"));
        let flora_garden = load(include_bytes!("../assets/flora_garden.png"));
        let flora_lake = load(include_bytes!("../assets/flora_lake.png"));
        let props = load(include_bytes!("../assets/campus_props_atlas.png"));
        let wildlife = load(include_bytes!("../assets/wildlife_atlas.png"));

        let white = Texture2D::from_rgba8(2, 2, &[255; 16]);
        white.set_filter(FilterMode::Linear);
        let glow = build_glow_texture();

        let sky_mat = load_material(
            ShaderSource::Glsl {
                vertex: SKY_VERT,
                fragment: SKY_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    cull_face: CullFace::Nothing,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Mood", UniformType::Float1),
                    UniformDesc::new("Thermal", UniformType::Float1),
                    UniformDesc::new("CamPos", UniformType::Float3),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let cutout_mat = load_material(
            ShaderSource::Glsl {
                vertex: SCENERY_VERT,
                fragment: CUTOUT_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    cull_face: CullFace::Nothing,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Mood", UniformType::Float1),
                    UniformDesc::new("View", UniformType::Float4),
                    UniformDesc::new("Thermal", UniformType::Float1),
                    UniformDesc::new("Heat", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let blend_mat = load_material(
            ShaderSource::Glsl {
                vertex: SCENERY_VERT,
                fragment: BLEND_FRAG,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    cull_face: CullFace::Nothing,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Mood", UniformType::Float1),
                    UniformDesc::new("View", UniformType::Float4),
                    UniformDesc::new("Thermal", UniformType::Float1),
                    UniformDesc::new("Heat", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        let sky_mesh = build_sky_mesh(Some(&sky));
        let data = SceneryData::bake();

        Self {
            flora_garden,
            flora_lake,
            props,
            wildlife,
            white,
            glow,
            sky_mat,
            cutout_mat,
            blend_mat,
            sky_mesh,
            data,
            scratch: RefCell::new(SceneryScratch {
                vertices: Vec::with_capacity(MAX_VERTS),
                indices: Vec::with_capacity(MAX_INDICES),
            }),
        }
    }

    pub(crate) fn draw_sky(&self, cam: &Camera3D, time: f32, atmosphere: u8, thermal: f32) {
        gl_use_material(&self.sky_mat);
        self.sky_mat.set_uniform("Time", time);
        self.sky_mat.set_uniform("Mood", atmosphere as f32);
        self.sky_mat.set_uniform("Thermal", thermal);
        self.sky_mat.set_uniform("CamPos", cam.position);
        draw_mesh(&self.sky_mesh);
        gl_use_default_material();
    }

    pub(crate) fn draw_campus(
        &self,
        cam: &Camera3D,
        time: f32,
        atmosphere: u8,
        lite: bool,
        calm: bool,
        thermal: f32,
    ) {
        let view = cam.position.extend(time);
        let mood = atmosphere as f32;
        let cull = if lite { CULL_LITE } else { CULL_NORMAL };
        let cull_sq = cull * cull;
        let cam_pos = cam.position;
        let cam_fwd = (cam.target - cam.position).normalize_or_zero();
        let cam_right = cam_fwd.cross(cam.up).try_normalize().unwrap_or(Vec3::X);
        let cam_up = cam_right.cross(cam_fwd).normalize_or_zero();
        let planes = frustum_planes(cam);
        let mut scratch = self.scratch.borrow_mut();

        // Pass 1: Cutout flora, props, sculptures, wildlife, and solid 3D furniture.
        gl_use_material(&self.cutout_mat);
        self.cutout_mat.set_uniform("Time", time);
        self.cutout_mat.set_uniform("Mood", mood);
        self.cutout_mat.set_uniform("View", view);
        self.cutout_mat.set_uniform("Thermal", thermal);
        self.cutout_mat.set_uniform("Heat", 0.0_f32);

        let mut solid_b = SceneryBatch::new(Some(&self.white), &mut scratch);
        emit_solids(&self.data, cam_pos, &planes, cull_sq, &mut solid_b);
        solid_b.flush();

        let mut garden_b = SceneryBatch::new(Some(&self.flora_garden), &mut scratch);
        emit_garden(&self.data, cam_pos, &planes, cull_sq, &mut garden_b);
        garden_b.flush();

        let mut lake_b = SceneryBatch::new(Some(&self.flora_lake), &mut scratch);
        emit_lake_flora(&self.data, cam_pos, &planes, cull_sq, &mut lake_b);
        lake_b.flush();

        let mut prop_b = SceneryBatch::new(Some(&self.props), &mut scratch);
        emit_props(&self.data, cam_pos, &planes, cull_sq, &mut prop_b);
        prop_b.flush();

        // Living birds and butterflies read warm in IR thermal scope.
        self.cutout_mat.set_uniform("Heat", 0.72_f32);
        let mut wild_b = SceneryBatch::new(Some(&self.wildlife), &mut scratch);
        emit_cutout_wildlife(
            &self.data,
            cam_pos,
            &planes,
            cam_right,
            cam_up,
            time,
            calm,
            cull_sq,
            &mut wild_b,
        );
        wild_b.flush();

        // Pass 2: Soft alpha-blended koi, sculpture shimmers, sakura petals, and lantern halos
        // (halos emit last so depth-writing blend quads never occlude petals behind them).
        gl_use_material(&self.blend_mat);
        self.blend_mat.set_uniform("Time", time);
        self.blend_mat.set_uniform("Mood", mood);
        self.blend_mat.set_uniform("View", view);
        self.blend_mat.set_uniform("Thermal", thermal);
        self.blend_mat.set_uniform("Heat", 0.56_f32);

        let mut koi_b = SceneryBatch::new(Some(&self.wildlife), &mut scratch);
        emit_koi(
            &self.data, cam_pos, &planes, time, calm, cull_sq, &mut koi_b,
        );
        koi_b.flush();

        self.blend_mat.set_uniform("Heat", 0.0_f32);
        let mut shimmer_b = SceneryBatch::new(Some(&self.props), &mut scratch);
        emit_sculpture_shimmer(&self.data, cam_pos, &planes, time, cull_sq, &mut shimmer_b);
        shimmer_b.flush();

        let mut petal_b = SceneryBatch::new(Some(&self.flora_lake), &mut scratch);
        emit_petals(
            cam_pos,
            &planes,
            cam_right,
            cam_up,
            time,
            lite,
            calm,
            &mut petal_b,
        );
        petal_b.flush();

        self.blend_mat.set_uniform("Heat", 0.85_f32);
        let mut halo_b = SceneryBatch::new(Some(&self.glow), &mut scratch);
        emit_halos(
            &self.data,
            cam_pos,
            &planes,
            cam_right,
            cam_up,
            atmosphere,
            cull_sq,
            &mut halo_b,
        );
        halo_b.flush();

        gl_use_default_material();
    }
}

/// Extract 6 unit-normal frustum planes from the active camera matrix.
pub(crate) fn frustum_planes(cam: &Camera3D) -> [Vec4; 6] {
    use macroquad::camera::Camera;
    let m = cam.matrix().transpose();
    let raw = [
        m.w_axis + m.x_axis,
        m.w_axis - m.x_axis,
        m.w_axis + m.y_axis,
        m.w_axis - m.y_axis,
        m.w_axis + m.z_axis,
        m.w_axis - m.z_axis,
    ];
    raw.map(|pl| {
        let len = pl.truncate().length();
        if len > 1e-6 { pl / len } else { pl }
    })
}

#[inline]
fn in_view(cam_pos: Vec3, planes: &[Vec4; 6], p: Vec3, radius: f32, cull_sq: f32) -> bool {
    let dx = p.x - cam_pos.x;
    let dz = p.z - cam_pos.z;
    if dx * dx + dz * dz > cull_sq {
        return false;
    }
    planes.iter().all(|pl| pl.dot(p.extend(1.0)) >= -radius)
}

fn emit_solids(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    // Tiered stone monument plinths beneath hero sculptures.
    for sc in &data.sculptures {
        if !in_view(cam_pos, planes, sc.pos, 3.6 * sc.scale, cull_sq) {
            continue;
        }
        let s = sc.scale;
        b.box_solid(
            sc.pos + Vec3::Y * (0.18 * s),
            vec3(2.85 * s, 0.36 * s, 2.85 * s),
            sc.yaw,
            0x9f998e,
        );
        b.box_solid(
            sc.pos + Vec3::Y * (0.56 * s),
            vec3(2.25 * s, 0.40 * s, 2.25 * s),
            sc.yaw,
            0xd8d1c2,
        );
        b.box_solid(
            sc.pos + Vec3::Y * (0.83 * s),
            vec3(1.92 * s, 0.14 * s, 1.92 * s),
            sc.yaw,
            0xb89652,
        );
    }
    // Slender lamp posts for Boxue Promenade banner posts (no mesh exists at x = ±11.2).
    for bn in &data.banners {
        if bn.has_pole
            && in_view(
                cam_pos,
                planes,
                bn.pole,
                bn.pole_top.max(bn.h) + 0.8,
                cull_sq,
            )
        {
            let base = vec3(bn.pole.x, ground(bn.pole.xz()), bn.pole.z);
            b.post_solid(base, bn.pole_top, 0.085, 0x455056);
            b.box_solid(base + Vec3::Y * 0.22, vec3(0.32, 0.44, 0.32), 0.0, 0x77736a);
            b.box_solid(
                base + Vec3::Y * bn.pole_top,
                vec3(0.30, 0.22, 0.30),
                0.0,
                0xfff0be,
            );
        }
    }
    // Thin solid wooden cores inside double-sided club bulletin boards.
    for bd in &data.boards {
        if !in_view(cam_pos, planes, bd.pos + Vec3::Y * 1.4, 2.5, cull_sq) {
            continue;
        }
        b.box_solid(
            bd.pos + Vec3::Y * 1.48,
            vec3(2.15, 1.52, 0.09),
            bd.yaw,
            0x7d583c,
        );
    }
    // 4 iconic blue-roofed campus bicycle parking canopies.
    for c in &data.canopies {
        if !in_view(
            cam_pos,
            planes,
            c.pos + Vec3::Y * 1.5,
            c.w.max(c.d) * 0.72 + 1.5,
            cull_sq,
        ) {
            continue;
        }
        let rot = Quat::from_rotation_y(-c.yaw);
        b.box_solid(
            c.pos + Vec3::Y * 0.04,
            vec3(c.w + 0.5, 0.08, c.d + 0.5),
            c.yaw,
            0xc6c3b8,
        );
        let cols_x = [-0.44, 0.0, 0.44];
        for fx in cols_x {
            for fz in [-0.39_f32, 0.39] {
                let off = rot * vec3(fx * c.w, 0.0, fz * c.d);
                b.post_solid(c.pos + off, 2.55, 0.075, 0xe2e8ee);
            }
        }
        // Horizontal truss rails and pitched sky-blue polycarbonate roof panels.
        for fz in [-0.39_f32, 0.39] {
            let off = rot * vec3(0.0, 2.48, fz * c.d);
            b.box_solid(c.pos + off, vec3(c.w * 0.94, 0.12, 0.12), c.yaw, 0xd4dde5);
        }
        for side in [-1.0_f32, 1.0] {
            let pitch = side * 0.22;
            let local_c = vec3(0.0, 2.74, side * c.d * 0.26);
            let wc = c.pos + rot * local_c;
            let q = rot * Quat::from_rotation_x(pitch);
            let hx = q * (Vec3::X * c.w * 0.52);
            let hz = q * (Vec3::Z * c.d * 0.30);
            let hy = q * (Vec3::Y * 0.045);
            let n_up = (q * Vec3::Y).normalize();
            b.quad(
                [
                    wc - hx - hz + hy,
                    wc + hx - hz + hy,
                    wc + hx + hz + hy,
                    wc - hx + hz + hy,
                ],
                [WHITE_UV; 4],
                shade_hex(0x2f7dc4, 1.0),
                n_up,
                0.0,
            );
            b.quad(
                [
                    wc - hx + hz - hy,
                    wc + hx + hz - hy,
                    wc + hx - hz - hy,
                    wc - hx - hz - hy,
                ],
                [WHITE_UV; 4],
                shade_hex(0x21588d, 0.86),
                -n_up,
                0.0,
            );
        }
        b.box_solid(
            c.pos + Vec3::Y * 2.99,
            vec3(c.w * 1.04, 0.10, 0.18),
            c.yaw,
            0xe8eff4,
        );
        // Simple ground bike-rack rail bar.
        let rack_off = rot * vec3(0.0, 0.36, -c.d * 0.18);
        b.box_solid(
            c.pos + rack_off,
            vec3(c.w * 0.80, 0.06, 0.06),
            c.yaw,
            0x9aa6b0,
        );
    }
    // Slatted redwood park benches.
    for bn in &data.benches {
        if !in_view(cam_pos, planes, bn.pos + Vec3::Y * 0.45, 1.7, cull_sq) {
            continue;
        }
        let rot = Quat::from_rotation_y(-bn.yaw);
        for sx in [-0.78_f32, 0.78] {
            let leg = bn.pos + rot * vec3(sx, 0.22, 0.0);
            b.box_solid(leg, vec3(0.12, 0.44, 0.52), bn.yaw, 0x454b49);
            let back_post = bn.pos + rot * vec3(sx, 0.64, -0.22);
            b.box_solid(back_post, vec3(0.07, 0.56, 0.07), bn.yaw, 0x454b49);
        }
        for j in -1..=1 {
            let slat = bn.pos + rot * vec3(0.0, 0.47, j as f32 * 0.16);
            b.box_solid(slat, vec3(2.15, 0.055, 0.125), bn.yaw, 0x9c5a37);
        }
        for j in 0..2 {
            let back = bn.pos + rot * vec3(0.0, 0.67 + j as f32 * 0.17, -0.20);
            b.box_solid(back, vec3(2.15, 0.125, 0.052), bn.yaw, 0xad6942);
        }
    }
}

fn emit_garden(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    for f in &data.flora {
        if !in_view(
            cam_pos,
            planes,
            f.pos + Vec3::Y * (f.h * 0.45),
            f.w.max(f.h) + 0.5,
            cull_sq,
        ) {
            continue;
        }
        b.crossed_flora(
            f.pos,
            vec2(f.w, f.h),
            f.yaw,
            f.kind.uv(),
            Color::from_hex(f.tint),
            0.065,
        );
    }
}

fn emit_lake_flora(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    // Floating pink lotus & lily pads.
    let [lu0, lv0, lu1, lv1] = UV_LOTUS;
    for l in &data.lotuses {
        let p3 = vec3(l.pos.x, WATER_Y + 0.032, l.pos.y);
        if !in_view(cam_pos, planes, p3, l.radius * 1.45, cull_sq) {
            continue;
        }
        let r = l.radius;
        let rx = vec3(l.yaw.cos(), 0.0, l.yaw.sin()) * r;
        let rz = vec3(-l.yaw.sin(), 0.0, l.yaw.cos()) * r;
        b.quad(
            [p3 - rx - rz, p3 + rx - rz, p3 + rx + rz, p3 - rx + rz],
            [
                vec2(lu0, lv0),
                vec2(lu1, lv0),
                vec2(lu1, lv1),
                vec2(lu0, lv1),
            ],
            WHITE,
            Vec3::Y,
            0.035,
        );
        if l.has_bloom {
            let right = vec3(l.yaw.cos(), 0.0, l.yaw.sin());
            b.upright_card(
                vec3(l.pos.x, WATER_Y + 0.015, l.pos.y),
                right,
                r * 1.15,
                r * 0.62,
                UV_LOTUS,
                WHITE,
                Vec3::Y,
                0.055,
                0.01,
            );
        }
    }
    // Wind-swaying shoreline reeds / cattails.
    for rd in &data.reeds {
        let p3 = vec3(rd.pos.x, WATER_Y - 0.045, rd.pos.y);
        if !in_view(
            cam_pos,
            planes,
            p3 + Vec3::Y * (rd.h * 0.5),
            rd.w.max(rd.h) + 0.5,
            cull_sq,
        ) {
            continue;
        }
        for offset in [0.0_f32, 1.42] {
            let a = rd.yaw + offset;
            let right = vec3(a.cos(), 0.0, a.sin());
            let side = vec3(-a.sin(), 0.0, a.cos());
            let n = (side * 0.35 + Vec3::Y * 0.94).normalize();
            b.upright_card(p3, right, rd.w, rd.h, UV_REED, WHITE, n, 0.14, 0.0);
        }
    }
    // Hanging weeping willow curtains anchored at upper boughs (stem top stays fixed, tips sway).
    let [wu0, wv0, wu1, wv1] = UV_WILLOW;
    for w in &data.willows {
        if !in_view(
            cam_pos,
            planes,
            w.anchor - Vec3::Y * (w.drop * 0.5),
            w.w.max(w.drop) + 0.7,
            cull_sq,
        ) {
            continue;
        }
        for offset in [0.0_f32, 1.25] {
            let a = w.yaw + offset;
            let right = vec3(a.cos(), 0.0, a.sin()) * (w.w * 0.5);
            let side = vec3(-a.sin(), 0.0, a.cos());
            let n_v = (side * 0.32 + Vec3::Y * 0.95).normalize();
            let top = w.anchor;
            let bot = w.anchor - Vec3::Y * w.drop;
            let p = [bot - right, bot + right, top + right, top - right];
            let uv = [
                vec2(wu0, wv1),
                vec2(wu1, wv1),
                vec2(wu1, wv0),
                vec2(wu0, wv0),
            ];
            let n = [
                n_v.extend(0.20),
                n_v.extend(0.20),
                n_v.extend(0.0),
                n_v.extend(0.0),
            ];
            b.quad_sway(p, uv, WHITE, n);
        }
    }
}

fn emit_props(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    // Hero monument parallax cutout cards.
    for sc in &data.sculptures {
        if !in_view(
            cam_pos,
            planes,
            sc.pos + Vec3::Y * (2.5 * sc.scale),
            4.2 * sc.scale,
            cull_sq,
        ) {
            continue;
        }
        let s = sc.scale;
        let uv = if sc.whale { UV_WHALE } else { UV_SUNBOOK };
        let base = sc.pos + Vec3::Y * (0.86 * s);
        let rot = Quat::from_rotation_y(-sc.yaw);
        let right = rot * Vec3::X;
        let fwd = rot * Vec3::Z;
        let w = 3.25 * s;
        let h = 3.85 * s;
        b.upright_card(
            base + fwd * (0.14 * s),
            right,
            w,
            h,
            uv,
            WHITE,
            fwd,
            0.0,
            0.0,
        );
        b.upright_card(
            base - fwd * (0.14 * s),
            right,
            w * 0.98,
            h * 0.98,
            uv,
            shade_hex(0xf2f4f8, 0.96),
            -fwd,
            0.0,
            0.0,
        );
        b.upright_card(
            base,
            fwd,
            w * 0.72,
            h * 0.94,
            uv,
            shade_hex(0xeef5fb, 0.94),
            right,
            0.0,
            0.0,
        );
    }
    // WHUT blue-gold vertical banners (iron bracket on left edge pinned onto the lamppost).
    let [bu0, bv0, bu1, bv1] = UV_BANNER;
    for bn in &data.banners {
        if !in_view(
            cam_pos,
            planes,
            bn.pole + Vec3::Y * (bn.h * 0.5),
            bn.w.max(bn.h) + 0.8,
            cull_sq,
        ) {
            continue;
        }
        let arm = vec3(bn.arm_dir.x, 0.0, bn.arm_dir.y).normalize_or_zero();
        let face_n = vec3(-arm.z, 0.0, arm.x).normalize_or_zero();
        // Offset inward slightly so the bracket drawn at u~0.14 clamps straight onto the pole.
        let p_in = bn.pole - arm * (bn.w * 0.24);
        let p_out = p_in + arm * bn.w;
        let bot_in = p_in;
        let bot_out = p_out;
        let top_in = p_in + Vec3::Y * bn.h;
        let top_out = p_out + Vec3::Y * bn.h;
        let n = [
            face_n.extend(0.11),
            face_n.extend(0.11),
            face_n.extend(0.0),
            face_n.extend(0.0),
        ];
        b.quad_sway(
            [bot_in, bot_out, top_out, top_in],
            [
                vec2(bu0, bv1),
                vec2(bu1, bv1),
                vec2(bu1, bv0),
                vec2(bu0, bv0),
            ],
            WHITE,
            n,
        );
    }
    // Double-sided wooden student club bulletin boards.
    for bd in &data.boards {
        if !in_view(cam_pos, planes, bd.pos + Vec3::Y * 1.4, 2.5, cull_sq) {
            continue;
        }
        let rot = Quat::from_rotation_y(-bd.yaw);
        let right = rot * Vec3::X;
        let fwd = rot * Vec3::Z;
        let base = bd.pos - Vec3::Y * 0.08;
        b.upright_card(
            base + fwd * 0.055,
            right,
            2.75,
            2.75,
            UV_BOARD,
            WHITE,
            fwd,
            0.0,
            0.0,
        );
        b.upright_card(
            base - fwd * 0.055,
            -right,
            2.75,
            2.75,
            UV_BOARD,
            shade_hex(0xf6f3ee, 0.96),
            -fwd,
            0.0,
            0.0,
        );
    }
}

fn emit_sculpture_shimmer(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    time: f32,
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    for (i, sc) in data.sculptures.iter().enumerate() {
        if !in_view(
            cam_pos,
            planes,
            sc.pos + Vec3::Y * (2.5 * sc.scale),
            4.4 * sc.scale,
            cull_sq,
        ) {
            continue;
        }
        let s = sc.scale;
        let pulse = 0.20 + 0.09 * (time * 1.9 + i as f32 * 1.7).sin();
        let tint = if sc.whale {
            rgba_hex(0x9ceeff, pulse)
        } else {
            rgba_hex(0xffe69c, pulse)
        };
        let uv = if sc.whale { UV_WHALE } else { UV_SUNBOOK };
        let rot = Quat::from_rotation_y(-sc.yaw);
        let right = rot * Vec3::X;
        let fwd = rot * Vec3::Z;
        let base = sc.pos + Vec3::Y * (0.82 * s);
        b.upright_card(
            base + fwd * (0.28 * s),
            right,
            3.55 * s,
            4.18 * s,
            uv,
            tint,
            fwd,
            0.04,
            0.0,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_cutout_wildlife(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cam_right: Vec3,
    cam_up: Vec3,
    time: f32,
    calm: bool,
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    let pace = if calm { 0.35 } else { 1.0 };
    let t = time * pace;

    // 1. Gliding white egrets facing +u.
    let [eu0, ev0, eu1, ev1] = UV_EGRET;
    for eg in &data.egrets {
        let ang = t * eg.speed + eg.phase;
        let pos = vec3(
            eg.center.x + ang.cos() * eg.rx,
            eg.alt + (ang * 2.0 + eg.phase).sin() * 0.9,
            eg.center.y + ang.sin() * eg.rz,
        );
        if !in_view(cam_pos, planes, pos, eg.size * 1.5, cull_sq) {
            continue;
        }
        let vel = vec3(-ang.sin() * eg.rx, 0.0, ang.cos() * eg.rz).normalize_or_zero();
        let right = vel.cross(Vec3::Y).try_normalize().unwrap_or(cam_right);
        let bank = (ang * 1.5).sin() * 0.16;
        let up = (Vec3::Y * bank.cos() + right * bank.sin()).normalize();
        let hl = vel * (eg.size * 0.95);
        let hu = up * (eg.size * 0.62);
        // Side-on flight silhouette with beak facing +u (`vel`).
        b.quad(
            [pos - hl - hu, pos + hl - hu, pos + hl + hu, pos - hl + hu],
            [
                vec2(eu0, ev1),
                vec2(eu1, ev1),
                vec2(eu1, ev0),
                vec2(eu0, ev0),
            ],
            WHITE,
            Vec3::Y,
            0.0,
        );
        // Gently tilted secondary card so aerial/bird-view angles also catch the egret silhouette.
        let hu2 = (right * 0.85 + up * 0.45).normalize() * (eg.size * 0.56);
        b.quad(
            [
                pos - hl - hu2,
                pos + hl - hu2,
                pos + hl + hu2,
                pos - hl + hu2,
            ],
            [
                vec2(eu0, ev1),
                vec2(eu1, ev1),
                vec2(eu1, ev0),
                vec2(eu0, ev0),
            ],
            WHITE,
            Vec3::Y,
            0.0,
        );
    }

    // 2. Flapping swallowtail butterflies (BOTH wings sample BL u in [0.245, 0.485], v in [0.52, 0.96]).
    let [bu0, bv0, bu1, bv1] = UV_BUTTERFLY_WING;
    for bf in &data.butterflies {
        let a = t * bf.speed + bf.phase;
        let pos = vec3(
            bf.center.x + a.sin() * bf.radius,
            bf.center.y + (a * 2.3 + bf.phase).sin() * 0.42,
            bf.center.z + (a * 2.0).sin() * bf.radius * 0.58,
        );
        if !in_view(cam_pos, planes, pos, bf.span * 2.0 + 0.3, cull_sq) {
            continue;
        }
        let fwd = vec3(a.cos() * bf.radius, 0.0, (a * 2.0).cos() * bf.radius * 1.16)
            .try_normalize()
            .unwrap_or(Vec3::Z);
        let right = fwd.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let up = right.cross(fwd).try_normalize().unwrap_or(Vec3::Y);
        let flap =
            (time * (if calm { 4.2 } else { bf.flap_hz }) + bf.phase * 3.0).sin() * 1.02 + 0.14;
        let (sf, cf) = flap.sin_cos();
        let half_len = bf.span * 0.95;
        let spine_f = pos + fwd * half_len;
        let spine_b = pos - fwd * half_len;
        let col = Color::from_hex(bf.tint);
        let r_ext = (right * cf + up * sf) * bf.span;
        let l_ext = (-right * cf + up * sf) * bf.span;
        // Right wing: spine pinned to u = 0.245, wingtip out to u = 0.485.
        b.quad(
            [spine_b, spine_b + r_ext, spine_f + r_ext, spine_f],
            [
                vec2(bu0, bv1),
                vec2(bu1, bv1),
                vec2(bu1, bv0),
                vec2(bu0, bv0),
            ],
            col,
            up,
            0.0,
        );
        // Left wing: mirrored outward from the exact same BL right-wing UV slice.
        b.quad(
            [spine_b, spine_b + l_ext, spine_f + l_ext, spine_f],
            [
                vec2(bu0, bv1),
                vec2(bu1, bv1),
                vec2(bu1, bv0),
                vec2(bu0, bv0),
            ],
            col,
            up,
            0.0,
        );
    }

    // 3. White campus doves soaring overhead (top-down split wings flapping gently).
    let [lu0, lv0, lu1, lv1] = UV_DOVE_L;
    let [ru0, rv0, ru1, rv1] = UV_DOVE_R;
    for dv in &data.doves {
        let a = t * dv.speed + dv.phase;
        let pos = vec3(
            dv.center.x + a.cos() * dv.rx,
            dv.alt + (a * 1.7 + dv.phase).sin() * 1.2,
            dv.center.y + a.sin() * dv.rz,
        );
        if !in_view(cam_pos, planes, pos, dv.span * 1.6, cull_sq) {
            continue;
        }
        let fwd = vec3(-a.sin() * dv.rx, 0.0, a.cos() * dv.rz)
            .try_normalize()
            .unwrap_or(Vec3::Z);
        let right = fwd.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let up = cam_up * 0.0 + Vec3::Y;
        let glide = ((t * 0.9 + dv.phase).sin() > -0.25) as i32 as f32;
        let flap = (t * 6.4 + dv.phase * 2.1).sin() * (0.14 + 0.34 * glide) + 0.12;
        let (sf, cf) = flap.sin_cos();
        let hl = dv.span * 0.78;
        let spine_f = pos + fwd * hl;
        let spine_b = pos - fwd * hl;
        let l_ext = (-right * cf + up * sf) * dv.span;
        let r_ext = (right * cf + up * sf) * dv.span;
        // Left half (`u ∈ [0.504, 0.750]`): outer tip is u0, center spine is u1.
        b.quad(
            [spine_b + l_ext, spine_b, spine_f, spine_f + l_ext],
            [
                vec2(lu0, lv1),
                vec2(lu1, lv1),
                vec2(lu1, lv0),
                vec2(lu0, lv0),
            ],
            WHITE,
            Vec3::Y,
            0.0,
        );
        // Right half (`u ∈ [0.750, 0.996]`): center spine is u0, outer tip is u1.
        b.quad(
            [spine_b, spine_b + r_ext, spine_f + r_ext, spine_f],
            [
                vec2(ru0, rv1),
                vec2(ru1, rv1),
                vec2(ru1, rv0),
                vec2(ru0, rv0),
            ],
            WHITE,
            Vec3::Y,
            0.0,
        );
    }
}

fn emit_koi(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    time: f32,
    calm: bool,
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    let t = time * if calm { 0.4 } else { 1.0 };
    let [u0, v0, u1, v1] = UV_KOI;
    for k in &data.koi {
        let a = t * k.speed + k.phase;
        // Sinusoidal figure-8 path within deep pond pocket.
        let p2 = k.center + pt(a.sin() * k.ax, (a * 2.0).sin() * k.az * 0.55);
        let pos = vec3(p2.x, WATER_Y + 0.022, p2.y);
        if !in_view(cam_pos, planes, pos, k.len + 0.5, cull_sq) {
            continue;
        }
        let vel = pt(a.cos() * k.ax, (a * 2.0).cos() * k.az * 1.1)
            .try_normalize()
            .unwrap_or(Vec2::X);
        let fwd = vec3(vel.x, 0.0, vel.y);
        let right = vec3(-vel.y, 0.0, vel.x);
        let hw = k.len * 0.36;
        let col = rgba_hex(k.tint, 0.86);

        // Split into 2 segments so the tail gently undulates as the koi swims.
        let vm = (v0 + v1) * 0.5;
        let wag_m = (time * 6.8 + k.phase).sin() * k.len * 0.055;
        let wag_t = (time * 6.8 + k.phase - 1.5).sin() * k.len * 0.125;
        let head = pos + fwd * (k.len * 0.5);
        let mid = pos + right * wag_m;
        let tail = pos - fwd * (k.len * 0.5) + right * wag_t;

        b.quad(
            [
                mid - right * hw,
                mid + right * hw,
                head + right * hw,
                head - right * hw,
            ],
            [vec2(u0, vm), vec2(u1, vm), vec2(u1, v0), vec2(u0, v0)],
            col,
            Vec3::Y,
            0.0,
        );
        b.quad(
            [
                tail - right * hw,
                tail + right * hw,
                mid + right * hw,
                mid - right * hw,
            ],
            [vec2(u0, v1), vec2(u1, v1), vec2(u1, vm), vec2(u0, vm)],
            col,
            Vec3::Y,
            0.0,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_halos(
    data: &SceneryData,
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cam_right: Vec3,
    cam_up: Vec3,
    atmosphere: u8,
    cull_sq: f32,
    b: &mut SceneryBatch,
) {
    let mood_scale = match atmosphere {
        0 => 1.15,
        1 => 0.45,
        _ => 0.80,
    };
    for h in &data.halos {
        if !in_view(cam_pos, planes, h.pos, h.size, cull_sq) {
            continue;
        }
        b.billboard(
            h.pos,
            cam_right,
            cam_up,
            Vec2::splat(h.size),
            0.0,
            FULL_UV,
            rgba_hex(h.color, h.alpha * mood_scale),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_petals(
    cam_pos: Vec3,
    planes: &[Vec4; 6],
    cam_right: Vec3,
    cam_up: Vec3,
    time: f32,
    lite: bool,
    calm: bool,
    b: &mut SceneryBatch,
) {
    let count = if calm {
        0
    } else if lite {
        18
    } else {
        48
    };
    if count == 0 {
        return;
    }
    let span = 76.0_f32;
    let half = span * 0.5;
    let height_span = 18.0_f32;
    for i in 0..count {
        let seed = 10_000 + i as u32 * 43;
        let ox = hash_unit(seed) * span
            + time * (0.85 + hash_unit(seed + 1) * 0.65)
            + (time * 0.7 + i as f32).sin() * 1.6;
        let oy = hash_unit(seed + 2) * height_span - time * (0.62 + hash_unit(seed + 3) * 0.35);
        let oz = hash_unit(seed + 4) * span
            + time * (0.45 + hash_unit(seed + 5) * 0.45)
            + (time * 0.55 + i as f32 * 1.3).cos() * 1.4;
        let wx = cam_pos.x + (ox - cam_pos.x + half).rem_euclid(span) - half;
        let wz = cam_pos.z + (oz - cam_pos.z + half).rem_euclid(span) - half;
        let min_y = ground(pt(wx, wz)).max(WATER_Y) + 0.6;
        let wy = min_y + (oy - min_y).rem_euclid(height_span);
        let sz = 0.46 + hash_unit(seed + 6) * 0.48;
        let p = vec3(wx, wy, wz);
        if !planes.iter().all(|pl| pl.dot(p.extend(1.0)) >= -(sz + 0.5)) {
            continue;
        }
        let spin = time * (0.6 + hash_unit(seed + 7) * 0.9) + i as f32 * 2.1;
        let alpha = 0.48 + hash_unit(seed + 8) * 0.34;
        let col = Color::new(1.0, 0.96, 0.98, alpha);
        b.billboard(p, cam_right, cam_up, Vec2::splat(sz), spin, UV_PETAL, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_vec3_finite(v: Vec3, label: &str) {
        assert!(
            v.x.is_finite() && v.y.is_finite() && v.z.is_finite(),
            "{label} non-finite: {v:?}"
        );
    }

    fn assert_batch_valid(b: &SceneryBatch, label: &str) {
        assert!(
            b.stats.peak_verts <= MAX_VERTS,
            "{label} peak_verts {} > {MAX_VERTS}",
            b.stats.peak_verts
        );
        assert!(
            b.stats.peak_indices <= MAX_INDICES,
            "{label} peak_indices {} > {MAX_INDICES}",
            b.stats.peak_indices
        );
        assert!(b.stats.total_indices > 0, "{label} emitted zero indices");
        for v in b.vertices.iter() {
            assert_vec3_finite(v.position, label);
            assert!(
                v.uv.x.is_finite() && v.uv.y.is_finite(),
                "{label} bad uv {:?}",
                v.uv
            );
            assert!(
                v.normal.x.is_finite()
                    && v.normal.y.is_finite()
                    && v.normal.z.is_finite()
                    && v.normal.w.is_finite(),
                "{label} bad normal {:?}",
                v.normal
            );
        }
    }

    #[test]
    fn static_placements_are_finite_clear_and_dry() {
        let data = SceneryData::bake();
        let scene = campus::world();

        assert!(!data.flora.is_empty());
        assert!(!data.lotuses.is_empty());
        assert!(!data.reeds.is_empty());
        assert!(!data.willows.is_empty());
        assert_eq!(data.sculptures.len(), 3);
        assert_eq!(data.boards.len(), 6);
        assert_eq!(data.canopies.len(), 4);
        assert_eq!(data.egrets.len(), 6);
        assert_eq!(data.koi.len(), 18);
        assert_eq!(data.butterflies.len(), 24);
        assert_eq!(data.doves.len(), 10);

        let check_dry_clear = |p: Vec3, label: &str| {
            assert_vec3_finite(p, label);
            let p2 = p.xz();
            assert!(
                !on_central_promenade(p2, 6.0),
                "{label} intrudes central promenade at {p2:?}"
            );
            assert!(
                lake::depth(p2) <= 0.01,
                "{label} placed in water (depth={}) at {p2:?}",
                lake::depth(p2)
            );
        };

        for f in &data.flora {
            check_dry_clear(f.pos, "flora");
            assert!(f.w > 0.0 && f.h > 0.0 && f.yaw.is_finite());
        }
        for s in &data.sculptures {
            check_dry_clear(s.pos, "sculpture");
        }
        let mut issues = Vec::new();
        for bd in &data.boards {
            check_dry_clear(bd.pos, "board");
            if !crate::clear(&scene.walls, bd.pos.xz(), 0.9) {
                issues.push(format!("board hits wall at {:?}", bd.pos.xz()));
            }
            if campus::on_road(&scene, bd.pos.xz()) {
                issues.push(format!("board sits on road at {:?}", bd.pos.xz()));
            }
        }
        for b in &data.benches {
            check_dry_clear(b.pos, "bench");
            if !crate::clear(&scene.walls, b.pos.xz(), 0.7) {
                issues.push(format!("bench hits wall at {:?}", b.pos.xz()));
            }
            if campus::on_road(&scene, b.pos.xz()) {
                issues.push(format!("bench sits on road at {:?}", b.pos.xz()));
            }
        }
        for c in &data.canopies {
            check_dry_clear(c.pos, "canopy");
            if !crate::clear(&scene.walls, c.pos.xz(), c.w.min(c.d) * 0.45) {
                issues.push(format!("canopy hits wall at {:?}", c.pos.xz()));
            }
            if campus::on_road(&scene, c.pos.xz()) {
                issues.push(format!("canopy sits on road at {:?}", c.pos.xz()));
            }
        }
        assert!(
            issues.is_empty(),
            "placement issues:\n{}",
            issues.join("\n")
        );
        for bn in &data.banners {
            assert_vec3_finite(bn.pole, "banner");
            assert!(!on_central_promenade(bn.pole.xz(), 6.0));
        }
        for r in &data.reeds {
            let d = lake::depth(r.pos);
            assert!(
                d > 0.02 && d < 0.35,
                "reed depth out of band: {d} at {:?}",
                r.pos
            );
        }
    }

    #[test]
    fn headless_batches_stay_within_limits_and_finite() {
        let data = SceneryData::bake();
        let cam_pos = vec3(-3.0, 2.2, 68.0);
        let cam_right = Vec3::X;
        let cam_up = Vec3::Y;
        let cull_sq = 1000.0 * 1000.0;
        let open_planes = [vec4(0.0, 0.0, 0.0, 1.0); 6];
        let mut scratch = SceneryScratch {
            vertices: Vec::with_capacity(MAX_VERTS),
            indices: Vec::with_capacity(MAX_INDICES),
        };

        let mut b = SceneryBatch::new(None, &mut scratch);
        emit_solids(&data, cam_pos, &open_planes, cull_sq, &mut b);
        b.flush();
        assert_batch_valid(&b, "solids");

        let mut b = SceneryBatch::new(None, &mut scratch);
        emit_garden(&data, cam_pos, &open_planes, cull_sq, &mut b);
        b.flush();
        assert_batch_valid(&b, "garden");

        let mut b = SceneryBatch::new(None, &mut scratch);
        emit_lake_flora(&data, cam_pos, &open_planes, cull_sq, &mut b);
        b.flush();
        assert_batch_valid(&b, "lake_flora");

        let mut b = SceneryBatch::new(None, &mut scratch);
        emit_props(&data, cam_pos, &open_planes, cull_sq, &mut b);
        b.flush();
        assert_batch_valid(&b, "props");

        let sky = build_sky_mesh(None);
        assert!(sky.indices.len() <= MAX_INDICES && sky.vertices.len() <= MAX_VERTS);
        for v in &sky.vertices {
            assert_vec3_finite(v.position, "sky_mesh");
            assert!((v.position.length() - 1.0).abs() < 1e-4);
            assert!(v.uv.x.is_finite() && v.uv.y.is_finite());
        }

        for mood in [0u8, 1, 2] {
            for (lite, calm) in [(false, false), (true, false), (false, true)] {
                let mut wild = SceneryBatch::new(None, &mut scratch);
                emit_cutout_wildlife(
                    &data,
                    cam_pos,
                    &open_planes,
                    cam_right,
                    cam_up,
                    4.2,
                    calm,
                    cull_sq,
                    &mut wild,
                );
                // Inspect butterfly wing UV bounds right before final flush clears buffers.
                for v in wild.vertices.iter() {
                    assert_vec3_finite(v.position, "wildlife");
                    assert!(v.uv.x.is_finite() && v.uv.y.is_finite());
                    assert!(
                        v.normal.x.is_finite()
                            && v.normal.y.is_finite()
                            && v.normal.z.is_finite()
                            && v.normal.w.is_finite()
                    );
                }
                wild.flush();
                assert_batch_valid(&wild, "wildlife");

                let mut koi = SceneryBatch::new(None, &mut scratch);
                emit_koi(&data, cam_pos, &open_planes, 4.2, calm, cull_sq, &mut koi);
                koi.flush();
                assert_batch_valid(&koi, "koi");

                let mut shim = SceneryBatch::new(None, &mut scratch);
                emit_sculpture_shimmer(&data, cam_pos, &open_planes, 4.2, cull_sq, &mut shim);
                shim.flush();
                assert_batch_valid(&shim, "shimmer");

                let mut halos = SceneryBatch::new(None, &mut scratch);
                emit_halos(
                    &data,
                    cam_pos,
                    &open_planes,
                    cam_right,
                    cam_up,
                    mood,
                    cull_sq,
                    &mut halos,
                );
                halos.flush();
                assert_batch_valid(&halos, "halos");

                let mut petals = SceneryBatch::new(None, &mut scratch);
                emit_petals(
                    cam_pos,
                    &open_planes,
                    cam_right,
                    cam_up,
                    4.2,
                    lite,
                    calm,
                    &mut petals,
                );
                let expected_quads = if calm {
                    0
                } else if lite {
                    18
                } else {
                    48
                };
                assert_eq!(petals.indices.len(), expected_quads * 6);
                for v in petals.vertices.iter() {
                    assert_vec3_finite(v.position, "petals");
                    assert!(v.uv.x.is_finite() && v.uv.y.is_finite());
                }
                petals.flush();
                if expected_quads > 0 {
                    assert_batch_valid(&petals, "petals");
                }
            }
        }

        // Verify butterfly dual wings strictly sample BL right-wing slice [0.245, 0.485] x [0.52, 0.96].
        let mut bf_only = SceneryData::bake();
        bf_only.egrets.clear();
        bf_only.doves.clear();
        let mut wb = SceneryBatch::new(None, &mut scratch);
        emit_cutout_wildlife(
            &bf_only,
            cam_pos,
            &open_planes,
            cam_right,
            cam_up,
            1.3,
            false,
            cull_sq,
            &mut wb,
        );
        assert_eq!(wb.vertices.len(), 24 * 2 * 4);
        for v in wb.vertices.iter() {
            assert!((0.245..=0.485).contains(&v.uv.x), "bad bf u: {}", v.uv.x);
            assert!((0.52..=0.96).contains(&v.uv.y), "bad bf v: {}", v.uv.y);
        }

        // Verify frustum culling excludes behind-camera scenery while keeping in-front items.
        let front_plane = [vec4(0.0, 0.0, -1.0, 0.0); 6];
        assert!(in_view(
            Vec3::ZERO,
            &front_plane,
            vec3(0.0, 0.0, -20.0),
            1.0,
            cull_sq
        ));
        assert!(!in_view(
            Vec3::ZERO,
            &front_plane,
            vec3(0.0, 0.0, 20.0),
            1.0,
            cull_sq
        ));
        assert!(in_view(
            Vec3::ZERO,
            &front_plane,
            vec3(0.0, 0.0, 0.5),
            1.0,
            cull_sq
        ));
    }
}
