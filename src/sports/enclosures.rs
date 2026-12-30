//! Surveyed court footprints and track geometry. One set of spans feeds
//! the metalwork, walking/vehicle solids, route planner and both map scales.
use super::*;

pub(crate) const ZHI: [(f32, f32, i32); 3] =
    [(-315., -202., 3), (-315., -170., 3), (-324., -138., 4)];
pub(crate) const HUI: [f32; 4] = [-360., -331., -302., -273.];
pub(crate) const HUI_Z: f32 = 364.;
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

fn hui(mut span: impl FnMut(Vec2, Vec2)) {
    let west = HUI[0] - 12.;
    let east = HUI[3] + 12.;
    let mid = (west + east) * 0.5;
    for side in [-1., 1.] {
        let z = HUI_Z + side * 21.;
        span(pt(west, z), pt(mid - PATH, z));
        span(pt(mid + PATH, z), pt(east, z));
        for x in [west, east] {
            span(pt(x, HUI_Z + side * PATH), pt(x, z));
        }
    }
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

fn hui_track(mut span: impl FnMut(Vec2, Vec2)) {
    let world = |p| life::FIELD + Vec2::from_angle(life::FIELD_ANGLE).rotate(p);
    oval(BEND, OUTER, 3.5, |a, b| span(world(a), world(b)));
}

fn stadium(mut span: impl FnMut(Vec2, Vec2)) {
    oval(field::END, field::RAIL, 3.5, |a, b| {
        span(landmarks::track(a), landmarks::track(b))
    });
}

fn panel(s: &mut Scene, a: Vec2, b: Vec2, high: bool) {
    let delta = b - a;
    let len = delta.length();
    let height = if high { 4. } else { 1.5 };
    s.origin = xyz(a.lerp(b, 0.5), 0.);
    s.yaw = delta.y.atan2(delta.x);
    s.oriented_wall(s.origin.xz(), s.yaw, len, 0.14);
    s.collider(Vec3::Y * (height * 0.5), vec3(len, height, 0.135));
    // The panel already owns the volume. Don't insert a physics shape
    // per strand, or stack colliders at each welded joint.
    let saved = s.solids.take();
    let bays = (len / 3.7).ceil() as usize;
    let width = len / bays as f32;
    let half = len * 0.5;
    for j in 0..=bays {
        let x = j as f32 * width - half;
        s.cube(x, 0.12, 0., 0.23, 0.24, 0.23, 0xb6b3a5);
        s.cube(x, height * 0.5, 0., 0.105, height + 0.04, 0.105, FRAME);
        s.cube(x, height + 0.04, 0., 0.135, 0.08, 0.135, TRIM);
    }
    for y in [0.16, height * 0.51, height - 0.045] {
        s.cube(0., y, 0., len, 0.073, 0.082, FRAME);
    }
    // Thin crossed strips form an open diamond mesh. Clip each diagonal
    // to its panel so it never stretches across an entrance.
    let wire =
        |s: &mut Scene, p: Vec3, q: Vec3, d: Vec3| s.face([p - d, p + d, q + d, q - d], c(NET));
    if high {
        let mut offset = -half - height + 0.16;
        while offset < half {
            let lo = (-half - offset).max(0.16);
            let hi = (half - offset).min(height - 0.045);
            if hi > lo {
                for k in [-1., 1.] {
                    let point = |y| vec3(k * (offset + y), y, 0.);
                    wire(s, point(lo), point(hi), vec3(0.011, -k * 0.011, 0.));
                }
            }
            offset += 0.27;
        }
    } else {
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
    }
    s.solids = saved;
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

pub(crate) fn hoop(s: &mut Scene, x: f32, z: f32, side: f32) {
    let board = z + side * 12.8;
    s.cube(x, 3.35, board, 1.85, 1.2, 0.13, 0xb1bdbe);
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
    let rim = |i| {
        let t = i as f32 * TAU / 12.;
        vec3(t.sin(), 0., t.cos())
    };
    for i in 0..12 {
        let a = centre + rim(i) * 0.226;
        s.rod(a, centre + rim(i + 1) * 0.226, 0.017, 0.017, 0xeb5626, 5);
        let b = centre + rim(i + 1) * 0.139 - Vec3::Y * 0.365;
        s.rod(a, b, 0.007, 0.005, 0xf4f0e3, 4);
    }
}
pub(super) fn stadium_rail(s: &mut Scene) {
    oval(field::END, field::RAIL, 3.5, |a, b| panel(s, a, b, false));
}
pub(crate) fn build(s: &mut Scene) {
    zhi(|a, b| panel(s, a, b, true));
    hui(|a, b| panel(s, a, b, true));
    hui_track(|a, b| panel(s, a, b, false));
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
    for x in HUI {
        let p = mid + pt(x, HUI_Z) * k;
        draw_rectangle(p.x - 12. * k, p.y - 21. * k, 24. * k, 42. * k, c(0xb36146));
        draw_rectangle(p.x - 7.5 * k, p.y - 14. * k, 15. * k, 28. * k, c(0x548296));
    }
    hui(line(mid, k));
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
    fn fences_stop_walkers_and_vehicles_but_leave_four_gates_each() {
        let s = world();
        let mut spans = vec![];
        zhi(|a, b| spans.push((a, b, 4.)));
        hui(|a, b| spans.push((a, b, 4.)));
        hui_track(|a, b| spans.push((a, b, 1.5)));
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
