//! Freestanding I ♥ WUT on the grass circle in front of the main hall.
//! Local +Z faces the square. The aerial trace fixes the offset and span,
//! not the exact letter profiles or the height (see docs/BOXUE.md).
use super::*;

const OFFSET: f32 = 3.95;
const Z: f32 = COURT + OFFSET;
const HALF: f32 = 3.75;
const H: f32 = 1.58;
const D: f32 = 0.36;
const ENAMEL: u32 = 0xfffdf5;

// A solid folded stroke. Share the mitres at the valleys of the W and
// the circular bend of the U, with no seam between adjacent front faces.
fn stroke(s: &mut Scene, sections: &[[Vec2; 2]]) {
    let front = |p: Vec2| p.extend(D * 0.5);
    let back = |p: Vec2| p.extend(-D * 0.5);
    for pair in sections.windows(2) {
        let [a, b] = pair[0];
        let [d, c0] = pair[1];
        s.face([front(a), front(b), front(c0), front(d)], c(ENAMEL));
        s.face([back(d), back(c0), back(b), back(a)], c(0xecebe5));
        for (p, q) in [(a, d), (c0, b)] {
            s.face([front(p), front(q), back(q), back(p)], c(0xbcc1be));
        }
    }
    let [a, b] = sections[0];
    let [d, e] = sections[sections.len() - 1];
    for (p, q) in [(b, a), (d, e)] {
        s.face([front(p), front(q), back(q), back(p)], c(ENAMEL));
    }
}

fn bar(s: &mut Scene, x: f32, w: f32, lo: f32, hi: f32) {
    stroke(
        s,
        &[lo, hi].map(|y| [pt(x - w * 0.5, y), pt(x + w * 0.5, y)]),
    );
}

fn heart(s: &mut Scene) {
    // Two cubic arcs per half. The inset face and the bevel meet at the
    // cleft, leaving a rounded silhouette from both sides of the lawn.
    let center = pt(-1.92, 0.85);
    let arc = |a: Vec2, b: Vec2, c: Vec2, d: Vec2, t: f32| {
        let u = 1. - t;
        a * (u * u * u) + b * (3. * u * u * t) + c * (3. * u * t * t) + d * (t * t * t)
    };
    for side in [-1., 1.] {
        let edge = |i: i32| {
            let p = if i <= 12 {
                arc(
                    pt(0., 1.37),
                    pt(0.26, 1.86),
                    pt(0.84, 1.67),
                    pt(0.84, 1.12),
                    i as f32 / 12.,
                )
            } else {
                arc(
                    pt(0.84, 1.12),
                    pt(0.84, 0.72),
                    pt(0.37, 0.39),
                    pt(0., 0.),
                    (i - 12) as f32 / 12.,
                )
            };
            pt(-1.92 + side * p.x, p.y)
        };
        for i in 0..24 {
            let (mut a, mut b) = (edge(i), edge(i + 1));
            if side > 0. {
                std::mem::swap(&mut a, &mut b);
            }
            let depth = 0.19;
            s.face(
                [
                    a.extend(depth),
                    a.extend(-depth),
                    b.extend(-depth),
                    b.extend(depth),
                ],
                c(0xb41f32),
            );
            for k in [-1., 1.] {
                let z = k * 0.235;
                let inner = |v: Vec2| center.lerp(v, 0.946).extend(z);
                let (p, q) = if k > 0. { (a, b) } else { (b, a) };
                s.face(
                    [p.extend(k * depth), q.extend(k * depth), inner(q), inner(p)],
                    c(0xff4551),
                );
                let mid = center.extend(z);
                s.face([mid, inner(p), inner(q), mid], c(0xf52539));
            }
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    let foot = plaza::court_height(pt(0., Z)) + 0.068;
    s.wall(0., Z, 2. * HALF, D);
    s.origin = vec3(0., foot, Z);
    // Group contacts by glyph. Only the thin mounting strip spans the
    // gaps. Its lower edge sits below the crown of the sloping turf.
    s.cube(0., -0.09, 0., 2. * HALF, 0.18, D + 0.055, 0x575c53);
    for (x, w, d) in [
        (-3.35, 0.8, D),
        (-1.92, 1.68, 0.47),
        (0.02, 1.92, D),
        (1.74, 1.24, D),
        (3.125, 1.25, D),
    ] {
        s.collider(vec3(x, H * 0.5, 0.), vec3(w, H, d));
    }
    bar(s, -3.35, 0.8, 0., 0.3);
    bar(s, -3.35, 0.34, 0.3, H - 0.3);
    bar(s, -3.35, 0.8, H - 0.3, H);
    heart(s);
    stroke(
        s,
        &[
            [pt(-0.94, H), pt(-0.56, H)],
            [pt(-0.61, 0.), pt(-0.405, 0.57)],
            [pt(-0.25, 0.), pt(-0.375, 0.57)],
            [pt(0.005, 0.98), pt(-0.15, H)],
            [pt(0.035, 0.98), pt(0.19, H)],
            [pt(0.29, 0.), pt(0.415, 0.57)],
            [pt(0.65, 0.), pt(0.445, 0.57)],
            [pt(0.98, H), pt(0.6, H)],
        ],
    );
    let mut u = vec![[pt(1.12, H), pt(1.48, H)]];
    for i in 0..=18 {
        let angle = PI * i as f32 / 18.;
        let v = pt(-angle.cos(), -angle.sin());
        u.push([0.62, 0.26].map(|r| pt(1.74, 0.62) + v * r));
    }
    u.push([pt(2.36, H), pt(2., H)]);
    stroke(s, &u);
    bar(s, 3.125, 0.37, 0., H - 0.35);
    bar(s, 3.125, 1.25, H - 0.35, H);
    s.origin = Vec3::ZERO;
}
