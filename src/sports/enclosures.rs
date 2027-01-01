//! Surveyed court footprints and track geometry. One set of spans feeds
//! the metalwork, walking/vehicle solids, route planner and both map scales.
use super::*;

pub(crate) const ZHI: [(f32, f32, i32); 3] =
    [(-315., -202., 3), (-315., -170., 3), (-324., -138., 4)];
const BEND: f32 = 41.5;
const OUTER: f32 = 47.5;
const NET: u32 = 0x246356;
const FRAME: u32 = 0x164c46;
const TRIM: u32 = 0xb5d7bd;
const PATH: f32 = 2.65;

fn zhi(mut span: impl FnMut(Vec2, Vec2)) {
    let (x, z, n) = ZHI[0];
    let (u, v, m) = ZHI[2];
    let left = x - 9. * n as f32;
    let right = x + 9. * n as f32;
    let step = u - 9. * m as f32;
    let top = z - 16.;
    let bottom = v + 16.;
    // The third row has one extra court on the west. No internal walls.
    for side in [-1., 1.] {
        span(pt(x + side * PATH, top), pt(x + side * 27., top));
        span(pt(u + side * PATH, bottom), pt(u + side * 36., bottom));
    }
    span(pt(left, top), pt(left, ZHI[1].1 - PATH));
    span(pt(left, ZHI[1].1 + PATH), pt(left, v - 16.));
    span(pt(left, v - 16.), pt(step, v - 16.));
    span(pt(step, v - 16.), pt(step, bottom));
    span(pt(right, top), pt(right, ZHI[1].1 - PATH));
    span(pt(right, ZHI[1].1 + PATH), pt(right, bottom));
}

// Start and finish every curve at the exact gate jamb, rather than
// dropping a whole panel when just its midpoint is inside the opening.
fn oval(end: f32, r: f32, gap: f32, mut span: impl FnMut(Vec2, Vec2)) {
    let sweep = (gap / r).acos();
    for side in [-1., 1.] {
        for sign in [-1., 1.] {
            span(pt(side * r, sign * gap), pt(side * r, sign * end));
            let point = |i| {
                let a = sweep * i as f32 / 18.;
                pt(side * r * a.cos(), sign * (end + r * a.sin()))
            };
            for i in 0..18 {
                span(point(i), point(i + 1));
            }
        }
    }
}

// In the aerial footage the blue apron runs directly to the tennis
// enclosure. Its east panels already supply both collision and map lines.
fn hui_track(mut span: impl FnMut(Vec2, Vec2)) {
    let point = |x, z| life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(pt(x, z));
    let north = point(0., -89.);
    // The hedge-lined walk leads through the west edge of the blue apron.
    // The north fence of the first tennis row remains separate.
    for (a, b) in [
        (hui::TOP, hui::NORTH_WALK + hui::GATE_HALF),
        (hui::NORTH_WALK - hui::GATE_HALF, hui::ROOF_EDGE),
    ] {
        span(point(hui::APRON, a), point(hui::APRON, b));
    }
    let west = point(hui::EAST, hui::ROOF_TOP);
    let corner = point(hui::EAST, -74.);
    let straight = pt(corner.x, north.y);
    let lines = [
        [west, corner, straight, north - pt(3.5, 0.)],
        [
            north + pt(3.5, 0.),
            north + pt(18., 0.),
            point(35., -79.),
            point(OUTER, -56.),
        ],
        [
            point(hui::EAST, hui::TOP + 3. * hui::ROW),
            point(-35., 79.),
            point(-17., 89.),
            point(-3.5, 89.),
        ],
        [
            point(OUTER, 56.),
            point(35., 79.),
            point(17., 89.),
            point(3.5, 89.),
        ],
    ];
    for line in lines {
        for ab in line.windows(2) {
            span(ab[0], ab[1]);
        }
    }
    for sign in [-1., 1.] {
        span(point(OUTER, sign * 3.5), point(OUTER, sign * 56.));
    }
}

fn stadium(mut span: impl FnMut(Vec2, Vec2)) {
    oval(field::END, field::RAIL, 3.5, |a, b| {
        span(landmarks::track(a), landmarks::track(b))
    });
}

#[derive(Clone, Copy, PartialEq)]
enum Fence {
    Stadium,
    Basketball,
    Tennis,
    Track,
}

fn panel(s: &mut Scene, a: Vec2, b: Vec2, style: Fence) {
    let delta = b - a;
    let len = delta.length();
    // Only the main stadium has a low guard along the inner concourse.
    let (height, base, post, mesh, pitch) = match style {
        Fence::Stadium => (1.5, 0.16, FRAME, NET, 3.7),
        Fence::Basketball => (4., 0.21, 0x20383a, 0x415452, 3.18),
        Fence::Tennis => (4.35, 0.29, 0x48625e, 0x637776, 3.4),
        Fence::Track => (3.25, 0.15, 0x34524b, 0x586e65, 3.55),
    };
    s.origin = xyz(a.lerp(b, 0.5), 0.);
    s.yaw = delta.y.atan2(delta.x);
    let depth = if style == Fence::Stadium { 0.14 } else { 0.224 };
    s.oriented_wall(s.origin.xz(), s.yaw, len, depth);
    s.collider(Vec3::Y * (height * 0.5), vec3(len, height, depth));
    let saved = s.solids.take();
    let bays = (len / pitch).ceil() as usize;
    let width = len / bays as f32;
    let half = len * 0.5;
    let wire =
        |s: &mut Scene, p: Vec3, q: Vec3, d: Vec3| s.face([p - d, p + d, q + d, q - d], c(mesh));
    if style == Fence::Stadium {
        for j in 0..=bays {
            let x = j as f32 * width - half;
            s.cube(x, 0.12, 0., 0.23, 0.24, 0.23, 0xb6b3a5);
            s.cube(x, height * 0.5, 0., 0.105, height + 0.04, 0.105, FRAME);
            s.cube(x, height + 0.04, 0., 0.135, 0.08, 0.135, TRIM);
        }
        for y in [0.16, height * 0.51, height - 0.045] {
            s.cube(0., y, 0., len, 0.073, 0.082, FRAME);
        }
        let n = (len / 0.17).ceil() as usize;
        for i in 1..n {
            let x = len * i as f32 / n as f32 - half;
            wire(
                s,
                vec3(x, 0.16, 0.),
                vec3(x, height - 0.045, 0.),
                Vec3::X * 0.017,
            );
        }
    } else {
        // A shallow continuous kerb with a gap below the lower pipe.
        let curb = base - 0.063;
        let (lower, cap) = match style {
            Fence::Tennis => (0x326653, 0x658275),
            Fence::Track => (0x365349, 0x587367),
            _ => (0xa7a59c, 0xcbc9bc),
        };
        s.cube(0., curb * 0.5, 0., len, curb, depth, lower);
        s.cube(0., curb, 0., len, 0.024, depth + 0.02, cap);
        let mid = base + (height - base) * 0.5;
        for j in 0..=bays {
            let x = j as f32 * width - half;
            let r = if j == 0 || j == bays { 0.056 } else { 0.041 };
            s.rod(
                vec3(x, curb, 0.),
                vec3(x, height + 0.035, 0.),
                r,
                r,
                post,
                7,
            );
            for y in [base, mid, height - 0.04] {
                s.cube(x, y, 0., r * 2.32, 0.076, r * 2.32, post);
            }
        }
        for y in [base, mid, height - 0.04] {
            s.rod(vec3(-half, y, 0.), vec3(half, y, 0.), 0.03, 0.03, post, 6);
        }
        // Clip fine diagonals to the frame. The mesh is open from either side,
        // including in reflections and the low-detail renderer.
        let mut offset = -half - height + base;
        while offset < half {
            let lo = (-half - offset).max(base);
            let hi = (half - offset).min(height - 0.04);
            if hi > lo {
                for k in [-1., 1.] {
                    let point = |y| vec3(k * (offset + y), y, 0.);
                    wire(s, point(lo), point(hi), vec3(0.0021, -k * 0.0021, 0.));
                }
            }
            offset += 0.105;
        }
    }
    s.solids = saved;
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

// The two tournament views show flush slotted channels in the blue
// aprons and green poles with paired rectangular lights beside them.
// Only repeat along the dividers shared by the three long columns.
fn zhi_aisles(s: &mut Scene) {
    let grating = |s: &mut Scene, a: Vec2, b: Vec2, y: f32| {
        let n = ((b - a).length() / 0.23).round() as i32;
        let step = (b - a) / n as f32;
        let side = step.normalize().perp();
        let strip = |s: &mut Scene, p: Vec2, q: Vec2, w: f32, h: f32, col: u32| {
            let u = side * w;
            s.face([p - u, q - u, q + u, p + u].map(|v| xyz(v, h)), c(col));
        };
        strip(s, a, b, 0.125, y, 0x374450);
        for i in 0..n {
            let p = a + step * i as f32;
            strip(s, p, p + step * 0.24, 0.119, y + 0.001, 0x829095);
        }
    };
    let (cx, cz, _) = ZHI[1];
    for z in [cz - 16., cz + 16.] {
        grating(s, pt(cx - 27., z), pt(cx + 27., z), 0.026);
    }
    for x in [cx - 9., cx + 9.] {
        grating(s, pt(x, cz - 48.), pt(x, cz + 48.), 0.03);
        for z in [cz - 16., cz + 16.] {
            for side in [-1., 1.] {
                let p = vec3(x + side * 0.48, 0., z + side * 2.4);
                s.wall(p.x, p.z, 0.21, 0.21);
                let top = p + Vec3::Y * 7.55;
                s.rod(p, top, 0.102, 0.061, NET, 8);
                s.cube(p.x, 7.51, p.z, 1.04, 0.067, 0.086, FRAME);
                for sign in [-1., 1.] {
                    let d = vec3(sign * 0.8, -0.6, 0.);
                    let head = top + Vec3::X * (sign * 0.46);
                    let u = vec3(sign * 0.12, 0.16, 0.);
                    let v = Vec3::Z * 0.29;
                    let face =
                        |o: Vec3, u: Vec3, v: Vec3| [o - u - v, o + u - v, o + u + v, o - u + v];
                    let front = face(head, u, v);
                    let back = face(head - d * 0.095, u, v);
                    for j in 0..4 {
                        let k = (j + 1) % 4;
                        s.face([front[j], front[k], back[k], back[j]], c(FRAME));
                    }
                    s.face(back, c(0x374151));
                    s.face(front, c(0x242e37));
                    s.face(face(head + d * 0.008, u * 0.79, v * 0.86), c(0xe2e6db));
                }
            }
        }
    }
}

// Standard equipment proportions used only for the model: the existing
// center and almost identical outer radius are retained. No contact or
// collision rule depends on the decorative rim/net.
const RIM_RADIUS: f32 = 0.235;
const RIM_TUBE: f32 = 0.009;
const NET_LENGTH: f32 = 0.42;
const NET_LOOPS: usize = 12;

fn ring_point(center: Vec3, i: usize, j: usize) -> (Vec3, Vec3) {
    let a = i as f32 * TAU / 18.;
    let b = j as f32 * TAU / 4.;
    let radial = vec3(a.sin(), 0., a.cos());
    let normal = radial * b.cos() + Vec3::Y * b.sin();
    (center + radial * RIM_RADIUS + normal * RIM_TUBE, normal)
}

fn hoop_rim(s: &mut Scene, center: Vec3) {
    // A continuous ring with shared coordinates and smooth outward normals,
    // not separate straight rods whose joints pinch at the twelve corners.
    for i in 0..18 {
        for j in 0..4 {
            let corners = [
                ring_point(center, i, j),
                ring_point(center, i + 1, j),
                ring_point(center, i + 1, j + 1),
                ring_point(center, i, j + 1),
            ];
            s.emit_quad(
                corners.map(|v| v.0),
                c(0xeb5626),
                geometry::surface(0xeb5626),
                corners.map(|v| v.1),
            );
        }
    }
}

fn net_point(center: Vec3, row: usize, i: usize) -> Vec3 {
    let (radius, down, offset) = match row {
        0 => (RIM_RADIUS, RIM_TUBE, 0.),
        1 => (0.185, 0.21, 0.5),
        _ => (0.139, NET_LENGTH, 0.),
    };
    let a = (i as f32 + offset) * TAU / NET_LOOPS as f32;
    center + vec3(radius * a.sin(), -down, radius * a.cos())
}

fn net_segments(center: Vec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    (0..NET_LOOPS).flat_map(move |i| {
        let j = (i + 1) % NET_LOOPS;
        let k = (i + NET_LOOPS - 1) % NET_LOOPS;
        let top = net_point(center, 0, i);
        let mid = net_point(center, 1, i);
        [
            (top, mid),
            (top, net_point(center, 1, k)),
            (mid, net_point(center, 2, i)),
            (mid, net_point(center, 2, j)),
        ]
    })
}

fn hoop_net(s: &mut Scene, center: Vec3) {
    // Radially oriented narrow ribbons preserve the previous 48-quads
    // net budget, but depict interlaced diamonds rather than loose spokes.
    for (a, b) in net_segments(center) {
        let radial = xyz(((a + b) * 0.5 - center).xz().normalize_or_zero(), 0.);
        let across = radial
            .cross((b - a).normalize_or_zero())
            .normalize_or_zero()
            * 0.0035;
        s.face(
            [a - across, b - across, b + across, a + across],
            c(0xf4f0e3),
        );
    }
}

pub(crate) fn hoop(s: &mut Scene, x: f32, z: f32, side: f32) {
    let board = z + side * 12.8;
    // Paint the two arcs on the playing side of the baseline.
    for (arc_z, radius) in [(12.43, 6.75), (8.2, 1.8)] {
        let edge = |i, d| {
            let a = i as f32 * PI / 24.;
            vec3(x + a.cos() * d, 0.036, z + side * (arc_z - a.sin() * d))
        };
        for i in 0..24 {
            s.face(
                [
                    edge(i, radius - 0.049),
                    edge(i, radius + 0.049),
                    edge(i + 1, radius + 0.049),
                    edge(i + 1, radius - 0.049),
                ],
                c(0xf1f2e8),
            );
        }
    }
    for k in [-1., 1.] {
        s.floor(
            x + k * 6.75,
            z + side * 13.215,
            0.097,
            1.57,
            0.036,
            0xf1f2e8,
        );
    }
    let back = z + side * 14.25;
    let green = 0x218467;
    s.cube(x, 0.32, back, 1.04, 0.64, 1.29, green);
    s.cube(x, 1.73, back, 0.28, 2.94, 0.3, green);
    s.rod(
        vec3(x, 3.16, back),
        vec3(x, 3.43, board),
        0.103,
        0.103,
        green,
        6,
    );
    for k in [-1., 1.] {
        s.rod(
            vec3(x, 2.68, back),
            vec3(x + k * 0.74, 3.31, board),
            0.037,
            0.037,
            green,
            5,
        );
        s.cube(x + k * 0.895, 3.35, board, 0.055, 1.2, 0.094, green);
        s.cube(x, 3.35 + k * 0.57, board, 1.85, 0.06, 0.094, green);
    }
    s.cube(x, 3.35, board, 1.79, 1.10, 0.075, GLASS);
    for k in [-1., 1.] {
        s.cube(
            x + k * 0.29,
            3.3,
            board - side * 0.073,
            0.03,
            0.46,
            0.018,
            0xf7f4ea,
        );
        s.cube(
            x,
            3.3 + k * 0.222,
            board - side * 0.073,
            0.61,
            0.03,
            0.018,
            0xf7f4ea,
        );
    }
    let centre = vec3(x, 3.05, board - side * 0.4);
    s.cube(x, 3.05, board - side * 0.156, 0.15, 0.056, 0.2, 0xda532e);
    hoop_rim(s, centre);
    hoop_net(s, centre);
}
pub(super) fn stadium_rail(s: &mut Scene) {
    oval(field::END, field::RAIL, 3.5, |a, b| {
        panel(s, a, b, Fence::Stadium)
    });
}
pub(crate) fn build(s: &mut Scene) {
    hui::build(s);
    zhi_aisles(s);
    zhi(|a, b| panel(s, a, b, Fence::Basketball));
    hui::south_fence(|a, b| panel(s, a, b, Fence::Basketball));
    hui::tennis_fence(|a, b| panel(s, a, b, Fence::Tennis));
    hui_track(|a, b| panel(s, a, b, Fence::Track));
}

fn line(mid: Vec2, k: f32) -> impl FnMut(Vec2, Vec2) {
    move |a, b| {
        let p = mid + a * k;
        let q = mid + b * k;
        draw_line(p.x, p.y, q.x, q.y, (0.84 * k).clamp(0.9, 2.), c(FRAME));
    }
}
pub(crate) fn zhi_map(mid: Vec2, k: f32) {
    for (x, z, n) in ZHI {
        for i in 0..n {
            let p = mid + pt(x + (i as f32 - (n - 1) as f32 * 0.5) * 18., z) * k;
            draw_rectangle(p.x - 9. * k, p.y - 16. * k, 18. * k, 32. * k, c(0x52837c));
            draw_rectangle_lines(
                p.x - 7.5 * k,
                p.y - 14. * k,
                15. * k,
                28. * k,
                (0.4 * k).max(0.52),
                c(TRIM),
            );
        }
    }
    zhi(line(mid, k));
}
pub(crate) fn map(mid: Vec2, k: f32) {
    zhi_map(mid, k);
    hui::map(mid, k);
    hui::south_fence(line(mid, k));
    hui::tennis_fence(line(mid, k));
    let d = Vec2::from_angle(life::FIELD_ANGLE).perp() * BEND;
    let p = mid + (life::FIELD - d) * k;
    let q = mid + (life::FIELD + d) * k;
    for (r, n) in [(45., 0xb86854), (39., 0x5b8a67)] {
        draw_line(p.x, p.y, q.x, q.y, 2. * r * k, c(n));
        for t in [p, q] {
            draw_circle(t.x, t.y, r * k, c(n));
        }
    }
    hui_track(line(mid, k));
    stadium(line(mid, k));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn track_walk_has_one_shared_edge_with_the_tennis_courts() {
        let point = |x, z| life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(pt(x, z));
        let s = world();
        let mut spans = vec![];
        hui_track(|a, b| spans.push((a, b)));
        hui::tennis_fence(|a, b| spans.push((a, b)));
        for (z, expected) in [(-18., 0), (-10., 1), (12., 1), (48., 1)] {
            let at = point(hui::EAST, z);
            let on_line = |a: Vec2, b: Vec2| a.distance(at) + b.distance(at) - a.distance(b) < 0.01;
            assert_eq!(
                spans.iter().filter(|&&(a, b)| on_line(a, b)).count(),
                expected
            );
            assert!(clear(&s.walls, point(-47.5, z), 0.45));
        }
    }
    #[test]
    fn zhi_light_poles_leave_space_for_the_crossing() {
        let s = world();
        for x in [-324., -306.] {
            for z in [-186., -154.] {
                for sign in [-1., 1.] {
                    let p = pt(x + sign * 0.48, z + sign * 2.4);
                    assert!(!clear(&s.walls, p, 0.15));
                    assert!(
                        s.solids
                            .as_ref()
                            .unwrap()
                            .iter()
                            .any(|b| b.gap(p) < 0.11 && b.top > 7. && b.base < 0.12)
                    );
                }
                for j in -12..=12 {
                    assert!(clear(&s.walls, pt(x + j as f32 * 0.25, z), 0.6));
                }
            }
        }
        for i in 0..=232 {
            assert!(clear(&s.walls, pt(-344. + i as f32 * 0.25, -170.), 0.55));
        }
    }
    #[test]
    fn court_openings_are_clear_on_both_sides() {
        let s = world();
        let check = |p: Vec2, d: Vec2| {
            for i in -6..=6 {
                let q = p + d * (i as f32 * 0.25);
                assert!(clear(&s.walls, q, 0.46), "blocked near {p:?} at {q:?}");
            }
        };
        for p in [
            pt(-342., -170.),
            pt(-288., -170.),
            pt(-424., 362.5),
            pt(-372., 362.5),
            pt(-261., 362.5),
        ] {
            check(p, Vec2::X);
        }
        for p in [
            pt(-315., -218.),
            pt(-324., -122.),
            pt(-398.5, hui::NORTH),
            pt(-398.5, hui::SHORT_END),
            pt(-316.5, hui::NORTH),
            pt(-316.5, hui::LONG_END),
        ] {
            check(p, Vec2::Y);
        }
        let d = Vec2::from_angle(life::FIELD_ANGLE);
        for dir in [d, d.perp(), -d.perp()] {
            let radius = if dir == d { OUTER } else { BEND + OUTER };
            check(life::FIELD + dir * radius, dir);
        }
    }
    #[test]
    fn fences_stop_walkers_and_vehicles_but_leave_gateways_clear() {
        let s = world();
        let mut spans = vec![];
        zhi(|a, b| spans.push((a, b, 4.)));
        hui::south_fence(|a, b| spans.push((a, b, 4.)));
        hui::tennis_fence(|a, b| spans.push((a, b, 4.35)));
        hui_track(|a, b| spans.push((a, b, 3.25)));
        stadium(|a, b| spans.push((a, b, 1.5)));
        for (a, b, height) in spans {
            let p = a.lerp(b, 0.5);
            assert!(!clear(&s.walls, p, 0.22), "path at {p:?}");
            assert!(
                s.solids
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|b| b.gap(p) < 0.13 && b.top >= height - 0.02 && b.base <= 0.12),
                "solid at {p:?}"
            );
            assert!(
                !Game {
                    p,
                    h: traversal::surface_height(p, 99.),
                    ..Default::default()
                }
                .vehicle_room(&s, false),
                "ride through {p:?}"
            );
        }
        let mut gates = vec![
            pt(-315., -218.),
            pt(-324., -122.),
            pt(-288., -170.),
            pt(-342., -170.),
            pt(-316.5, hui::NORTH),
            pt(-316.5, hui::LONG_END),
            pt(-398.5, hui::NORTH),
            pt(-398.5, hui::SHORT_END),
            pt(-316.5, 343.),
            pt(-316.5, 385.),
            pt(-372., 364.),
            pt(-261., 364.),
        ];
        for side in [-1., 1.] {
            for local in [pt(side * OUTER, 0.), pt(0., side * (BEND + OUTER))] {
                gates.push(life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(local));
            }
            for local in [
                pt(side * field::RAIL, 0.),
                pt(0., side * (field::END + field::RAIL)),
            ] {
                gates.push(landmarks::track(local));
            }
        }
        gates.push(
            life::FIELD
                + Vec2::from_angle(life::FIELD_ANGLE).rotate(pt(hui::APRON, hui::NORTH_WALK)),
        );
        for p in gates {
            assert!(clear(&s.walls, p, 0.5), "closed gate at {p:?}");
            assert!(
                Game {
                    p,
                    h: traversal::surface_height(p, 99.),
                    ..Default::default()
                }
                .vehicle_room(&s, false),
                "blocked entrance {p:?}"
            );
        }
    }
}

#[cfg(test)]
mod equipment_tests {
    use super::*;

    #[test]
    fn continuous_hoop_rim_has_thinner_tube_and_same_outer_envelope() {
        let center = vec3(0., 3.05, 0.);
        let mut s = Scene {
            solids: Some(Vec::new()),
            ..Default::default()
        };
        hoop_rim(&mut s, center);
        assert_eq!(
            s.parts.iter().map(|m| m.vertices.len() / 4).sum::<usize>(),
            18 * 4
        );
        assert!(s.solids.unwrap().is_empty());
        // Former centerline 0.226 and tube 0.017: outer radius 0.243.
        assert!((RIM_RADIUS + RIM_TUBE - 0.243).abs() < 0.002);
        let inner = ring_point(center, 0, 2).0;
        let outer = ring_point(center, 0, 0).0;
        assert!((inner.distance(center) * 2. - 0.452).abs() < 1e-6);
        assert!(outer.distance(center) > inner.distance(center));
        for i in 0..18 {
            for j in 0..4 {
                let (p, n) = ring_point(center, i, j);
                assert!(p.is_finite() && n.is_finite());
                assert!((n.length() - 1.).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn basketball_net_weaves_twelve_attachment_points_without_collision() {
        let center = vec3(1., 3.05, 2.);
        let edges = net_segments(center).collect::<Vec<_>>();
        assert_eq!(edges.len(), 48);
        assert!((0.4..=0.45).contains(&NET_LENGTH));
        for i in 0..NET_LOOPS {
            let top = net_point(center, 0, i);
            let mid = net_point(center, 1, i);
            let bottom = net_point(center, 2, i);
            assert_eq!(edges.iter().filter(|(a, _)| *a == top).count(), 2);
            assert_eq!(edges.iter().filter(|(_, b)| *b == mid).count(), 2);
            assert_eq!(edges.iter().filter(|(_, b)| *b == bottom).count(), 2);
        }
        assert!(
            edges
                .iter()
                .all(|(a, b)| a.y > b.y && a.is_finite() && b.is_finite())
        );
        let mut scene = Scene {
            solids: Some(Vec::new()),
            ..Default::default()
        };
        hoop_net(&mut scene, center);
        assert_eq!(
            scene
                .parts
                .iter()
                .map(|m| m.vertices.len() / 4)
                .sum::<usize>(),
            48
        );
        assert!(scene.solids.unwrap().is_empty());
    }
}
