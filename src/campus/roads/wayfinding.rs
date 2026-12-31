//! In-game cycle wayfinding. Placements are illustrative, not surveyed.
use super::*;

const GREEN: u32 = 0x126858;
const BLUE: u32 = 0x204d72;
const WHITE_PAINT: u32 = 0xf4efdc;

// Coordinates on the right verge, approach yaw, and arrows in the
// approaching rider's frame of reference (-1 left, 0 ahead, 1 right).
const POSTS: &[(f32, f32, f32, i8, i8)] = &[
    (88.1, 108.4, 0., -1, 0),
    (-79.9, 108.4, 0., 1, 0),
    (90.9, -183., 0., 0, -1),
    (-73.1, -183., 0., 0, 1),
    (113., 80.4, -PI * 0.5, 0, 1),
    (-114., 93.6, PI * 0.5, 0, -1),
    (108., 406.35, -PI * 0.5, 1, 1),
    (260.55, 117., 0., -1, 0),
    (-256.5, 58., PI, -1, 0),
];

fn sign(s: &mut Scene, y: f32, name: &str, arrow: i8, color: u32) {
    s.cube(0., y, 0., 3.25, 0.69, 0.105, 0xd2dbcf);
    s.cube(0., y, 0.056, 3.19, 0.65, 0.016, color);
    s.board(name, vec3(0.16, y, 0.072), 2.82, 0.62, color);
    let axis = match arrow {
        0 => Vec3::Y,
        d => Vec3::X * d as f32,
    };
    let normal = vec3(axis.y, -axis.x, 0.);
    let center = vec3(-1.39, y, 0.078);
    let mut stroke = |a: Vec3, b: Vec3| {
        let d = (b - a).normalize();
        let w = vec3(d.y, -d.x, 0.) * 0.028;
        s.face([a - w, a + w, b + w, b - w], c(WHITE_PAINT));
    };
    let tip = center + axis * 0.15;
    stroke(center - axis * 0.15, tip);
    for side in [-1., 1.] {
        stroke(tip + axis * 0.012, center + normal * 0.14 * side);
    }
}

// Northbound junctions, in travel order. The post stays on the verge.
const PARK_SIGNS: &[(f32, f32, &str, i8, &str)] = &[
    (389., -34., "大创园", 0, "立德楼"),
    (389., -94., "立功楼", 1, "立言楼"),
    (386., -146., "立心楼·艺设", 0, "立行楼"),
];

pub(super) fn build(s: &mut Scene) {
    for &(x, z, upper, arrow, right) in PARK_SIGNS {
        s.origin = xyz(pt(x, z), grade(pt(x, z)));
        s.yaw = -0.04;
        s.cube(0., 1.68, 0., 0.13, 3.36, 0.13, 0x475c68);
        sign(s, 3.02, upper, arrow, BLUE);
        sign(s, 2.3, right, 1, GREEN);
    }
    // Advance warning on each approach to the three closely spaced ridges.
    for (x, z, yaw) in [(386., -114., -0.054), (374., -148., PI - 0.054)] {
        s.origin = xyz(pt(x, z), grade(pt(x, z)));
        s.yaw = yaw;
        s.cube(0., 1.75, 0., 0.13, 3.5, 0.13, 0x475c68);
        s.cube(0., 2.79, 0.13, 3.05, 1.21, 0.12, 0xf8c54f);
        s.board("大创路", vec3(0., 3.05, 0.205), 2.92, 0.53, BLUE);
        s.board("连续减速带", vec3(0., 2.51, 0.205), 2.92, 0.51, 0x67411a);
    }
    for &(x, z, yaw, library, main) in POSTS {
        let p = pt(x, z);
        s.origin = xyz(p, grade(p));
        s.yaw = yaw;
        s.cube(0., 0.12, 0., 0.44, 0.3, 0.42, 0x939b99);
        s.cube(0., 2.92, -0.13, 0.18, 5.70, 0.18, 0x354e59);
        for y in [0.52, 0.76, 1.] {
            s.cube(0., y, -0.13, 0.14, 0.11, 0.15, 0xffc339);
        }
        s.cube(0., 5.81, -0.13, 0.24, 0.08, 0.24, 0xd6deda);
        // Cantilever the panels towards riders, clear of the roadside crowns.
        let reach = 3.95;
        for y in [4.81, 5.55] {
            s.cube(-reach * 0.5, y, -0.13, reach, 0.11, 0.125, 0x475c68);
        }
        s.rod(
            vec3(0., 4.05, -0.13),
            vec3(-1.7, 4.81, -0.13),
            0.063,
            0.063,
            0x475c68,
            6,
        );
        s.origin -= xyz(dir(yaw).perp(), 0.) * reach;
        if z < -150. {
            sign(s, 5.55, "博学主楼", main, BLUE);
            sign(s, 4.81, "博学北楼", 0, GREEN);
        } else if x < -200. {
            sign(s, 5.55, "南湖图书馆", library, GREEN);
            sign(s, 4.81, "南湖体育场", main, BLUE);
        } else {
            sign(s, 5.55, "南湖图书馆", library, GREEN);
            sign(s, 4.81, "博学主楼", main, BLUE);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for (x, z, yaw) in DECALS {
        for side in [-1., 1.] {
            let d = dir(yaw) * side;
            let offset = if (x, z) == (161., 87.) || (x, z) == (254., 30.) {
                dividers::CYCLE
            } else {
                3.32
            };
            symbol(s, pt(x, z) + d.perp() * offset, d);
        }
    }
}

// Avoid curves, intersections, manhole covers and the existing zebra stripes.
const DECALS: [(f32, f32, f32); 14] = [
    (82., 148., 0.),
    (82., 249., 0.),
    (82., 343., 0.),
    (-86., 144., 0.),
    (-86., 254., 0.),
    (-86., 344., 0.),
    (84., -119., 0.),
    (84., 21., 0.),
    (-80., -118., 0.),
    (-80., 24., 0.),
    (-175., 87., PI * 0.5),
    (161., 87., PI * 0.5),
    (254., 30., 0.),
    (254., 358., 0.),
];

fn symbol(s: &mut Scene, center: Vec2, forward: Vec2) {
    let point = |x, z| center + forward.perp() * x + forward * z;
    // A lengthened bicycle stencil reads in perspective on the pavement.
    let mut line = |a: (f32, f32), b: (f32, f32), width| {
        marking(s, point(a.0, a.1), point(b.0, b.1), width, WHITE_PAINT);
    };
    for x in [-0.49, 0.49] {
        let wheel = |i: i32| {
            let a = TAU * i as f32 / 12.;
            (x + a.cos() * 0.305, -0.39 + a.sin() * 0.48)
        };
        for i in 0..12 {
            line(wheel(i), wheel(i + 1), 0.082);
        }
    }
    for (a, b) in [
        ((-0.49, -0.39), (-0.21, 0.30)),
        ((-0.49, -0.39), (-0.04, -0.38)),
        ((-0.04, -0.38), (-0.25, 0.53)),
        ((-0.38, 0.53), (-0.11, 0.53)),
        ((-0.04, -0.38), (0.32, 0.29)),
        ((-0.21, 0.30), (0.32, 0.29)),
        ((0.49, -0.39), (0.26, 0.68)),
        ((0.26, 0.68), (0.49, 0.66)),
    ] {
        line(a, b, 0.086);
    }
    for k in [-1., 1.] {
        line((k * 0.59, 1.16), (0., 1.94), 0.15);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signs_are_off_the_carriageway_and_stencils_clear_the_crossings() {
        let s = world();
        for &(x, z, ..) in PARK_SIGNS {
            assert!(!on_road(&s, pt(x, z)), "park post {x} {z}");
        }
        for &(x, z, ..) in POSTS {
            assert!(!on_road(&s, pt(x, z)), "post {x} {z}");
        }
        for (x, z, yaw) in DECALS {
            let p = pt(x, z);
            assert!(street::HUMPS.iter().all(|h| h.p.distance(p) > 4.));
            assert!(ZEBRAS.iter().all(|c| c.p.distance(p) > 6.));
            for k in [-1., 1.] {
                assert!(on_road(&s, p + dir(yaw).perp() * k * 4.2), "stencil {p:?}");
            }
        }
    }
}
