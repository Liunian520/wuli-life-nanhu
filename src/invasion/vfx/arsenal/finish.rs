//! Painted shells, trim and glass in model space. The bevels use the existing
//! weapon material, so they also follow the studio's lighting on inspection.
use super::*;

const INK: u32 = 0x0c151e;
const SATIN: u32 = 0x536574;
const RAW_UV: Vec2 = vec2(-2., -2.);

impl Body<'_> {
    /// Closed eight-sided shell, with hard longitudinal folds and a rolled
    /// edge on each cap. Darken the underside where adjoining parts meet.
    pub(super) fn shell(&mut self, p: Vec3, size: Vec3, cut: f32, color: u32) {
        let h = size * 0.5;
        let roll = (cut * 0.48).min(3.).min(h.z * 0.45);
        let corners = |d: f32| {
            let x = h.x - d;
            let y = h.y - d;
            let a = cut - 0.58 * d;
            [
                vec2(-x + a, -y),
                vec2(x - a, -y),
                vec2(x, -y + a),
                vec2(x, y - a),
                vec2(x - a, y),
                vec2(-x + a, y),
                vec2(-x, y - a),
                vec2(-x, -y + a),
            ]
        };
        let ends = corners(roll);
        let sides = corners(0.);
        let unit = self.unit;
        let center = self.point(p);
        let r = self.r;
        for i in 0..8 {
            let d = sides[(i + 1) % 8] - sides[i];
            let normal = vec2(d.y, -d.x).normalize();
            self.b.push_smooth_grid(1, 3, |k, j| {
                let rim = j == 0 || j == 3;
                let sign = if j < 2 { -1. } else { 1. };
                let section = if rim { &ends } else { &sides };
                let xy = section[(i + k) % 8];
                let z = if rim { h.z } else { h.z - roll };
                let at = center + r * (xy.extend(sign * z) * unit);
                let n = r * normal.extend(if rim { sign } else { 0. }).normalize();
                let ao = 0.88 + 0.12 * xy.y / h.y;
                let sheen = if rim || (i % 2 == 1 && normal.y > 0.) {
                    0.11
                } else {
                    0.
                };
                let col = color_lerp(shade(color, ao), c(0xcbdfea), sheen);
                (at, RAW_UV, col, n.extend(0.))
            });
        }
        for sign in [-1., 1.] {
            for indices in [[7, 0, 5, 6], [0, 1, 4, 5], [1, 2, 3, 4]] {
                let mut pts = indices.map(|i| center + r * (ends[i].extend(sign * h.z) * unit));
                if sign < 0. {
                    pts.reverse();
                }
                self.b.quad_uv(
                    pts,
                    [RAW_UV; 4],
                    shade(color, 0.88),
                    (r * Vec3::Z * sign).extend(0.),
                );
            }
        }
    }

    // Inset stripes and enamel on the two flat sides. UVs stay in the
    // untextured range, including when the camera turns all the way round.
    pub(super) fn enamel(&mut self, pos: Vec3, length: f32, height: f32, slant: f32, tint: u32) {
        let dz = Vec3::Z * (0.5 * length);
        let dy = vec3(0., height, slant) * 0.5;
        for side in [-1., 1.] {
            let at = vec3(side * pos.x, pos.y, pos.z);
            let dz = dz * -side;
            let pts = [-dz - dy, dz - dy, dz + dy, -dz + dy].map(|p| self.point(at + p));
            self.b.quad_uv(
                pts,
                [RAW_UV; 4],
                c(tint),
                (self.r * Vec3::X * side).extend(0.),
            );
        }
    }

    pub(super) fn slide_trim(&mut self, width: f32, front: f32) {
        let w = width * 0.5;
        // Recessed central hex, split tail plate and a pair of index marks.
        self.shell(vec3(0., 54., 198.), vec3(width - 18., 38., 6.), 6., INK);
        self.shell(vec3(0., 54., 201.), vec3(width - 24., 32., 4.), 5., STEEL);
        for (z, rad, tint) in [(204., 12., INK), (205., 8., SATIN), (206., 4., GRIP)] {
            self.b.push_cyl_uv(
                self.point(vec3(0., 54., z)),
                self.point(vec3(0., 54., z + 0.2)),
                rad * self.unit,
                0.,
                RAW,
                c(tint),
                6,
            );
        }
        for side in [-1., 1.] {
            self.part(vec3(side * (w - 18.), 54., 203.), vec3(3., 13., 2.), DARK);
            self.part(
                vec3(side * (w - 18.), 58., 204.),
                vec3(3., 5., 1.),
                self.accent,
            );
        }
        self.enamel(
            vec3(w + 0.6, 42., (front + 31.) * 0.5),
            15. - front,
            3.,
            0.,
            GRIP,
        );
        for (k, tint) in [GRIP, GRIP, SATIN].into_iter().enumerate() {
            self.enamel(vec3(w + 0.6, 56., 26. - k as f32 * 13.), 7., 16., 8., tint);
        }
        self.enamel(vec3(w + 2., 60., 83.), 54., 16., 0., DARK);
        self.enamel(vec3(w + 3., 61., 90.), 34., 9., 0., SATIN);
        self.part(vec3(0., 89., 83.), vec3(width - 28., 4., 76.), STEEL);
        self.part(vec3(0., 91., 84.), vec3(width - 34., 2., 57.), DARK);
        self.part(vec3(0., 92., 78.), vec3(width - 40., 2., 41.), SATIN);
        self.part(vec3(0., 89., 160.), vec3(width - 12., 7., 35.), DARK);
    }

    pub(super) fn shoulder_trim(&mut self, rear: f32) {
        self.shell(vec3(0., -6., rear), vec3(73., 158., 26.), 13., DARK);
        self.shell(vec3(0., -5., rear + 14.), vec3(64., 146., 7.), 11., SATIN);
        self.shell(vec3(0., -5., rear + 18.), vec3(56., 137., 6.), 11., GRIP);
        for j in -3..=3 {
            self.part(
                vec3(0., -5. + j as f32 * 12., rear + 21.),
                vec3(42., 5., 2.),
                DARK,
            );
        }
        for y in [-59., 49.] {
            self.barrel(y, rear + 22., rear + 22.5, 6., 0., INK);
            self.barrel(y, rear + 23., rear + 23.5, 3., 0., SATIN);
        }
    }

    /// The lens is a single indexed surface. Outside to inside: dark rim,
    /// polished lip, recessed seal, then a cool sky and dark lower reflection.
    pub(super) fn glass(&mut self, y: f32, radius: f32) {
        let origin = self.point(vec3(0., y, 0.));
        let unit = self.unit;
        let r = self.r;
        let rings = [
            (1., 139., STEEL),
            (0.97, 144., DARK),
            (0.89, 144., DARK),
            (0.85, 144., SATIN),
            (0.81, 143., GRIP),
            (0.79, 139., INK),
            (0.78, 139., 0x285d78),
            (0.70, 140., 0x172f48),
            (0.59, 141., 0x0e203a),
            (0.42, 142., 0x0d1930),
            (0.34, 142.3, 0x0b1220),
            (0., 143., 0x08101a),
        ];
        self.b.push_smooth_grid(24, rings.len() - 1, |i, j| {
            let (size, z, tint) = rings[j];
            let (s, cx) = (TAU * i as f32 / 24.).sin_cos();
            let uv = vec2(cx, s) * size;
            let pos = origin + r * ((uv * radius).extend(z) * unit);
            let col = if j >= 6 {
                let stripe = (1. - (uv.y - 0.34 * uv.x - 0.50).abs() * 6.5).max(0.);
                let sky = (0.18 * uv.y + stripe * 0.48).max(0.);
                color_lerp(c(tint), c(0x92e5f0), sky)
            } else {
                c(tint)
            };
            let slope = match j {
                0 => 2.,
                1 => 0.6,
                4 | 5 => -1.,
                _ => 0.3,
            };
            let n = r * (uv * slope).extend(1.).normalize();
            (pos, RAW_UV, col, n.extend(0.))
        });
    }
}
