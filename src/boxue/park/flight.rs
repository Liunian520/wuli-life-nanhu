//! Split stair on the garden side of the eastern circle. Dimensions
//! approximate the visible rises and landings, not surveyed elevations.
use super::*;
use std::f32::consts::FRAC_PI_4;

const FOOT: Vec2 = Vec2::new(234., -193.);
const END: f32 = 30.;
const HALF: f32 = 4.85;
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
    v.x.abs() < 9. && (-1. ..14.).contains(&v.y)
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
fn stone(s: &mut Scene) {
    // The recording doesn't resolve the inscription well enough to transcribe.
    let mut prev = [Vec3::ZERO; 9];
    for (y, w, d, dx) in [
        (0.72, 0.71, 0.42, 0.),
        (1.53, 0.89, 0.48, 0.),
        (2.32, 0.61, 0.32, -0.12),
        (2.48, 0.29, 0.21, -0.24),
        (2.5, 0., 0., -0.29),
    ] {
        let ring = std::array::from_fn(|j| {
            let u = dir((j % 8) as f32 * PI * 0.25 + 0.13 * y);
            vec3(dx + u.x * w, y + 0.13 * u.x * w, 1.39 + d * u.y)
        });
        if y > 1. {
            for i in 0..8 {
                s.quad(
                    [prev[i], ring[i], ring[i + 1], prev[i + 1]],
                    shade(0xc1b8a7, 0.84 + 0.047 * ((3 * i) % 5) as f32),
                    0.,
                );
            }
        }
        prev = ring;
    }
    s.collider(vec3(0., 1.62, 1.38), vec3(1.36, 1.65, 0.85));
    // Keep the axis-aligned collision tiles out of both diagonal lanes.
    for dx in [-0.81, 0., 0.81] {
        for dz in [-0.87, 0., 0.87] {
            s.oriented_wall(world_at(dx, 1.55 + dz), FRAC_PI_4, 0.81, 0.87);
        }
    }
}
pub(super) fn build(s: &mut Scene) {
    s.yaw = FRAC_PI_4;
    s.origin = xyz(FOOT, 0.);
    s.floor(0., -2.16, 10.4, 4.38, 0.028, 0xe9deca);
    for x in [-4.73, 4.73] {
        s.floor(x, -2.16, 0.19, 4.38, 0.038, 0xb4997e);
    }
    for side in [-1., 1.] {
        let mut a = world_at(0., -4.);
        for (x, z) in [(2.67, 0.), (2.67, 7.5), (0., 14.)] {
            let b = world_at(x * side, z);
            s.roads.push(Road { a, b, width: 2.36 });
            a = b;
        }
    }
    s.roads.push(Road {
        a: world_at(0., 14.),
        b: world_at(0., END),
        width: 2.36,
    });
    // Duplicate a station on either side of each rise. The vertical faces
    // and the sloping grass shoulders terminate on the same edge.
    let station = |z: f32, h: f32| {
        let half = HALF - (HALF - 1.18) * ((z - 11.25) / 3.75).clamp(0., 1.);
        [
            -12.,
            -8.,
            -HALF,
            -half,
            -half + 0.18,
            0.,
            half - 0.18,
            half,
            HALF,
            8.,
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
            for k in 0..10 {
                let (color, kind) = match k {
                    3 | 6 => (0xb8ac96, 24.),
                    4 | 5 if rise => (0x867e76, 0.),
                    4 | 5 if z <= 11.26 => (0xd1c8ba, 24.),
                    4 | 5 => ([0x817f79, 0x76787a, 0x86837f][j % 3], 24.),
                    _ => (0x8cb451, 25.),
                };
                s.quad([prev[k], row[k], row[k + 1], prev[k + 1]], c(color), kind);
            }
            prev = row;
        }
        last = h;
    }
    s.cube(0., 0.4, 1.55, 2.46, 0.8, 2.64, 0x9d9384);
    s.cube(0., 0.81, 1.55, 2.51, 0.095, 2.72, 0xd0c1a8);
    s.cube(0., 0.86, 1.55, 2.22, 0.06, 2.43, 0x82734c);
    stone(s);
    for side in [-1., 1.] {
        s.ball(
            vec3(side * 0.81, 1.39, 0.94),
            vec3(0.52, 0.68, 0.54),
            0x537137,
        );
        for j in 0..12 {
            let z = j as f32 * 0.92 + 0.52;
            let h = profile(z);
            s.cube(side * 4.94, h + 0.055, z, 0.22, 0.45, 0.94, 0xb3a998);
            s.cube(
                side * 5.62,
                h + 0.26,
                z,
                1.17,
                0.76,
                0.96,
                if j < 5 { 0x794437 } else { 0x607831 },
            );
            if j % 3 == 1 {
                s.ball(
                    vec3(side * 6.52, h * 0.76 + 0.74, z),
                    vec3(1.09, 1.07, 1.19),
                    0x537637,
                );
            }
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
#[cfg(test)]
mod tests {
    use super::*;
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
