//! DACHUANG is the low edge. These are relative, visually estimated grades,
//! not a topographic survey. Keep the two benches level under the buildings.
use super::*;

pub(crate) const LOWER: f32 = 1.26;
pub(crate) const UPPER: f32 = LOWER + 1.42;

// Each plane gives the height above one edge of a bench. The cap and
// inward slopes meet along straight lines, so even a long road needs only
// a few triangles. The first ramp starts beyond the main road's sidewalk.
type Plane = (f32, f32, f32);
const BASE: &[Plane] = &[
    (0., 0., LOWER),
    (0.168, -0.00756, -0.168 * (382.1 + 0.045 * 190.)),
    (0.095, 0.17, 0.17 * 207. - 0.095 * 380.),
    (0., 0.16, 0.16 * 246.),
    (-0.19, 0., 0.19 * 494.),
    (0., -0.115, -0.115 * 46.),
];
const INNER: &[Plane] = &[
    (0., 0., UPPER - LOWER),
    (0.071, 0., -0.071 * 414.),
    (0., 0.142, 0.142 * 165.),
    (-0.18, 0., 0.18 * 494.),
    (0., -0.11, -0.11 * 77.),
];
fn at((a, b, c): Plane, p: Vec2) -> f32 {
    a * p.x + b * p.y + c
}

pub(crate) fn height(p: Vec2) -> f32 {
    if !(380. ..494.).contains(&p.x) || !(-246. ..-46.).contains(&p.y) {
        return 0.;
    }
    let level = |planes: &[Plane]| {
        planes
            .iter()
            .map(|&f| at(f, p))
            .fold(f32::INFINITY, f32::min)
            .max(0.)
    };
    level(BASE) + level(INNER)
}

// Clip a convex patch against a break line. Interpolate the existing Y
// too, so the second bench preserves the graded surface below it.
fn split(v: &[Vec3], distance: impl Fn(Vec2) -> f32) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut sides = [Vec::new(), Vec::new()];
    let mut a = *v.last().unwrap();
    let mut da = distance(a.xz());
    for &b in v {
        let db = distance(b.xz());
        if (da < 0. && db > 0.) || (da > 0. && db < 0.) {
            let q = a.lerp(b, da / (da - db));
            sides[0].push(q);
            sides[1].push(q);
        }
        if db >= 0. {
            sides[0].push(b);
        }
        if db <= 0. {
            sides[1].push(b);
        }
        a = b;
        da = db;
    }
    let [inside, outside] = sides;
    (inside, outside)
}

fn raise(polygon: Vec<Vec3>, planes: &[Plane], out: &mut Vec<Vec<Vec3>>) {
    if planes
        .iter()
        .any(|&f| polygon.iter().all(|p| at(f, p.xz()) <= 0.))
    {
        out.push(polygon);
        return;
    }
    let mut core = polygon;
    for &f in &planes[1..] {
        let (next, outside) = split(&core, |p| at(f, p));
        if outside.len() >= 3 {
            out.push(outside);
        }
        if next.len() < 3 {
            return;
        }
        core = next;
    }
    // A facet belongs to the lowest of the planes over its entire area.
    for (i, &f) in planes.iter().enumerate() {
        let mut part = core.clone();
        for (j, &g) in planes.iter().enumerate() {
            if i != j {
                part = split(&part, |p| at(g, p) - at(f, p)).0;
            }
            if part.len() < 3 {
                break;
            }
        }
        if part.len() >= 3 {
            for p in &mut part {
                p.y += at(f, p.xz()).max(0.);
            }
            out.push(part);
        }
    }
}

pub(crate) fn paving(s: &mut Scene, points: [Vec2; 4], y: f32, tint: u32) {
    let v = points.map(|p| xyz(p, y));
    if points.iter().all(|p| p.x <= 380.)
        || points.iter().all(|p| p.x >= 494.)
        || points.iter().all(|p| p.y >= -46.)
        || points.iter().all(|p| p.y <= -246.)
    {
        s.quad(v, c(tint), geometry::surface(tint));
        return;
    }
    let mut patches = vec![v.to_vec()];
    for planes in [BASE, INNER] {
        let mut next = Vec::new();
        for patch in patches {
            raise(patch, planes, &mut next);
        }
        patches = next;
    }
    for patch in patches {
        for pair in patch[1..].windows(2) {
            let [a, b, d] = [patch[0], pair[0], pair[1]];
            if (b - a).xz().perp_dot((d - a).xz()).abs() > 0.00001 {
                s.quad([a, b, d, d], c(tint), geometry::surface(tint));
            }
        }
    }
}

fn path(s: &mut Scene, points: &[(f32, f32)], width: f32) {
    for pair in points.windows(2) {
        let a = Vec2::from(pair[0]);
        let b = Vec2::from(pair[1]);
        let d = (b - a).normalize();
        strip(s, a - d * 0.14, b + d * 0.14, width, 0.038, 0xd5cbc0);
    }
}
pub(super) fn turf(s: &mut Scene) {
    paving(
        s,
        [
            pt(380., -246.),
            pt(380., -46.),
            pt(494., -46.),
            pt(494., -246.),
        ],
        -0.012,
        GRASS,
    );
    // Branching paths in the green between the two approaches. Keep the
    // paths off the navigation graph until both ends meet actual streets.
    path(
        s,
        &[
            (393., -153.),
            (398., -139.),
            (401., -126.),
            (399., -113.),
            (397., -101.),
        ],
        1.86,
    );
    path(
        s,
        &[(398., -139.), (411., -141.), (418., -147.), (425., -153.)],
        1.56,
    );
    path(
        s,
        &[(401., -126.), (416., -124.), (423., -117.), (425., -96.)],
        1.6,
    );
    path(
        s,
        &[(399., -113.), (411., -116.), (416., -124.), (411., -141.)],
        1.4,
    );
}

fn plant(s: &mut Scene, p: Vec2, r: f32, shade: u32) {
    s.ball(xyz(p, height(p) + 0.38), vec3(r, 0.68, r * 1.12), shade);
}

pub(crate) fn garden(s: &mut Scene) {
    // The low stone inscription faces west across Dachuang Road.
    let center = pt(390.6, -126.3);
    let level = height(center);
    s.origin = xyz(center, level);
    s.yaw = std::f32::consts::FRAC_PI_2 - 0.045;
    s.cube(0., 0.24, 0., 22.4, 1.53, 0.72, 0xa5a8a1);
    s.cube(0., 1.026, 0., 22.53, 0.09, 0.84, 0xd2d0bd);
    s.cube(0., 0.508, 0.452, 16.9, 1.13, 0.202, 0xd6d5c9);
    s.oriented_wall(center, s.yaw, 22.45, 1.03);
    for j in 0..=8 {
        s.cube(
            (j as f32 - 4.) * 2.1,
            0.51,
            0.557,
            0.015,
            1.1,
            0.013,
            0x969793,
        );
    }
    s.lettering(
        "大学生创新创业园",
        vec3(0.025, 0.464, 0.585),
        13.82,
        1.18,
        0x88612b,
    );
    s.lettering(
        "大学生创新创业园",
        vec3(0., 0.49, 0.604),
        13.82,
        1.18,
        0xffdc75,
    );
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for i in -6..=6 {
        let p = center + pt(1.79 + 0.07 * i as f32, i as f32 * 1.58);
        s.ball(
            xyz(p, height(p) + 0.66),
            vec3(1.12, 0.91, 1.24),
            if i % 3 == 0 { 0x74892f } else { 0x416423 },
        );
    }
    for side in [-1., 1.] {
        for j in 0..4 {
            plant(
                s,
                center + pt(-1.2, side * (10.24 + j as f32 * 1.7)),
                1.05,
                if j == 2 { 0x78683b } else { 0x63373d },
            );
        }
    }
    for (i, (x, z)) in [
        (396., -145.),
        (396., -120.),
        (406., -132.),
        (415., -111.),
        (418., -138.),
        (405., -106.),
        (410., -121.),
    ]
    .into_iter()
    .enumerate()
    {
        s.origin.y = height(pt(x, z));
        s.scaled_tree(x, z, i as i32 + 1, if i == 2 { 1.25 } else { 0.83 });
    }
    s.origin = Vec3::ZERO;
    // Curved inner lawn and its two returns below the studios.
    for j in 0..24 {
        let section = |k: i32, r: f32| {
            pt(440., -188.)
                + pt(
                    (k as f32 * 0.099 + 0.383).cos(),
                    (k as f32 * 0.099 + 0.383).sin(),
                ) * r
        };
        paving(
            s,
            [
                section(j, 10.7),
                section(j + 1, 10.7),
                section(j + 1, 12.55),
                section(j, 12.55),
            ],
            0.046,
            STONE,
        );
        if j % 3 == 0 {
            plant(s, section(j, 9.33), 0.86, 0x56682f);
        }
    }
    for x in [424., 455.] {
        let edge = if x < 440. { 429. } else { 451. };
        path(s, &[(x, -197.), (x, -183.), (edge, -183.)], 1.9);
        s.origin.y = height(pt(x, -176.));
        s.tree(x, -176., 7);
        s.origin.y = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_strips_follow_both_ramps_without_gaps_or_double_cover() {
        let mut s = Scene::stage();
        paving(
            &mut s,
            [
                pt(372., -133.),
                pt(372., -121.),
                pt(510., -121.),
                pt(510., -133.),
            ],
            0.027,
            STONE,
        );
        let mut area = 0.;
        for m in &s.parts {
            for q in m.vertices.as_chunks::<4>().0 {
                let [a, b, c] = [q[0].position, q[1].position, q[2].position];
                let mid = (a + b + c) / 3.;
                assert!((mid.y - height(mid.xz()) - 0.027).abs() < 0.0001);
                area += (b - a).xz().perp_dot((c - a).xz()).abs() * 0.5;
            }
        }
        assert!((area - 138. * 12.).abs() < 0.01);
    }
    #[test]
    fn campus_road_remains_low_while_paths_gain_height_continuously() {
        for z in -197..-53 {
            let z = z as f32;
            let mut prev = 0.;
            for x in 0..=500 {
                let p = pt(375. + x as f32 * 0.25, z);
                let y = height(p);
                assert!((y - prev).abs() < 0.1, "{p:?}");
                prev = y;
            }
        }
        for (x, expected) in [(379., 0.), (399., LOWER), (445., UPPER)] {
            let p = pt(x, -126.);
            assert!((traversal::vehicle_ground(p) - expected).abs() < 0.001);
        }
    }
    #[test]
    fn park_fast_travel_lands_on_each_real_approach() {
        let mut g = Game::default();
        for i in zhiyuan::PARK {
            g.visit(i, true);
            let p = zhiyuan::PLACES[i].approach();
            assert_eq!(g.p, p);
            assert!(
                g.h > 0.1 && (g.h - traversal::vehicle_ground(p)).abs() < 0.001,
                "{i} {p:?} {}",
                g.h
            );
            g.dorm = Some(i);
            g.h += 2.;
            g.check_in();
            assert_eq!(g.dorm, Some(i));
            g.h -= 2.;
            g.check_in();
            assert_eq!(g.dorm, None);
        }
    }
}
