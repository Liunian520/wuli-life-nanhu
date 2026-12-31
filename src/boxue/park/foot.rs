//! Lower clearing on the south slope of Bole, west of Maths. This is
//! separate from the lakeside Meiling walk. See docs/SCIENCE.md.
use super::*;
mod arches;

const TREAD: f32 = 0.41;
const RISER: f32 = 0.145;
const TOE: f32 = 154.;
const TOP: f32 = TOE + 4. * TREAD;
const RUN: f32 = 4. * RISER;

pub(super) fn lawn(p: Vec2) -> f32 {
    if p.y < -132. || p.y > -54. || p.x > 153. {
        return 0.;
    }
    let smooth = |x: f32| {
        let t = x.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let q = (p - pt(119., -115.)) / pt(21., 17.);
    let rise = (1. - q.length_squared()).max(0.);
    let edge = smooth((p.x - 98.) / 13.) * smooth((153. - p.x) / 11.);
    edge * (1.19 * rise * rise + 0.34 * smooth((p.y + 132.) / 29.) * smooth((-54. - p.y) / 12.))
}

// The recording shows the short drop from the paved lane onto the
// path, but gives no level survey. Mesh and walk height share the nosings.
pub(super) fn landing(p: Vec2) -> f32 {
    let z = (p.y + 74.).abs();
    let top = RUN * ((170. - p.x) / 9.).clamp(0., 1.);
    if z < 2.099 {
        if p.x < TOE {
            return 0.;
        }
        return top.min(RISER * (1. + ((p.x - TOE) / TREAD).floor()));
    }
    top * ((p.x - 153.) / (TOP - 153.)).clamp(0., 1.) * ((6. - z) / 2.).clamp(0., 1.)
}

fn stairs(s: &mut Scene) {
    for i in 0..4 {
        let y = RISER * (i + 1) as f32;
        let x = TOE + TREAD * i as f32;
        s.cube(x + TREAD * 0.5, y * 0.5, -74., TREAD, y, 4.2, 0x99978b);
        s.cube(x + TREAD * 0.5, y, -74., TREAD, 0.039, 4.24, 0xd9d7c9);
        s.floor(x + 0.055, -74., 0.047, 4.2, y + 0.023, 0x999483);
    }
    for side in [-1., 1.] {
        for (a, b) in [(153., TOP), (TOP, 161.), (161., 170.)] {
            for (u, v) in [(0., 2.1), (2.1, 4.), (4., 6.)] {
                if a == 153. && u == 0. {
                    continue;
                }
                let at = |x: f32, z: f32| {
                    let p = pt(x, -74. + side * z);
                    xyz(p, landing(p) + 0.021)
                };
                let mut vs = [at(a, u), at(a, v), at(b, v), at(b, u)];
                if side < 0. {
                    vs.reverse()
                }
                if v > 4. || a == 153. {
                    s.quad(vs, c(0x8daf50), 25.);
                } else {
                    s.quad(vs, c(0xd3c5af), 24.);
                }
            }
        }
    }
    s.roads.push(Road {
        a: pt(TOE, -74.),
        b: pt(170., -74.),
        width: 4.2,
        carriageway: false,
    });
}

pub(super) fn paths(s: &mut Scene) {
    // Two openings on the library side. The centre of the lawn is grass.
    walk(
        s,
        1.88,
        &[
            (104., -96.),
            (109., -94.),
            (108., -82.),
            (109., -72.),
            (112., -65.),
        ],
    );
    walk(
        s,
        1.95,
        &[
            (118., -113.),
            (126., -116.),
            (134., -112.),
            (137., -103.),
            (137., -86.),
            (137., -77.),
            (134., -71.),
            (124., -67.),
            (112., -65.),
        ],
    );
    walk(
        s,
        1.95,
        &[(90., -62.), (98., -62.), (104., -63.), (112., -65.)],
    );
    walk(
        s,
        2.12,
        &[(137., -77.), (143., -76.), (149., -74.), (TOE, -74.)],
    );
    // Brick walk in the tree belt along the west end of the teaching bars.
    walk(
        s,
        2.,
        &[
            (149., -117.),
            (154., -107.),
            (159., -94.),
            (161., -85.),
            (161., -80.),
            (161., -78.),
        ],
    );
    walk(
        s,
        2.,
        &[
            (161., -70.),
            (161., -68.),
            (162., -61.),
            (162., -53.),
            (163., -44.),
        ],
    );
    for p in [pt(104., -96.), pt(118., -113.), pt(137., -77.)] {
        junction(s, p, 1.55)
    }
    stairs(s);
    // Low clipped greenery at the corner in the turning shot.
    for (x, z) in [(166., -68.), (166., -80.)] {
        bole::hedge(
            s,
            8,
            |i| {
                [z - 0.6, z + 0.6].map(|v| {
                    let q = pt(x - 2. + i as f32 * 0.55, v);
                    xyz(q, height(q))
                })
            },
            0.76,
            0x4a652b,
        );
    }
}

pub(super) fn build(s: &mut Scene) {
    arches::build(s);
    // Keep the trees on the sides of the clearing. Trunk positions
    // interpolate the crown groups, with a gap at the stair and each fork.
    for (i, (x, z)) in [
        (99., -110.),
        (102., -105.),
        (99., -100.),
        (101., -85.),
        (99., -78.),
        (101., -72.),
        (100., -55.),
        (105., -52.),
        (109., -56.),
        (114., -52.),
        (119., -57.),
        (124., -52.),
        (128., -56.),
        (133., -52.),
        (137., -58.),
        (143., -54.),
        (147., -59.),
        (152., -52.),
        (156., -57.),
        (157., -49.),
        (141., -63.),
        (146., -66.),
        (167., -56.),
        (166., -65.),
        (149., -83.),
        (155., -87.),
        (152., -93.),
        (166., -87.),
        (164., -98.),
        (147., -98.),
        (143., -106.),
        (132., -122.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        s.origin.y = height(p);
        s.grow_tree(
            p,
            [0, 6, 4, 1, 7][i % 5],
            0.93 + 0.05 * (i % 4) as f32,
            true,
        );
        s.origin.y = 0.;
    }
    for p in [
        pt(106., -89.),
        pt(106.5, -78.),
        pt(107.5, -70.),
        pt(115., -106.),
        pt(130., -112.),
    ] {
        let y = height(p);
        s.cube(p.x, y + 0.22, p.y, 0.17, 0.47, 0.17, 0x4a4237);
        s.cube(p.x, y + 0.39, p.y, 0.18, 0.065, 0.18, 0xe6e1c9);
        s.wall(p.x, p.y, 0.18, 0.18);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_above_the_lawn_meet_both_levels() {
        for z in [-75.8, -74., -72.2] {
            assert_eq!(height(pt(TOE - 0.01, z)), 0.);
            for i in 0..4 {
                let x = TOE + (i as f32 + 0.5) * TREAD;
                assert!((height(pt(x, z)) - RISER * (i + 1) as f32).abs() < 0.001);
            }
            assert_eq!(height(pt(161., z)), RUN);
            assert_eq!(height(pt(170., z)), 0.);
        }
        for z in [-79., -69.] {
            // The old pair of raised paths must not cut across the lawn.
            assert_eq!(campus::grade(pt(126., z)), 0.);
        }
    }
}
