//! Library-defense outfits, drawn over the same Little Naiwa in both render paths.
use super::*;
use crate::invasion::extraction::Troop;

const JADE: u32 = 0x04ccad;
const CREAM: u32 = 0xfffbea;
const INK: u32 = 0x152236;
const STEEL: u32 = 0x394f69;
const SCARLET: u32 = 0xff253f;

struct Outfit<'a> {
    batch: &'a mut VfxBatch,
    origin: Vec3,
    rot: Quat,
    size: Vec3,
    sides: usize,
    flash: f32,
}

impl Outfit<'_> {
    fn pigment(&self, hex: u32) -> Color {
        color_lerp(c(hex), c(0xffefd6), self.flash)
    }

    // Revolve a height/radius profile. The eyes end at y=1.779 and the
    // smile starts at 1.357 in little.mesh. Leave this whole window open.
    fn shell(&mut self, profile: &[(f32, f32)], hex: u32) {
        let col = self.pigment(hex);
        let last = profile.len() - 1;
        let sides = self.sides;
        self.batch.push_smooth_grid(sides, last, |i, j| {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            let radial = vec3(s, 0., c);
            let (height, radius) = profile[j];
            let p = radial * radius + Vec3::Y * height;
            let (y0, r0) = profile[j.saturating_sub(1)];
            let (y1, r1) = profile[(j + 1).min(last)];
            let n = radial * (y1 - y0) + Vec3::Y * (r0 - r1);
            let normal = self.rot * (n / self.size).normalize_or(Vec3::Y);
            (
                self.origin + self.rot * (self.size * p),
                Vec2::ZERO,
                col,
                normal.extend(1.),
            )
        });
    }

    fn block(&mut self, p: Vec3, extent: Vec3, hex: u32) {
        let col = self.pigment(hex);
        self.batch.reserve(24, 36);
        let start = self.batch.vertices.len();
        self.batch.push_box_uv(
            self.origin + self.rot * (self.size * p),
            self.size * extent,
            self.rot,
            [0.; 4],
            col,
        );
        // The skin shader uses normal.w for solid vertex pigment.
        for v in &mut self.batch.vertices[start..] {
            v.normal.w = 1.;
        }
    }

    fn scout(&mut self, phase: f32) {
        self.shell(
            &[(1.102, 0.52), (1.126, 0.624), (1.216, 0.568), (1.235, 0.48)],
            SCARLET,
        );
        self.shell(
            &[(1.798, 0.37), (1.81, 0.466), (1.953, 0.365), (1.963, 0.19)],
            SCARLET,
        );
        if self.sides > 8 {
            self.shell(&[(1.834, 0.457), (1.859, 0.439)], CREAM);
        }
        // Two fabric tails tied behind the right temple. Keep their motion
        // tied to the hop clock, including paused and surveyed frames.
        for side in [-1., 1.] {
            let col = self.pigment(if side < 0. { 0xe11639 } else { SCARLET });
            self.batch.push_smooth_grid(4, 1, |i, j| {
                let t = i as f32 * 0.25;
                let wave = (2. * phase - 4.4 * t + side).sin();
                let dy = side * 0.195 * t + 0.071 * wave * t;
                let width = (j as f32 - 0.5) * (0.151 - 0.047 * t);
                let p = vec3(
                    0.34 + t * (0.598 + 0.09 * side),
                    1.88 + dy + width,
                    -0.16 - 0.51 * t,
                );
                let n = self.rot * vec3(0.62, 0.16, 0.77).normalize();
                (
                    self.origin + self.rot * (self.size * p),
                    Vec2::ZERO,
                    col,
                    n.extend(1.),
                )
            });
        }
    }

    fn heavy(&mut self) {
        self.shell(
            &[
                (0.432, 0.54),
                (0.514, 0.715),
                (0.873, 0.715),
                (1.168, 0.647),
                (1.222, 0.502),
            ],
            STEEL,
        );
        self.shell(&[(0.574, 0.726), (0.713, 0.726)], INK);
        self.shell(
            &[(1.807, 0.551), (1.955, 0.524), (2.079, 0.376), (2.12, 0.)],
            STEEL,
        );
        self.shell(
            &[
                (1.796, 0.355),
                (1.802, 0.595),
                (1.882, 0.591),
                (1.90, 0.497),
            ],
            INK,
        );
        self.block(vec3(0., 0.939, 0.657), vec3(0.618, 0.419, 0.141), INK);
        self.block(vec3(0., 1.014, 0.741), vec3(0.433, 0.077, 0.03), 0xffac24);
        if self.sides > 8 {
            for side in [-1., 1.] {
                self.block(vec3(side * 0.511, 1.67, 0.), vec3(0.155, 0.329, 0.364), INK);
                self.block(
                    vec3(side * 0.593, 1.676, 0.),
                    vec3(0.034, 0.164, 0.203),
                    STEEL,
                );
            }
            self.block(vec3(0., 1.893, 0.553), vec3(0.198, 0.166, 0.122), STEEL);
        }
    }

    fn medic(&mut self) {
        self.shell(
            &[
                (0.437, 0.558),
                (0.517, 0.69),
                (0.841, 0.703),
                (1.143, 0.626),
                (1.213, 0.47),
            ],
            CREAM,
        );
        self.shell(&[(0.546, 0.702), (0.706, 0.715)], JADE);
        self.shell(
            &[
                (1.804, 0.37),
                (1.827, 0.498),
                (2.04, 0.478),
                (2.086, 0.378),
                (2.086, 0.),
            ],
            CREAM,
        );
        self.shell(&[(1.809, 0.504), (1.88, 0.507)], JADE);
        self.block(vec3(0., 0.866, 0.642), vec3(0.522, 0.503, 0.153), 0x049880);
        self.block(vec3(0., 0.935, -0.632), vec3(0.847, 0.635, 0.278), JADE);
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| self.rot * (self.size * d));
        let white = self.pigment(CREAM);
        let green = self.pigment(0x00a68c);
        plus(
            self.batch,
            self.origin + y * 0.866 + z * 0.728,
            x,
            y,
            0.193,
            white,
        );
        plus(
            self.batch,
            self.origin + y * 0.935 - z * 0.782,
            -x,
            y,
            0.24,
            white,
        );
        plus(self.batch, self.origin + y * 2.095, x, -z, 0.272, green);
    }
}

fn plus(b: &mut VfxBatch, p: Vec3, x: Vec3, y: Vec3, r: f32, col: Color) {
    let n = x.cross(y).normalize_or(Vec3::Z).extend(1.);
    let (x, y) = (x * r, y * r);
    for (u, v) in [(x, y * 0.34), (x * 0.34, y)] {
        b.quad_uv(
            [p - u - v, p + u - v, p + u + v, p - u + v],
            [Vec2::ZERO; 4],
            col,
            n,
        );
    }
}

pub(super) fn paint(
    batch: &mut VfxBatch,
    mf: &MiniFrog,
    lod: usize,
    role: Troop,
    heal: f32,
    right: Vec3,
    up: Vec3,
) {
    if role != Troop::Regular {
        // Match the non-rigid root transform in little::Hop::new. Never
        // duplicate the skinned mesh or upload a second instance per frog.
        let spread = mf.stretch().sqrt().recip() * mf.scale();
        let mut outfit = Outfit {
            batch,
            origin: mf.origin(),
            rot: Quat::from_rotation_y(-mf.yaw)
                * Quat::from_rotation_x(0.075 * mf.hop_phase.sin().abs()),
            size: vec3(spread, mf.height() * 0.5, spread),
            sides: [20, 16, 12, 8][lod],
            flash: (mf.hit_flash * 4.5).clamp(0., 0.7),
        };
        match role {
            Troop::Regular => {}
            Troop::Scout => outfit.scout(mf.hop_phase),
            Troop::Heavy => outfit.heavy(),
            Troop::Medic => outfit.medic(),
        }
    }
    if heal > 0. {
        let t = 1. - heal;
        let h = mf.height();
        let top = mf.origin() + Vec3::Y * h * 1.11;
        for side in [-1., 1.] {
            let pulse = (t * TAU + side).sin();
            let p = top
                + (right * (0.286 * side + 0.041 * pulse) + up * (0.08 + t * 0.417 + 0.083 * side))
                    * h;
            let r = h * (0.148 + pulse * 0.033) * smoothstep_f32(0., 0.32, heal);
            plus(batch, p, right, up, r, c(0x00f778));
            plus(
                batch,
                p + right.cross(up) * 0.013,
                right,
                up,
                r * 0.62,
                c(0xb8ff99),
            );
        }
    }
}

#[test]
fn defense_outfits_leave_the_face_clear_at_every_lod() {
    let mut raid = Raid::default();
    raid.spawn_mini_frogs(1, false);
    let mut mf = raid.mini_frogs()[0];
    mf.hop_phase = 0.;
    mf.yaw = 0.;
    let spread = mf.scale() / mf.stretch().sqrt();
    let size = vec3(spread, mf.height() * 0.5, spread);
    let mesh = |lod, role, flash| {
        let mut b = VfxBatch::new_collector(None);
        paint(&mut b, &mf, lod, role, flash, Vec3::X, Vec3::Y);
        b.finish_collected()
    };
    assert!(mesh(0, Troop::Regular, 0.).is_empty());
    assert!(!mesh(3, Troop::Regular, 0.5).is_empty());
    for role in [Troop::Scout, Troop::Heavy, Troop::Medic] {
        for lod in 0..=3 {
            let parts = mesh(lod, role, 0.);
            assert_eq!(parts.len(), 1);
            let vertices = &parts[0].vertices;
            assert!(vertices.len() <= if lod == 3 { 200 } else { 500 });
            for v in vertices {
                assert!(v.normal.is_finite() && v.normal.w == 1.);
                let p = (v.position - mf.origin()) / size;
                assert!(p.is_finite() && p.x.abs() < 1.08 && p.y < 2.22 && p.z.abs() < 0.88);
                assert!(
                    !(1.357..=1.779).contains(&p.y) || p.z < 0.19,
                    "{role:?} {p:?}"
                );
            }
        }
    }
}
