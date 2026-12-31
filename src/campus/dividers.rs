//! Physical cycle-lane separators. Extents and gaps are fitted to the game
//! junctions, not surveyed coordinates. See docs/SURVEY.md for the footage.
use super::roads::{RAMP, entrance};
use super::*;

const WHITE: u32 = 0xe9edeb;
const RUBBER: u32 = 0x30343b;
const EDGE: f32 = 3.55;
// Relative widths traced from the kerbs, not including the footways.
// Keep the through lanes a constant width as the triangular island opens.
pub(super) const PAVED: f32 = 12.2;
pub(super) const SPLAY: f32 = 0.15;
pub(crate) const CYCLE: f32 = (EDGE + PAVED * 0.5) * 0.5;
pub(crate) fn spread(x: f32) -> f32 {
    (x - 196.).clamp(0., 36.) * SPLAY * ((260. - x) / 16.).clamp(0., 1.)
}
pub(super) fn flared(r: Road) -> bool {
    r.a.y == 87. && r.b.y == 87. && r.a.x >= 196. && r.b.x <= 254.
}
pub(super) fn avenue(s: &mut Scene) {
    road(s, pt(84., 87.), pt(196., 87.), PAVED);
    // Road also feeds ground classification, the overhead map and lane tests.
    // Inscribe short samples between the kerbs so the inset never
    // classifies raised paving as a driving lane.
    for x in 196..254 {
        let t = x as f32;
        s.roads.push(Road {
            a: pt(t, 87.),
            b: pt(t + 1., 87.),
            carriageway: true,
            width: PAVED + 2. * spread(t).min(spread(t + 1.)),
        });
    }
    for (a, b) in [(196., 232.), (232., 244.), (244., 254.)] {
        let at = |t, sign, extra| pt(t, 87. + sign * (PAVED * 0.5 + spread(t) + extra));
        for (extra, y, col) in [(2.2, 0.008, STONE), (0., 0.022, TAR)] {
            terraces::paving(
                s,
                [
                    at(a, -1., extra),
                    at(b, -1., extra),
                    at(b, 1., extra),
                    at(a, 1., extra),
                ],
                y,
                col,
            );
        }
        if a < 244. {
            for sign in [-1., 1.] {
                roads::marking(s, at(a, sign, -0.37), at(b, sign, -0.37), 0.125, LINE);
            }
        }
    }
}
// The white crossing is separated from the first feet and the two drums.
const CIRCLE_FOOT: f32 = roads::CIRCLE_ZEBRA + 7.;
const HEIGHT: f32 = 0.96;
const BASE: f32 = 0.023;

// Leave the lab service lane, cross streets and roundabout approaches open.
fn side_rails(mut draw: impl FnMut(Vec2, Vec2)) {
    for side in [-1., 1.] {
        let z = 87. + side * EDGE;
        draw(pt(109., z), pt(180., z));
        // Allow for the length of a car at the oblique entry to the bend.
        let turn = z + side * 0.29;
        draw(pt(196., turn), pt(230., turn + side * spread(230.)));
    }
    // Xiongchu: follow the inbound edge as the road splits around the
    // planted island. End on the straight, before the crossing at the circle.
    for pair in entrance::TRACK.windows(2) {
        draw(entrance::rail(pair[0]), entrance::rail(pair[1]));
    }
}

// Looking north: the break on the left comes first. The opposite
// railing continues across each turn. The hill path meets the footway
// behind the west rail, not a third junction across the motor lanes.
const WEST_GAP: (f32, f32) = (-73., -59.);
const EAST_GAP: (f32, f32) = (-108., -94.);
fn science_rails(mut draw: impl FnMut(Vec2, Vec2)) {
    for (x, (north, south)) in [(254. - EDGE, WEST_GAP), (254. + EDGE, EAST_GAP)] {
        draw(pt(x, 14.), pt(x, 55.));
        draw(pt(x, south), pt(x, 0.));
        draw(pt(x, CIRCLE_FOOT), pt(x, north));
    }
}

// The ramp separates opposing traffic, unlike the two cycle lanes above.
// Stop before the Dachuang junction, where the game road rejoins the surface.
fn median() -> impl Iterator<Item = [Vec2; 2]> {
    RAMP[1..=3].windows(2).map(|w| [w[0], w[1]])
}

pub(crate) fn runs(mut draw: impl FnMut(Vec2, Vec2)) {
    side_rails(&mut draw);
    science_rails(&mut draw);
    for [a, b] in median() {
        draw(a, b);
    }
}

pub(crate) fn westbound() -> impl Iterator<Item = Vec2> {
    (1..=3).rev().map(|i| {
        let axis = (RAMP[i + 1] - RAMP[i - 1]).normalize();
        RAMP[i] - axis.perp() * 2.25
    })
}

// The white loops are open wirework. Use a narrow ribbon around each bend
// and a second plane down each leg so the bars remain visible end-on.
fn bay(s: &mut Scene, x: f32, width: f32) {
    let step = (width - 0.08) / 9.;
    let r = step * 0.405;
    let spring = HEIGHT - r - 0.014;
    for j in -4..=4 {
        let mid = x + j as f32 * step;
        for side in [-1., 1.] {
            let p = vec3(mid + side * r, 0.154, 0.);
            let q = p.with_y(spring);
            for t in [Vec3::X, Vec3::Z] {
                let v = t * 0.012;
                s.face([p - v, p + v, q + v, q - v], c(WHITE));
            }
        }
        let arc = |i: i32, radius| {
            let (sin, cos) = (i as f32 * PI / 8.).sin_cos();
            vec3(mid + cos * radius, spring + sin * radius, 0.)
        };
        for i in 0..8 {
            s.face(
                [
                    arc(i, r - 0.012),
                    arc(i, r + 0.012),
                    arc(i + 1, r + 0.012),
                    arc(i + 1, r - 0.012),
                ],
                c(WHITE),
            );
            let v = Vec3::Z * 0.012;
            let (a, b) = (arc(i, r), arc(i + 1, r));
            s.face([a - v, a + v, b + v, b - v], c(WHITE));
        }
    }
    for y in [0.154, 0.682] {
        s.cube(x, y, 0., width, 0.031, 0.034, WHITE);
    }
}

fn rail(s: &mut Scene, a: Vec2, b: Vec2, shared_start: bool, median: bool) {
    let d = b - a;
    let length = d.length();
    let mid = (a + b) * 0.5;
    s.origin = xyz(mid, BASE);
    s.yaw = d.y.atan2(d.x);
    // One continuous contact, even at the joints. Do not turn the hundreds
    // of struts and low feet into separate obstacles for wheels.
    s.collider(vec3(0., HEIGHT * 0.5, 0.), vec3(length, HEIGHT, 0.12));
    if d.x == 0. || d.y == 0. {
        s.wall(mid.x, mid.y, d.x.abs().max(0.12), d.y.abs().max(0.12));
    } else {
        // Keep the axis-aligned navigation cells inside the narrow gate bend.
        let n = (length / 0.65).ceil() as usize;
        for i in 0..n {
            s.oriented_wall(
                a.lerp(b, (i as f32 + 0.5) / n as f32),
                s.yaw,
                length / n as f32,
                0.12,
            );
        }
    }
    let solids = s.solids.take();
    let count = (length / 3.08).round() as i32;
    let pitch = length / count as f32;
    for i in i32::from(shared_start)..=count {
        let x = i as f32 * pitch - length * 0.5;
        if median {
            s.cube(x, 0.042, 0., 0.47, 0.084, 0.38, 0xd49829);
            s.cube(x, 0.102, 0., 0.32, 0.046, 0.28, 0xeeb139);
        } else {
            s.cube(x, 0.033, 0., 0.26, 0.066, 0.47, RUBBER);
            s.cube(x, 0.097, 0., 0.149, 0.08, 0.18, 0x414753);
        }
        s.cube(x, 0.52, 0., 0.068, 0.83, 0.068, WHITE);
        s.cube(x, 0.94, 0., 0.078, 0.032, 0.078, 0xbec6c8);
        if i > 0 {
            bay(s, x - pitch * 0.5, pitch);
        }
    }
    s.solids = solids;
}

fn marker(s: &mut Scene, p: Vec2, drum: bool) {
    s.origin = xyz(p, BASE);
    s.yaw = 0.;
    let (width, height) = if drum { (0.46, 0.76) } else { (0.26, 0.69) };
    s.wall(p.x, p.y, width, width);
    s.collider(Vec3::Y * height * 0.5, vec3(width, height, width));
    let solids = s.solids.take();
    let mut band = |from, to, r, color| {
        s.rod(Vec3::Y * from, Vec3::Y * to, r, r, color, 10);
    };
    if drum {
        band(0., 0.06, 0.25, RUBBER);
        band(0.06, height, 0.23, 0xf5a51e);
        // The red chevrons wrap around the white belt on the drum.
        // Angle each successive ring so the colours share vertices and
        // never intersect the curved wall, even from a grazing angle.
        // Point into the motor lane from the edge and right at the median.
        let direction = if p.x > 254. { -1. } else { 1. };
        for i in 0..32 {
            let point = |j: i32, row: i32, sign: f32| {
                let (sin, cos) =
                    ((j as f32 - 1.5 + direction * (2. - row as f32)) * PI / 16.).sin_cos();
                vec3(0.242 * sin, 0.398 + 0.0535 * row as f32 * sign, 0.242 * cos)
            };
            let color = if i % 8 < 3 { 0xd63a31 } else { WHITE };
            for sign in [-1., 1.] {
                for row in 0..4 {
                    s.face(
                        [
                            point(i, row, sign),
                            point(i + 1, row, sign),
                            point(i + 1, row + 1, sign),
                            point(i, row + 1, sign),
                        ],
                        c(color),
                    );
                }
            }
        }
        s.oval(0., height, 0., 0.232, 0.232, 0xffb330);
    } else {
        band(0., 0.06, 0.18, RUBBER);
        // Alternating sloping reflective bands share their edges.
        band(0.61, height, 0.087, RUBBER);
        for i in 0..10 {
            let point = |j: i32, row: i32| {
                let (sin, cos) = (j as f32 * TAU / 10.).sin_cos();
                let h =
                    0.06 + row as f32 * 0.092 + if row == 0 || row == 6 { 0. } else { 0.05 * cos };
                vec3(0.087 * sin, h, 0.087 * cos)
            };
            for j in 0..6 {
                s.face(
                    [
                        point(i, j),
                        point(i + 1, j),
                        point(i + 1, j + 1),
                        point(i, j + 1),
                    ],
                    c(if j % 2 == 0 { 0xd83433 } else { WHITE }),
                );
            }
        }
        s.oval(0., height, 0., 0.087, 0.087, RUBBER);
    }
    s.solids = solids;
}

// At the end of the hatching the two kerbs enclose a widening planted island.
pub(crate) const BED: [Vec2; 2] = [Vec2::new(202., 87.), Vec2::new(232., 87.)];
fn planted_strip(s: &mut Scene) {
    let [a, b] = BED;
    let radius = |x| spread(x) - 0.30;
    let at = |x, side| pt(x, 87. + side * radius(x));
    let corners = [at(a.x, -1.), at(b.x, -1.), at(b.x, 1.), at(a.x, 1.)];
    s.face(corners.map(|q| xyz(q, 0.175)), c(0x748442));
    for j in 0..4 {
        let p = corners[j];
        let q = corners[(j + 1) % 4];
        s.face(
            [xyz(p, 0.02), xyz(q, 0.02), xyz(q, 0.175), xyz(p, 0.175)],
            c(0xb6b2a4),
        );
        strip(s, p, q, 0.19, 0.18, 0xd4ceba);
    }
    for j in 0..30 {
        let x = a.x + j as f32 + 0.5;
        let d = radius(x) * 2.;
        s.wall(x, 87., 1., d);
        s.collider(vec3(x, 0.42, 87.), vec3(1., 0.81, d));
    }
    let solids = s.solids.take();
    for j in 0..24 {
        let x = a.x + 0.75 + j as f32 * 1.23;
        let h = 0.45 + 0.07 * (j as f32 * 1.7).sin();
        let n = (radius(x) / 0.82).ceil() as i32;
        for k in 0..n {
            let z = 87. + (radius(x) - 0.38) * ((2 * k + 1) as f32 / n as f32 - 1.);
            s.clipped_crown(
                vec3(x, 0.49, z),
                vec3(1., h, 0.71),
                [0x566631, 0x647535, 0x526533][(j + k) as usize % 3],
            );
        }
    }
    s.solids = solids;
    let tip = a - Vec2::X * 6.;
    for sign in [-1., 1.] {
        let bend = a + Vec2::Y * sign * spread(a.x);
        roads::marking(s, tip, bend, 0.104, 0xe5b34f);
        roads::marking(s, bend, b + Vec2::Y * sign * spread(b.x), 0.11, WHITE);
    }
    for i in 1..=6 {
        let q = tip + Vec2::X * i as f32;
        let arm = pt(0.33, SPLAY * 0.94) * i as f32;
        roads::marking(
            s,
            q - pt(arm.x * 0.5, arm.y),
            q + pt(arm.x * 0.5, arm.y),
            0.102,
            0xe5b34f,
        );
    }
    // Turn arrow in the eastbound motor lane, before the zebra.
    let elbow = pt(224., 88.91 + spread(224.));
    roads::marking(s, elbow - pt(1., SPLAY) * 3.45, elbow, 0.22, WHITE);
    let head = elbow + pt(0.42, -0.76);
    roads::marking(s, elbow, head, 0.23, WHITE);
    for sign in [-1., 1.] {
        roads::marking(s, head, head + pt(sign * 0.49, 0.54), 0.21, WHITE);
    }
    marker(s, b + Vec2::X * 0.65, true);
}

pub(super) fn build(s: &mut Scene) {
    // A common foot at each bend keeps the two base plates from overlapping.
    let mut previous = None;
    side_rails(|a, b| {
        rail(s, a, b, previous == Some(a), false);
        previous = Some(b);
    });
    science_rails(|a, b| {
        // The red surface belongs to the cycle strip only. Use the same
        // interruptions as the physical separators at side roads.
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        let n = Vec2::X * (a.x - 254.).signum();
        let dx = n * (CYCLE - EDGE);
        strip(
            s,
            a + dx,
            b + dx,
            PAVED * 0.5 - EDGE - 0.25,
            0.033,
            0xa06b64,
        );
        roads::marking(s, a, b, 0.13, WHITE);
        rail(s, a, b, false, false);
    });
    // Two slim striped end posts visible from the northbound lane.
    // Keep the shared rail contact rather than adding a bollard in the gap.
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    let solids = s.solids.take();
    for (x, z) in [(254. - EDGE, WEST_GAP.0), (254. + EDGE, EAST_GAP.1)] {
        for i in 0..7 {
            let col = if i % 2 == 0 { 0xf1bf36 } else { RUBBER };
            s.cube(x, 0.26 + i as f32 * 0.09, z, 0.095, 0.09, 0.095, col);
        }
    }
    s.solids = solids;
    // The solid line continues beyond the last black foot to the zebra.
    roads::marking(s, entrance::rail(49.), entrance::rail(82.), 0.14, WHITE);
    for (i, [a, b]) in median().enumerate() {
        rail(s, a, b, i != 0, true);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        let edge = (b - a).normalize().perp() * 4.16;
        for offset in [-edge, edge] {
            roads::marking(s, a + offset, b + offset, 0.13, WHITE);
        }
    }
    let axis = (RAMP[2] - RAMP[1]).normalize();
    let diamond = RAMP[1] + axis * 12. - axis.perp() * 2.25;
    for u in [-1., 1.] {
        for v in [-1., 1.] {
            roads::marking(
                s,
                diamond + axis * u * 1.46,
                diamond + axis.perp() * v * 0.55,
                0.13,
                WHITE,
            );
        }
    }
    planted_strip(s);
    for (x, z) in [
        (109., 87.),
        (254. - EDGE, 56.),
        (254. + EDGE, 56.),
        (254. - EDGE, 13.),
        (254. - EDGE, 1.),
        (254. - EDGE, CIRCLE_FOOT - 1.),
        (254. + EDGE, CIRCLE_FOOT - 1.),
    ] {
        marker(s, pt(x, z), true);
    }
    for i in 0..9 {
        marker(s, pt(116. + i as f32 * 7., 87.), false);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_branch_keeps_its_width_and_rider_clearance_through_the_split() {
        let s = world();
        for i in 0..=36 {
            let x = 196. + i as f32;
            let r = s.roads.iter().find(|r| flared(**r) && r.a.x == x).unwrap();
            assert!((r.width - 2. * spread(x) - PAVED).abs() < 0.01);
            for sign in [-1., 1.] {
                let center = pt(x, 87. + sign * (spread(x) + CYCLE));
                assert!(clear(&s.walls, center, 0.69));
                assert!(on_road(&s, center) && grade(center) < 0.003);
            }
        }
        for z in [78.55, 95.45] {
            assert!(street::ground(pt(234., z)) > 0.05);
        }
        assert_eq!(street::ground(pt(234., 87.)), 0.);
    }

    #[test]
    fn physical_rows_match_navigation_and_leave_crossings_and_side_streets_open() {
        let scene = world();
        runs(|a, b| {
            for t in [0.05, 0.5, 0.95] {
                let p = a.lerp(b, t);
                assert!(!clear(&scene.walls, p, 0.1), "missing map segment {p:?}");
                assert!(
                    scene
                        .contact_candidates(p)
                        .any(|v| v.overlaps(p, 0.08, 0.24, 0.84)),
                    "missing contact {p:?}"
                );
            }
        });
        for (p, d) in crosswalks() {
            if p == pt(254., 7.) || p == pt(254., 74.) || p == pt(98., 87.) {
                assert!(
                    clear_segment(&scene.walls, p - d, p + d, 0.42),
                    "zebra {p:?}"
                );
            }
        }
        // Both approaches remain open across the full vehicle lane,
        // but a turn must not pass through the opposite cycle separator.
        for (side, center) in [(-1., -66.8), (1., -101.)] {
            for z in [center - 3., center, center + 3.] {
                for sign in [side, -side] {
                    let p = pt(254. + sign * EDGE, z);
                    assert_eq!(
                        clear_segment(&scene.walls, pt(254., z), pt(254. + sign * 7., z), 0.9),
                        side == sign
                    );
                    assert_eq!(
                        scene
                            .contact_candidates(p)
                            .any(|v| v.overlaps(p, 0.42, 0.1, 0.85)),
                        side != sign
                    );
                }
            }
        }
        assert!(clear_segment(
            &scene.walls,
            pt(247., -67.),
            pt(254., -65.),
            0.7
        ));
        assert!(clear_segment(
            &scene.walls,
            pt(245., -115.),
            pt(249., -115.),
            0.7
        ));
        assert!(!clear_segment(
            &scene.walls,
            pt(247., -115.),
            pt(254., -115.),
            0.7
        ));
        for z in [-182., 7., 60.] {
            assert!(
                clear_segment(&scene.walls, pt(249., z), pt(259., z), 0.72),
                "side street {z}"
            );
        }
        assert!(!clear_segment(
            &scene.walls,
            pt(214., 85.),
            pt(214., 89.),
            0.38
        ));
        for side in [-1., 1.] {
            let z = 87. + side * 1.77;
            for [x, y] in [[194., 196.], [196., 232.], [232., 233.]] {
                assert!(clear_segment(
                    &scene.walls,
                    pt(x, z + side * spread(x)),
                    pt(y, z + side * spread(y)),
                    1.5
                ));
            }
        }
        for x in [98., 188., 240.] {
            assert!(
                clear_segment(&scene.walls, pt(x, 82.), pt(x, 92.), 0.72),
                "side street {x}"
            );
        }
        let start = pt(254. + CYCLE, -33.);
        let end = pt(254. - CYCLE, -33.);
        let path = route(&scene.walls, start, end, 0.38);
        assert!(path.len() > 2 && path.last() == Some(&end));
        assert!(
            path.windows(2)
                .all(|e| clear_segment(&scene.walls, e[0], e[1], 0.38)),
            "{path:?}"
        );
    }

    #[test]
    fn roundabout_crossings_and_both_ramp_lanes_stay_open() {
        let scene = world();
        for p in [
            pt(239., 87.),
            pt(254., -172.5),
            pt(272., -231.86),
            pt(279.6, -199.4),
            pt(387.1992, -359.443),
            pt(323.79535, -355.6287),
            pt(188., 96.),
            pt(188., 285.),
            pt(84., 74.),
        ] {
            let (_, d) = crosswalks().find(|&(q, _)| q == p).unwrap();
            for step in -10..=10 {
                let shift = step as f32 * 0.25;
                let q = p + d.normalize().perp() * shift;
                assert!(
                    clear_segment(&scene.walls, q - d, q + d, 0.42),
                    "crossing {q:?}"
                );
            }
        }
        for [a, b] in median() {
            let road = (b - a).normalize().perp();
            for sign in [-1., 1.] {
                let offset = road * sign * 2.25;
                assert!(clear_segment(&scene.walls, a + offset, b + offset, 1.1));
            }
            let p = (a + b) * 0.5;
            assert!(!clear_segment(&scene.walls, p - road, p + road, 0.37));
        }
        assert!(clear_segment(
            &scene.walls,
            pt(369., -217.),
            pt(373., -207.),
            1.1
        ));
    }

    #[test]
    fn red_cycle_surface_stops_at_the_rail_openings() {
        let mut scene = Scene::default();
        build(&mut scene);
        let red: [u8; 4] = c(0xa06b64).into();
        let strips: Vec<_> = scene
            .parts
            .iter()
            .flat_map(|m| m.vertices.as_chunks::<4>().0)
            .filter(|q| q[0].color == red)
            .collect();
        assert_eq!(strips.len(), 6);
        assert!(strips.iter().all(|q| q[0].normal.w == 3.25));
        for x in [254. - CYCLE, 254. + CYCLE] {
            let covered = |z: f32| {
                strips.iter().any(|q| {
                    let a = q[0].position;
                    let b = q[2].position;
                    ((a.x + b.x) * 0.5 - x).abs() < 0.01 && (a.z..=b.z).contains(&z)
                })
            };
            assert!(covered(-33.) && covered(-115.) && covered(-85.));
            assert_eq!(covered(-66.), x > 254.);
            assert_eq!(covered(-101.), x < 254.);
            assert!(!covered(7.) && !covered(roads::CIRCLE_ZEBRA));
        }
    }

    #[test]
    fn south_arm_has_a_clear_run_from_the_stripes_to_the_end_drums() {
        let scene = world();
        for x in [254. - EDGE, 254. + EDGE] {
            assert!(clear_segment(
                &scene.walls,
                pt(x, -177.),
                pt(x, -167.5),
                0.53
            ));
            assert!(!clear(&scene.walls, pt(x, -164.), 0.12));
        }
    }
    #[test]
    fn protected_tracks_fit_a_rider_on_both_sides_and_inside_the_gate() {
        let scene = world();
        let track = |a: Vec2, b: Vec2| {
            for i in 0..=100 {
                let p = a.lerp(b, i as f32 / 100.);
                assert!(
                    on_road(&scene, p) && clear(&scene.walls, p, 0.37),
                    "inset {p:?}"
                );
                assert!(
                    !scene
                        .contact_candidates(p)
                        .any(|v| v.overlaps(p, 0.37, 0.11, 1.83)),
                    "rider {p:?}"
                );
            }
        };
        for side in [-1., 1.] {
            let z = 87. + side * CYCLE;
            for [x, y] in [[104., 196.], [196., 232.], [232., 235.]] {
                let at = |t| pt(t, z + side * spread(t));
                track(at(x), at(y));
            }
            let x = 254. + side * CYCLE;
            track(pt(x, -178.), pt(x, 60.));
        }
        let axis = (GATE - entrance::HUB).normalize();
        let rider = |d| entrance::rail(d) - axis.perp() * 1.21;
        for pair in entrance::TRACK.windows(2) {
            track(rider(pair[0]), rider(pair[1]));
        }
        track(rider(53.), rider(42.));
    }

    #[test]
    fn walkers_bikes_and_cars_stop_at_the_loops_but_pass_the_opening() {
        let scene = world();
        for mode in [PlayMode::Daily, PlayMode::Sightseeing, PlayMode::Invasion] {
            for (bike, driving) in [(false, false), (true, false), (false, true)] {
                for (z, opening) in [(-33., false), (7., true)] {
                    let mut g = Game {
                        mode,
                        bike,
                        driving,
                        p: pt(254., z),
                        face: PI * 0.5,
                        ..Default::default()
                    };
                    for _ in 0..70 {
                        g.nearby_solids(&scene);
                        if bike || driving {
                            g.velocity = Vec2::X * 16.;
                            g.vehicle_step(1. / 60.);
                        } else {
                            g.velocity = Vec2::X * 4.5;
                            g.foot_step(1. / 60., false, false);
                        }
                        if g.p.x >= 258.7 {
                            break;
                        }
                    }
                    if opening {
                        assert!(g.p.x >= 258.7, "blocked at {:?}", g.p);
                    } else {
                        assert!(
                            g.p.x > 254.3 && g.p.x < 254. + EDGE,
                            "missed rail at {:?}",
                            g.p
                        );
                    }
                }
            }
        }
    }
}
