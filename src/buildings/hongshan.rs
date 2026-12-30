//! Southeast corner of the campus. All dimensions are game metres.
//! The four-storey podium wraps the north and east faces of the tower.
use super::*;

const METAL: u32 = 0xe1e4df;
const EDGE: u32 = 0xa2afb2;
const GLASS: u32 = 0x36637a;
const SHADOW: u32 = 0x233e52;
const ROOF: u32 = 0x87898a;
const HEIGHT: f32 = 96.6;
const PODIUM: f32 = 17.45;
const TOWER: Wing = wing(284., 717., 37., 69., 0., 24);
const LOW: [Wing; 3] = [
    wing(297.5, 670., 63., 28., 0., 4),
    wing(315., 695., 25., 22., 0., 4),
    wing(313.5, 715.4, 22., 18.8, 0., 4),
];

// The narrow ribs stop at the blue return high on the long elevations.
// Local +Z points out. The south lobby has a double-height central recess.
fn curtain(s: &mut Scene, span: f32, long: bool, lobby: bool) {
    let north = if s.yaw < 0. { 1. } else { -1. };
    let bays = if long { 34 } else { 18 };
    let pitch = span / bays as f32;
    let mid = bays / 2;
    let x0 = span * -0.5;
    let window = |j: i32| long && (mid - 2..=mid + 2).contains(&j);
    for j in 0..=bays {
        let x = x0 + j as f32 * pitch;
        let bottom = if lobby && (mid - 4..=mid + 4).contains(&j) {
            13.8
        } else {
            0.
        };
        let width = if j == 0 || j == bays { 0.86 } else { 0.62 };
        let top = if window(j) {
            PODIUM
        } else if long && north * x > 0. {
            73.
        } else {
            HEIGHT
        };
        s.cube(
            x,
            (bottom + top) * 0.5,
            0.24,
            width,
            top - bottom,
            0.86,
            METAL,
        );
        if long && (north * x > 0. || window(j)) {
            s.cube(x, 90.5, 0.24, width, 12.2, 0.86, METAL);
        }
        if long && window(j) {
            s.cube(x, 50.8, 0.06, 0.12, 67.1, 0.18, EDGE);
        }
    }
    for f in 0..24 {
        let y = 5.75 + f as f32 * 3.9;
        if !lobby || f > 2 {
            s.cube(0., y - 0.42, 0.07, span, 0.88, 0.22, SHADOW);
        }
        let full = !long || f <= 2 || f >= 20;
        if f % 3 == 2 || f == 0 {
            if full {
                s.cube(0., y, 0.29, span + 0.82, 0.62, 0.69, METAL);
            } else {
                for side in [-1., 1.] {
                    if side == north && f >= 17 {
                        continue;
                    }
                    s.cube(side * 20.1, y, 0.3, 29.6, 0.59, 0.66, METAL);
                }
            }
        } else if f > 2 {
            s.cube(0., y, 0.164, span, 0.17, 0.1, EDGE);
        }
    }
    s.cube(0., HEIGHT - 0.36, 0.08, span + 0.92, 0.72, 1.27, METAL);
}

fn podium(s: &mut Scene, b: Wing) {
    let (x, z, w, d) = (b.center.x, b.center.y, b.size.x, b.size.y);
    s.wall(x, z, w, d);
    s.cube(x, PODIUM * 0.5, z, w, PODIUM, d, GLASS);
    for i in 0..4 {
        let y = 5.15 + 4.1 * i as f32;
        s.cube(x, y - 0.44, z, w + 0.24, 0.72, d + 0.24, EDGE);
        s.cube(x, y - 0.1, z, w + 1.08, 0.23, d + 1.08, METAL);
    }
    for sign in [-1., 1.] {
        for j in 0..=(w / 4.).floor() as i32 {
            s.cube(
                x + 4. * j as f32 - w * 0.5,
                8.72,
                z + sign * (d * 0.5 + 0.11),
                0.18,
                17.44,
                0.26,
                METAL,
            );
        }
        for j in 0..=(d / 3.8).floor() as i32 {
            s.cube(
                x + sign * (w * 0.5 + 0.11),
                8.72,
                z + 3.8 * j as f32 - d * 0.5,
                0.28,
                17.44,
                0.19,
                METAL,
            );
        }
    }
    s.floor(x, z, w - 0.52, d - 0.52, PODIUM + 0.04, ROOF);
}

pub(crate) fn footprint() -> impl Iterator<Item = Wing> {
    LOW.into_iter().chain([TOWER])
}

pub(super) fn build(s: &mut Scene) {
    let (x, z, w, d) = (TOWER.center.x, TOWER.center.y, TOWER.size.x, TOWER.size.y);
    s.floor(298., 704., 78., 103., 0.026, 0xd5d7cc);
    for slab in LOW {
        podium(s, slab);
    }
    // Roof light, cap and horizontal blades over the low wing.
    s.cube(313., PODIUM + 0.42, 687., 9., 0.82, 14., GLASS);
    for j in -3..=3 {
        s.cube(
            313.,
            PODIUM + 0.89,
            687. + j as f32 * 2.,
            9.2,
            0.13,
            0.14,
            METAL,
        );
    }
    for j in 0..6 {
        s.cube(
            278. + 7. * j as f32,
            PODIUM + 0.65,
            665.,
            5.8,
            1.25,
            4.5,
            EDGE,
        );
    }
    s.wall(x, z, w + 1., d + 1.);
    s.cube(x, HEIGHT * 0.5 - 0.5, z, w, HEIGHT - 1., d, GLASS);
    for (offset, a, span, long, lobby) in [
        (pt(0., d * 0.5), 0., w, false, true),
        (pt(0., -d * 0.5), PI, w, false, false),
        (
            pt(-w * 0.5, 0.),
            std::f32::consts::FRAC_PI_2,
            d,
            true,
            false,
        ),
        (
            pt(w * 0.5, 0.),
            -std::f32::consts::FRAC_PI_2,
            d,
            true,
            false,
        ),
    ] {
        s.origin = xyz(TOWER.center + offset, 0.);
        s.yaw = a;
        curtain(s, span, long, lobby);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    s.floor(x, z, w, d, HEIGHT - 0.81, ROOF);
    for (dx, dz, b, l) in [(0., -2., 9., 28.), (-5., 5., 5., 10.), (0., 11., 16., 5.)] {
        s.cube(x + dx, HEIGHT + 1., z + dz, b, 3.68, l, 0xc7c0b1);
        s.cube(
            x + dx,
            HEIGHT + 2.89,
            z + dz,
            b + 0.53,
            0.26,
            l + 0.53,
            METAL,
        );
    }
    let front = z + d * 0.5;
    s.cube(x, 13.43, front + 1.8, 19., 0.88, 3.8, METAL);
    s.cube(x, 6.19, front + 2.6, 18.6, 0.47, 5.75, METAL);
    for k in [-1., 1.] {
        s.cube(x + 9. * k, 6.62, front + 1.72, 1., 13.24, 3.76, METAL);
        s.wall(x + 9. * k, front + 1.72, 1., 3.76);
        s.cube(x + 6.78 * k, 3.08, front + 3.8, 0.52, 6.16, 0.52, EDGE);
        s.wall(x + 6.78 * k, front + 3.8, 0.52, 0.52);
    }
    for i in -5..=5 {
        s.cube(
            x + i as f32 * 1.43,
            5.54,
            front + 0.36,
            0.13,
            11.08,
            0.33,
            EDGE,
        );
    }
    s.cube(x, 9.2, front + 0.65, 14.6, 2.1, 0.32, SHADOW);
    s.board("洪山科创大厦", vec3(x, 9.2, front + 0.84), 14.5, 2., SHADOW);
    for x in [260., 334.] {
        for j in 0..6 {
            s.scaled_tree(x, 679. + j as f32 * 9.6, 4, 0.82);
        }
    }
    for (x, z, w, d) in [
        (317., 742., 23., 7.),
        (334., 703., 4., 54.),
        (260., 702., 3., 70.),
    ] {
        s.floor(x, z, w, d, 0.048, 0x8cb451);
        s.cube(x, 0.3, z, w - 0.65, 0.58, d - 0.69, 0x4b652f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stepped_podium_leaves_the_corner_and_streets_clear() {
        let mut s = Scene::default();
        build(&mut s);
        for p in [pt(268., 747.), pt(297., 660.), pt(322., 723.)] {
            assert!(!clear(&s.walls, p, 0.2));
        }
        for p in [
            pt(323., 747.),
            pt(284., 755.),
            pt(344., 702.),
            pt(284., 651.),
        ] {
            assert!(clear(&s.walls, p, 1.5));
        }
        let high = s
            .parts
            .iter()
            .flat_map(|m| &m.vertices)
            .map(|v| v.position.y)
            .fold(0., f32::max);
        assert!((96.6..100.).contains(&high));
    }
}
