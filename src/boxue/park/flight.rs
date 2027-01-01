//! Split stair on the garden side of the eastern circle. Dimensions
//! approximate the visible rises and landings, not surveyed elevations.
use super::*;
use std::f32::consts::FRAC_PI_4;

const FOOT: Vec2 = Vec2::new(234., -193.);
const END: f32 = 30.;
const HALF: f32 = 7.55;
const RUNS: [(f32, i32); 3] = [(0., 6), (4.5, 6), (9., 5)];
const STEP: f32 = 0.45;
const RISE: f32 = 0.148;
fn local(p: Vec2) -> Vec2 {
    Vec2::from_angle(-FRAC_PI_4).rotate(p - FOOT)
}
fn world_at(x: f32, z: f32) -> Vec2 {
    FOOT + Vec2::from_angle(FRAC_PI_4).rotate(pt(x, z))
}
pub(super) fn reserved(p: Vec2) -> bool {
    let v = local(p);
    v.x.abs() < 12.3 && (-6.8..16.).contains(&v.y)
}
fn profile(z: f32) -> f32 {
    RUNS.into_iter()
        .map(|(start, n)| ((z - start) / STEP).floor().clamp(0., n as f32))
        .sum::<f32>()
        * RISE
}
fn surface(x: f32, z: f32, level: f32, base: f32) -> f32 {
    let along = ((END - z) / (END - 13.)).clamp(0., 1.);
    let across = ((12. - x.abs()) / (12. - HALF)).clamp(0., 1.);
    base + (level - base).max(0.) * across * along * along * (3. - 2. * along)
}
pub(super) fn height(p: Vec2, base: f32) -> f32 {
    if !(203. ..244.).contains(&p.x) || !(-203. ..-162.).contains(&p.y) {
        return base;
    }
    let v = local(p);
    if !(0. ..END).contains(&v.y) || v.x.abs() > 12. {
        return base;
    }
    surface(v.x, v.y, profile(v.y), base)
}
// The large red characters are legible in the frontal photograph.
// The smaller marks below them are not. Local +X is the viewer's left.
fn inscription(s: &mut Scene) {
    let mut stroke = |glyph: i32, path: &[(i32, i32)]| {
        let at = |(x, y): (i32, i32)| {
            pt(
                0.055 - glyph as f32 * 0.412 - x as f32 * 0.035,
                1.41 - y as f32 * 0.037,
            )
        };
        for (i, w) in path.windows(2).enumerate() {
            let (a, b) = (at(w[0]), at(w[1]));
            let d = (b - a).normalize();
            let u = d.perp() * if i == 0 { 0.019 } else { 0.022 };
            let v = d.perp() * if i + 2 == path.len() { 0.011 } else { 0.021 };
            s.face(
                [
                    a - u - d * 0.008,
                    a + u - d * 0.008,
                    b + v + d * 0.008,
                    b - v + d * 0.008,
                ]
                .map(|q| vec3(q.x, q.y, 0.31 + 0.10 * q.y)),
                c(0xc42829),
            );
        }
    };
    stroke(0, &[(3, 0), (2, 3), (0, 5)]);
    stroke(0, &[(2, 3), (2, 10)]);
    stroke(0, &[(7, 0), (5, 3)]);
    stroke(0, &[(4, 3), (4, 10)]);
    stroke(0, &[(4, 3), (9, 2), (9, 10)]);
    stroke(0, &[(4, 6), (8, 6)]);
    stroke(0, &[(4, 9), (9, 9)]);
    stroke(1, &[(8, 0), (5, 1), (2, 1), (1, 5), (10, 4)]);
    stroke(1, &[(5, 2), (5, 10), (3, 9)]);
    stroke(1, &[(3, 6), (0, 9)]);
    stroke(1, &[(7, 6), (10, 9)]);
    stroke(2, &[(5, 0), (5, 8)]);
    stroke(2, &[(1, 4), (1, 9), (9, 8)]);
    stroke(2, &[(9, 4), (9, 9)]);
}

fn stone(s: &mut Scene) {
    let outline = [
        (-1.11, 0.47),
        (-1.35, 0.93),
        (-1.27, 1.21),
        (-1.03, 1.66),
        (-0.81, 1.75),
        (-0.21, 1.67),
        (0.16, 1.48),
        (0.32, 1.12),
        (0.24, 0.69),
        (0.04, 0.46),
    ];
    let centre = vec3(-0.52, 1.09, 0.439);
    let ring = |i: usize| {
        let (x, y) = outline[i % outline.len()];
        let a = vec3(x, y, 0.33 + y * 0.10);
        let out = (a - centre) * vec3(1., 1., 0.);
        [
            centre,
            a,
            a + out * 0.105 + Vec3::Z * 0.18,
            a - out * 0.17 + Vec3::Z * 0.64,
            centre + Vec3::Z * 0.83,
        ]
    };
    for i in 0..outline.len() {
        let (a, b) = (ring(i), ring(i + 1));
        for (j, k) in [1., 0.94, 0.82, 0.79].into_iter().enumerate() {
            s.face(
                [a[j], a[j + 1], b[j + 1], b[j]],
                shade(0xc2bbb0, k + ((i * 7) % 5) as f32 * 0.014),
            );
        }
    }
    inscription(s);
    s.collider(vec3(-0.52, 1.08, 0.83), vec3(1.59, 1.32, 0.82));
}

// A sloping cap joins two landings. Do not turn the stair flanks into
// a staircase of separate boxes or leave a gap below the stonework.
fn coping(s: &mut Scene, x: f32, z: f32, y: f32, end: f32, top: f32) {
    let row = |z: f32, h: f32| {
        [
            vec3(x - 0.115, h - 1.04, z),
            vec3(x - 0.115, h - 0.075, z),
            vec3(x - 0.13, h, z),
            vec3(x + 0.13, h, z),
            vec3(x + 0.115, h - 0.075, z),
            vec3(x + 0.115, h - 1.04, z),
        ]
    };
    let (a, b) = (row(z, y), row(end, top));
    for (i, tone) in [0xc6bbaa, 0xa18070, 0xd6b9a3, 0xa18070, 0xc6bbaa]
        .into_iter()
        .enumerate()
    {
        s.face([a[i], b[i], b[i + 1], a[i + 1]], c(tone));
    }
    for v in [a, b] {
        s.face([v[0], v[2], v[3], v[5]], c(0xb8ab97));
    }
}
// Subdivide the existing sloped soil plane instead of stacking decals.
// The shared vertices and low-contrast earth colors avoid coplanar overlap.
fn soil_point(u: f32, v: f32) -> Vec3 {
    vec3(-1.32 + 2.64 * u, 0.34 + 0.64 * v, 0.28 + 2.67 * v)
}

fn planter_soil() -> [([Vec3; 4], u32); 20] {
    let us = [0., 0.18, 0.42, 0.65, 0.83, 1.];
    let vs = [0., 0.24, 0.47, 0.72, 1.];
    let palette = [0x846644, 0x856745, 0x806342, 0x886946, 0x816542];
    std::array::from_fn(|i| {
        let x = i % 5;
        let z = i / 5;
        let (u0, u1, v0, v1) = (us[x], us[x + 1], vs[z], vs[z + 1]);
        (
            [
                soil_point(u0, v0),
                soil_point(u1, v0),
                soil_point(u1, v1),
                soil_point(u0, v1),
            ],
            palette[(i * 7 + z * 3) % palette.len()],
        )
    })
}

#[cfg(test)]
#[test]
fn planter_soil_tiles_cover_the_original_plane_without_overlap() {
    let tiles = planter_soil();
    let mut area = 0.;
    for (i, (face, color)) in tiles.iter().enumerate() {
        assert!([0x846644, 0x856745, 0x806342, 0x886946, 0x816542].contains(color));
        for p in face {
            assert!(p.is_finite() && p.x.abs() <= 1.32001);
            assert!((0.27999..=2.95001).contains(&p.z));
            assert!((p.y - (0.34 + (p.z - 0.28) / 2.67 * 0.64)).abs() < 1e-5);
        }
        if i % 5 < 4 {
            assert_eq!(face[1], tiles[i + 1].0[0]);
            assert_eq!(face[2], tiles[i + 1].0[3]);
        }
        if i / 5 < 3 {
            assert_eq!(face[3], tiles[i + 5].0[0]);
            assert_eq!(face[2], tiles[i + 5].0[1]);
        }
        area += (face[1].x - face[0].x) * (face[3].z - face[0].z);
    }
    assert!((area - 2.64 * 2.67).abs() < 1e-5);
    assert!(tiles[0].0[0].distance(vec3(-1.32, 0.34, 0.28)) < 1e-6);
    assert!(tiles[19].0[2].distance(vec3(1.32, 0.98, 2.95)) < 1e-6);
}

fn planter(s: &mut Scene) {
    s.cube(0., 0.19, 0.215, 2.98, 0.38, 0.22, 0xb59874);
    for i in 0..10 {
        let x = i as f32 * 0.298 - 1.49;
        let a = vec3(x, 0.04, 0.096);
        let b = vec3(x + 0.295, 0.04, 0.096);
        let d = vec3(0.054, 0.31, 0.);
        s.face(
            [a, b, b + d, a + d],
            c([0xd3b586, 0xcaa781, 0xe1ca9c, 0xc2ae91][i % 4]),
        );
    }
    s.cube(0., 0.37, 0.19, 3.03, 0.075, 0.24, 0xd9be9e);
    for side in [-1., 1.] {
        coping(s, side * 1.39, 0.29, 0.408, 2.96, 1.04);
    }
    for (face, color) in planter_soil() {
        s.face(face, c(color));
    }
    s.collider(vec3(0., 0.45, 1.52), vec3(3., 0.86, 2.94));
    for i in -1..=1 {
        for j in 0..3 {
            s.oriented_wall(world_at(i as f32, 0.55 + j as f32), FRAC_PI_4, 1., 1.);
        }
    }
    stone(s);
    s.clipped_crown(vec3(0.94, 1.04, 0.86), vec3(0.79, 0.89, 0.79), 0x687235);
    for i in 0..59 {
        let d = dir(i as f32 * 2.4);
        let y = (i as f32 / 37.5) - 0.57;
        let p = vec3(0.94, 1.04, 0.86) + xyz(d * (1. - y * y).sqrt() * 0.76, y * 0.85);
        let u = xyz(d.perp(), 0.) * 0.068;
        let v = Vec3::Y * 0.071;
        s.quad(
            [p - u - v, p + u - v, p + u + v, p - u + v],
            c(0x934e39),
            6.,
        );
    }
    for (z, r) in [(5.96, 1.36), (7.65, 1.05)] {
        let h = profile(z);
        s.clipped_crown(vec3(0., h + 0.46, z), vec3(r, 0.83, 1.05), 0x476327);
        s.collider(vec3(0., h + 0.5, z), vec3(1.7, 1., 1.56));
        for x in [-0.55, 0.55] {
            bole::fronds(s, vec3(x, h + 0.91, z));
        }
    }
}

fn apron(s: &mut Scene) {
    // The near edge follows the 23 m road radius, not a tangent.
    let row = |x: f32| {
        let edge = (23_f32.powi(2) - x * x).sqrt() - FOOT.distance(pt(254., -213.));
        [
            // Meet the chord of the road's 32-sided mesh between vertices.
            vec3(x, 0.025, edge - 0.21),
            vec3(x, 0.085, edge - 0.12),
            vec3(x, 0.085, edge + 0.10),
            vec3(x, 0.041, 0.),
        ]
    };
    for i in -30..30 {
        let (a, b) = (row(i as f32 * 0.4), row((i + 1) as f32 * 0.4));
        for j in 0..3 {
            let color = match j {
                0 => 0x91867a,
                1 => 0xb7a899,
                _ if [-27, -9, 8, 26].contains(&i) => 0x916658,
                _ => 0xd8cdbe,
            };
            s.quad(
                [a[j], a[j + 1], b[j + 1], b[j]],
                c(color),
                if j == 2 { 24. } else { 0. },
            );
        }
    }
}
pub(super) fn build(s: &mut Scene) {
    s.yaw = FRAC_PI_4;
    s.origin = xyz(FOOT, 0.);
    apron(s);
    for side in [-1., 1.] {
        let mut a = world_at(0., -4.);
        for (x, z) in [(2.67, 0.), (2.67, 7.5), (0., 14.)] {
            let b = world_at(x * side, z);
            s.roads.push(Road {
                a,
                b,
                width: 2.36,
                carriageway: false,
            });
            a = b;
        }
    }
    s.roads.push(Road {
        a: world_at(0., 14.),
        b: world_at(0., END),
        width: 2.36,
        carriageway: false,
    });
    // Duplicate a station on either side of each rise. The vertical faces
    // and the sloping grass shoulders terminate on the same edge.
    let station = |z: f32, h: f32| {
        let half = HALF - (HALF - 1.18) * ((z - 11.25) / 8.25).clamp(0., 1.);
        let t = half / HALF;
        [
            -12.,
            -9.6,
            -HALF,
            -half,
            -6.73 * t,
            -6.39 * t,
            -3.25 * t,
            -2.88 * t,
            0.,
            2.88 * t,
            3.25 * t,
            6.39 * t,
            6.73 * t,
            half,
            HALF,
            9.6,
            12.,
        ]
        .map(|x| {
            let b = super::ground(world_at(x, z));
            vec3(
                x,
                surface(x, z, h, b) + if x.abs() <= half { 0.032 } else { 0.002 },
                z,
            )
        })
    };
    let mut prev = station(0., 0.);
    let mut last = 0.;
    for j in 1..=67 {
        let z = (j as f32 * STEP).min(END);
        let h = profile(z + 0.001);
        for rise in [false, true] {
            if rise && last == h {
                continue;
            }
            let row = station(z, if rise { h } else { last });
            for k in 0..row.len() - 1 {
                let (color, kind) = match k {
                    3..=12 if z > 11.26 => ([0x95928c, 0x8b8983, 0x928d86][j % 3], 24.),
                    4 | 6 | 9 | 11 => (if rise { 0x69473c } else { 0x996d5d }, 0.),
                    3..=12 if rise => (0x8e8a83, 0.),
                    3..=12 => (0xd6cfc1, 24.),
                    _ => (0x8cb451, 25.),
                };
                let (a, b) = (prev[k], prev[k + 1]);
                s.quad([a, row[k], row[k + 1], b], c(color), kind);
                if rise && (3..=12).contains(&k) {
                    let lip = |q: Vec3| q - Vec3::Z * 0.006;
                    let d = Vec3::Y * 0.025;
                    let (u, v) = (lip(row[k]), lip(row[k + 1]));
                    s.face(
                        [u - d, u, v, v - d],
                        c(if matches!(k, 4 | 6 | 9 | 11) {
                            0x916456
                        } else {
                            0xc8c3b8
                        }),
                    );
                }
            }
            prev = row;
        }
        last = h;
    }
    planter(s);
    for side in [-1., 1.] {
        let x = side * (HALF + 0.08);
        for (z, n) in RUNS {
            let end = z + n as f32 * STEP;
            let h = profile(z) + 0.37;
            let top = profile(end + 0.01) + 0.37;
            coping(s, x, z, h, end, top);
            coping(s, x, end, top, z + 4.5, top);
            bole::lamp(s, vec3(x - side * 0.29, top - 0.33, end + 0.74));
        }
        for i in 0..15 {
            let z = (i as f32 + 0.5) * 0.9;
            s.collider(vec3(x, profile(z) + 0.14, z), vec3(0.235, 0.48, 0.9));
        }
        bole::hedge(
            s,
            30,
            |i| {
                let z = i as f32 * STEP;
                let outer = 11.96 - (z * 0.73).sin().abs() * 1.76;
                [HALF + 0.23, outer]
                    .map(|w| vec3(side * w, super::height(world_at(side * w, z + 0.22)), z))
            },
            0.81,
            0x653142,
        );
        for z in [3.54, 6.2, 8.77, 11.72] {
            let dx = side * 9.38;
            let p = vec3(dx, super::height(world_at(dx, z)) + 0.95, z);
            s.clipped_crown(p, vec3(0.84, 0.89, 0.84), 0x59742b);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paved_entry_remains_free_of_automatic_trees() {
        for &(p, _) in &world().trees {
            let v = local(p);
            assert!(
                !(v.x.abs() < HALF && (-5.2..12.).contains(&v.y)),
                "tree on the stair or apron at {p:?}"
            );
        }
    }
    #[test]
    fn both_flights_match_the_grade_and_join_the_existing_path() {
        let s = world();
        assert!(!clear(&s.walls, world_at(0., 1.4), 0.3));
        for x in [-2.6, 2.6] {
            let mut last = 0.;
            for i in 0..=300 {
                let z = i as f32 * 0.1;
                let p = world_at(x * ((14. - z) / 6.5).clamp(0., 1.), z);
                let h = super::super::height(p);
                assert!(clear(&s.walls, p, 0.44), "blocked at {p:?} {i} {x}");
                assert!((h - last).abs() < 0.155);
                if i == 120 {
                    assert!((h - 17. * RISE).abs() < 0.002);
                }
                if i == 300 {
                    assert!((h - ground(p)).abs() < 0.002);
                }
                last = h;
            }
        }
    }
}
