//! Physical cycle-lane separators. Extents and gaps are fitted to the game
//! junctions, not surveyed coordinates. See docs/SURVEY.md for the footage.
use super::*;

const WHITE: u32 = 0xe9edeb;
const RUBBER: u32 = 0x30343b;
const EDGE: f32 = 3.55;
pub(crate) const CYCLE: f32 = 4.45;
const HEIGHT: f32 = 0.96;
const BASE: f32 = 0.023;

// Leave the lab service lane, cross streets and roundabout approaches open.
pub(crate) fn runs(mut draw: impl FnMut(Vec2, Vec2)) {
    for side in [-1., 1.] {
        let z = 87. + side * EDGE;
        draw(pt(109., z), pt(180., z));
        draw(pt(196., z), pt(230., z));

        let x = 254. + side * EDGE;
        // The west verge also breaks at the service aprons beside the labs.
        draw(pt(x, 14.), pt(x, 55.));
        draw(pt(x, if side < 0. { -55. } else { -67. }), pt(x, 0.));
        draw(pt(x, -94.), pt(x, -81.));
        draw(pt(x, -174.), pt(x, if side < 0. { -122. } else { -108. }));
    }
    // Xiongchu: follow the inbound edge as the road splits around the
    // planted island. End on the straight, before the crossing at the circle.
    let hub = pt(359., -323.);
    let out = (GATE - hub).normalize();
    let at = |along, right| hub + out * along - out.perp() * right;
    let bend = at(79., 7.85);
    let straight = at(65., 12.37);
    draw(at(110., 6.48), bend);
    draw(bend, straight);
    draw(straight, at(47., 12.37));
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

fn rail(s: &mut Scene, a: Vec2, b: Vec2, shared_start: bool) {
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
        s.cube(x, 0.033, 0., 0.26, 0.066, 0.47, RUBBER);
        s.cube(x, 0.097, 0., 0.149, 0.08, 0.18, 0x414753);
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

pub(super) fn build(s: &mut Scene) {
    // A common foot at each bend keeps the two base plates from overlapping.
    let mut previous = None;
    runs(|a, b| {
        rail(s, a, b, previous == Some(a));
        previous = Some(b);
    });
    for (x, z) in [
        (109., 87.),
        (254. - EDGE, 56.),
        (254. + EDGE, 56.),
        (254. - EDGE, 13.),
        (254. - EDGE, 1.),
        (254. - EDGE, -175.),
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
        assert!(clear_segment(
            &scene.walls,
            pt(247., -115.),
            pt(254., -115.),
            0.7
        ));
        assert!(clear_segment(
            &scene.walls,
            pt(247., -67.),
            pt(254., -65.),
            0.7
        ));
        for z in [-182., -101., -74., 7., 60.] {
            assert!(
                clear_segment(&scene.walls, pt(249., z), pt(259., z), 0.72),
                "side street {z}"
            );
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
            track(pt(104., z), pt(235., z));
            let x = 254. + side * CYCLE;
            track(pt(x, -178.), pt(x, 60.));
        }
        let hub = pt(359., -323.);
        let axis = (GATE - hub).normalize();
        let at = |s, r| hub + axis * s - axis.perp() * r;
        for [a, b] in [
            [at(110., 7.65), at(79., 8.98)],
            [at(79., 8.98), at(65., 13.5)],
            [at(65., 13.5), at(42., 13.5)],
        ] {
            track(a, b);
        }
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
