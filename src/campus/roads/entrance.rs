//! Xiongchu inner approach. Distances run from the big circle towards
//! the gate. Positive transverse offsets are on the inbound side.
use super::*;

pub(in crate::campus) const HUB: Vec2 = Vec2::new(359., -323.);
pub(super) const INBOUND: f32 = 15.4;
const OUTBOUND: f32 = 10.;
const RADIUS: f32 = 8.6;
pub(super) const SPAN: f32 = INBOUND + OUTBOUND + 2. * RADIUS;
const NOSE: f32 = 52.;
const TAIL: f32 = 79.;
const END: f32 = 82.;
const JOIN: f32 = 104.;
const GATE_HALF: f32 = 9.5;
pub(in crate::campus) const TRACK: [f32; 4] = [110., JOIN, END, 53.];

fn at(d: f32, across: f32) -> Vec2 {
    let axis = (GATE - HUB).normalize();
    HUB + axis * d - axis.perp() * across
}

// Preserve the existing checkpoint lanes. The transition between the
// two known profiles is an interpolation, not a surveyed kerb line.
fn edge(d: f32, side: f32) -> f32 {
    let t = ((d - END) / (JOIN - END)).clamp(0., 1.);
    let width = if side > 0. { INBOUND } else { OUTBOUND };
    side * ((RADIUS + width) * (1. - t) + GATE_HALF * t)
}

pub(in crate::campus) fn rail(d: f32) -> Vec2 {
    at(d, edge(d, 1.) - 2.8)
}

pub(super) fn section(r: Road) -> bool {
    // Only the split avenue runs out from here parallel to the gate axis.
    if r.a.y >= HUB.y || r.a.x < HUB.x || r.b.y < GATE.y {
        return false;
    }
    let axis = (GATE - HUB).normalize();
    (r.b - r.a).dot(axis) > 0. && (r.b - r.a).perp_dot(axis).abs() < 0.001
}

pub(super) fn carriageway(p: Vec2) -> Option<bool> {
    if p.y > HUB.y || p.x < HUB.x - 2. {
        return None;
    }
    let axis = (GATE - HUB).normalize();
    let d = (p - HUB).dot(axis);
    if !(35. ..=JOIN).contains(&d) {
        return None;
    }
    let v = (p - HUB).dot(-axis.perp());
    if v < edge(d, -1.) || v > edge(d, 1.) {
        return None;
    }
    let along = d - d.clamp(NOSE + RADIUS, TAIL - RADIUS);
    Some(along * along + v * v >= RADIUS * RADIUS)
}

fn median(s: &mut Scene) {
    let axis = (GATE - HUB).normalize();
    let yaw = axis.y.atan2(axis.x);
    let a = NOSE + RADIUS;
    let b = TAIL - RADIUS;
    let mid = (a + b) * 0.5;
    s.origin = xyz(at(mid, 0.), 0.);
    s.yaw = yaw;
    for (r, y, color) in [(RADIUS, 0.04, STONE), (RADIUS - 0.58, 0.05, GRASS)] {
        s.floor(0., 0., b - a, r * 2., y, color);
        for x in [a - mid, b - mid] {
            s.oval(x, y, 0., r, r, color);
        }
    }
    // Keep the walking grid and actual contacts close to the round ends.
    // Routing uses axis-aligned boxes. Slice along the avenue even on
    // the straight section so diagonal corners never clip passing cars.
    let middle_steps = (b - a).ceil() as i32;
    let length = (b - a) / middle_steps as f32;
    for j in 0..middle_steps {
        let d = a + (j as f32 + 0.5) * length;
        s.oriented_wall(at(d, 0.), yaw, length, RADIUS * 2.);
    }
    s.collider(vec3(0., 0.145, 0.), vec3(b - a, 0.29, RADIUS * 2.));
    let step = RADIUS / 12.;
    for i in 0..12 {
        let offset = (i as f32 + 0.5) * step;
        let width = 2. * (RADIUS * RADIUS - offset * offset).sqrt();
        for d in [a - offset, b + offset] {
            s.oriented_wall(at(d, 0.), yaw, step, width);
            s.collider(vec3(d - mid, 0.145, 0.), vec3(step, 0.29, width));
        }
    }
    for side in [-1., 1.] {
        s.cube(0., 0.34, side * 5.8, b - a, 0.6, 1.25, HEDGE);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for side in [-1., 1.] {
        for i in 0..5 {
            let p = at(a - 2. + i as f32 * (b - a + 4.) / 4., side * 3.2);
            s.scaled_tree(p.x, p.y, i + 1, 0.68);
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    // Each straight has its own road record. Join them with a full-width
    // apron at the crossing and narrow the other end at the checkpoint.
    for (start, end) in [(24., END), (END, JOIN), (JOIN, HUB.distance(GATE))] {
        for (extra, y, color) in [(2.2, 0.008, STONE), (0., 0.022, TAR)] {
            let corner = |d, side| at(d, edge(d, side) + side * extra);
            terraces::paving(
                s,
                [
                    corner(start, 1.),
                    corner(start, -1.),
                    corner(end, -1.),
                    corner(end, 1.),
                ],
                y,
                color,
            );
        }
    }
    let mut lane = |a, b, width| {
        s.roads.push(Road {
            a,
            b,
            width,
            carriageway: true,
        })
    };
    for (width, side) in [(INBOUND, 1.), (OUTBOUND, -1.)] {
        let v = side * (RADIUS + 0.5 * width);
        lane(at(24., v), at(END, v), width);
    }
    // Stop the straight-through routing strip before the kerb. The
    // remaining asphalt follows the curved noses, see carriageway().
    lane(at(24., 0.), at(NOSE - 3., 0.), 2. * RADIUS);
    for i in 0..(JOIN - END) as i32 {
        let d = END + i as f32;
        let left = edge(d + 1., -1.);
        let right = edge(d + 1., 1.);
        let v = (left + right) * 0.5;
        lane(at(d, v), at(d + 1., v), right - left);
    }
    lane(at(JOIN, 0.), GATE, GATE_HALF * 2.);
    median(s);
    for side in [-1., 1.] {
        for i in 0..5 {
            let d = 51. + i as f32 * 6.;
            let v = if side > 0. { 15. } else { -13.6 };
            marking(s, at(d, v), at(d + 2.6, v), 0.13, LINE);
        }
        let v = side * (RADIUS + 0.6);
        marking(s, at(60., v), at(73., v), 0.13, LINE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_crossing_precedes_the_round_nose_and_the_rail() {
        let scene = world();
        assert!(clear_segment(
            &scene.walls,
            at(46., -18.),
            at(46., 23.5),
            0.6
        ));
        assert!(clear_segment(&scene.walls, rail(44.), rail(51.5), 0.48));
        for d in [49., 50., 81., 83.] {
            assert!(on_road(&scene, at(d, 0.)));
        }
        for d in [54., 70., 78.] {
            assert!(scene.contact_candidates(at(d, 0.)).any(|c| c.overlaps(
                at(d, 0.),
                0.22,
                0.11,
                1.85
            )));
        }
        for d in [53.5, 72., 92., 108.] {
            assert!(!clear(&scene.walls, rail(d), 0.1));
        }
        for d in [54., 64., 77.] {
            assert!(!on_road(&scene, at(d, 0.)));
            assert!(!clear(&scene.walls, at(d, 0.), 0.5));
            for v in [-18.2, -10., 9., 19., 23.6] {
                assert!(on_road(&scene, at(d, v)), "{d} {v}");
            }
            for v in [-19., 24.4] {
                assert!(!on_road(&scene, at(d, v)));
            }
        }
    }
}
