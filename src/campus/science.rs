//! West return of the science courts. See docs/SCIENCE.md for the
//! separate street and upper-lane sightlines and estimated dimensions.
use super::*;

const LIP: f32 = 101.;
const RISE: f32 = 0.96;
const PAVING: u32 = 0xdccbb2;
const JOINT: u32 = 0x9e8a74;

/// The wall is on the avenue side only. Run the grade out before the
/// gables, south walk, and the two bridge thresholds.
pub(super) fn height(p: Vec2) -> f32 {
    if !(LIP..116.).contains(&p.x) || !(-54. ..56.).contains(&p.y) {
        return 0.;
    }
    RISE * ((116. - p.x) / 6.).min(1.) * ((p.y + 54.) / 8.).min(1.) * ((56. - p.y) / 16.).min(1.)
}

fn surface(s: &mut Scene, x: [f32; 2], z: [f32; 2], lift: f32, tone: u32) {
    let [a, b] = x;
    let [l, r] = z;
    let v = [pt(a, l), pt(a, r), pt(b, r), pt(b, l)].map(|p| xyz(p, height(p) + lift));
    s.quad(
        v,
        c(tone),
        if tone == GRASS {
            25.
        } else {
            geometry::surface(tone)
        },
    );
}

fn lanes(s: &mut Scene) {
    for (a, b, width) in [
        (pt(107., -42.), pt(107., 52.), 5.6),
        (pt(107., -42.), pt(147., -42.), 5.6),
        (pt(107., 6.), pt(118., 6.), 4.6),
        (pt(107., 52.), pt(208., 52.), 4.8),
    ] {
        s.roads.push(Road {
            a,
            b,
            width,
            carriageway: false,
        });
    }
    // Split at every change in slope. Keep the red-brown brick strip
    // and its narrow coping on the inside of the retaining edge.
    for (a, b) in [(-54., -46.), (-46., 40.), (40., 56.)] {
        for (l, r, tone) in [
            (LIP, 101.32, 0xd3cec0),
            (101.32, 103.7, 0x936954),
            (103.7, 104., 0xcebea6),
            (104., 110., PAVING),
            (110., 116., PAVING),
        ] {
            surface(
                s,
                [l, r],
                [a, b],
                0.019,
                if b == -46. { GRASS } else { tone },
            );
        }
    }
    for z in (-44..55).step_by(4) {
        let z = z as f32;
        surface(s, [104., 110.], [z - 0.022, z + 0.022], 0.026, JOINT);
        surface(s, [101.32, 103.7], [z - 0.035, z + 0.035], 0.026, 0x714e40);
    }
    for (z, end, w) in [(-42., 147., 3.), (6., 118., 4.), (52., 208., 2.8)] {
        surface(s, [116., end], [z - w, z + w], 0.025, PAVING);
        for i in 0..((end - 116.) / 4.).ceil() as i32 {
            let x = 116. + 4. * i as f32;
            s.floor(x, z, 0.042, w * 2., 0.032, JOINT);
        }
    }
    // Painted parallel bays visible against Mechanics. Leave both
    // pedestrian entries open and don't freeze the vehicles in the photos.
    s.floor(137., -36.7, 40., 4.6, 0.024, PAVING);
    for x in [120., 126., 132., 144., 150.] {
        s.floor(x, -37.15, 0.09, 2.42, 0.034, LINE);
        s.floor(x + 3., -38.33, 6., 0.085, 0.034, LINE);
    }
}

fn edge(s: &mut Scene) {
    // One collision face per section, independent of the stone coursing.
    // Match the sloping ends with short blocks, ending where a single
    // normal step takes over. Keep the side openings at grade.
    for (a, b) in [(-54, -46), (40, 56)] {
        for i in a..b {
            let z = i as f32 + 0.5;
            let h = height(pt(LIP, z));
            if h > 0.35 {
                s.wall(LIP, z, 0.32, 1.);
            }
            s.collider(vec3(LIP, h * 0.5, z), vec3(0.32, h, 1.));
        }
    }
    s.wall(LIP, -3., 0.34, 86.);
    s.collider(vec3(LIP, RISE * 0.5, -3.), vec3(0.34, RISE, 86.));
    for (a, b) in [(-54., -46.), (-46., 40.), (40., 56.)] {
        let at = |z: f32, y: f32| vec3(LIP, height(pt(LIP, z)) * y, z);
        s.face([at(a, 0.), at(b, 0.), at(b, 1.), at(a, 1.)], c(0x827f72));
        if a != -46. {
            continue;
        }
        for j in 0..4 {
            let y = (j as f32 + 0.5) * RISE * 0.25;
            for i in 0..=60 {
                let z = a + (i as f32 + (j % 2) as f32 * 0.5) * 1.45;
                let (l, r) = ((z - 0.71).max(a), (z + 0.71).min(b));
                if l >= r {
                    continue;
                }
                let shade = [0xc1b9a7, 0xb2afa3, 0xc9c4b7, 0xbdbcb2][(j + i * 3) % 4];
                let p = vec3(LIP - 0.035, y, (l + r) * 0.5);
                let u = Vec3::Z * ((r - l) * 0.5);
                let v = Vec3::Y * 0.108;
                s.face([p - u - v, p + u - v, p + u + v, p - u + v], c(shade));
            }
        }
    }
    s.cube(LIP, RISE - 0.025, -3., 0.38, 0.11, 86., 0xded5c5);
    for z in [-38., -15., 8., 31., 51.] {
        let p = pt(101.55, z);
        boxue::garden_lamp(s, xyz(p, height(p)));
        s.wall(p.x, p.y, 0.23, 0.23);
    }
}

fn row(s: &mut Scene, p: Vec2, d: Vec2, n: usize) {
    boxue::garden_hedge(
        s,
        n,
        |i| {
            let q = p + d * i as f32 / n as f32;
            let side = d.normalize().perp() * 0.55;
            [q - side, q + side].map(|q| xyz(q, height(q)))
        },
        0.62,
        0x526b30,
    );
}

fn walk(s: &mut Scene) {
    for (a, b) in [(-90., -65.), (-59., 50.)] {
        // Pits occupy the kerbside strip. The raised 2.3 m through walk
        // starts behind them. The first pit and hedge belong to the fork.
        s.floor(91.175, (a + b) * 0.5, 2.35, b - a, 0.036, 0xcabda9);
        s.floor(90.31, (a + b) * 0.5, 0.16, b - a, 0.041, 0xb87d62);
        let start = a.max(-85.);
        row(s, pt(95.6, start), pt(0., b - start), (b - start) as usize);
        for i in 0..((b - a) / 3.) as i32 {
            let z = a + 2. + 3. * i as f32;
            s.floor(91.25, z, 2.17, 0.17, 0.045, 0xb87d62);
            let at = |x, z| vec3(x, verges::height(pt(x, z)) + 0.017, z);
            s.face(
                [
                    at(92.35, z),
                    at(92.35, z + 0.17),
                    at(94.62, z + 0.17),
                    at(94.62, z),
                ],
                c(0xb87d62),
            );
        }
    }
    for z in [
        -79., -71., -56., -48., -40., -32., -24., -16., -8., 0., 8., 16., 24., 32., 40., 48.,
    ] {
        let p = pt(91.38, z);
        let y = 0.038;
        s.tree_well(p, y, 0.);
        s.origin.y = y;
        s.scaled_tree(p.x, z, 4, 1.04);
        s.origin.y = 0.;
    }
    for z in [
        -51., -46., -31., -26., -20., -13., -6., 1., 8., 15., 22., 29., 36.,
    ] {
        s.clipped_crown(vec3(98., 0.96, z), vec3(1.45, 0.87, 1.67), 0x526b2b);
    }
}

// The pale central lane remains clear under the covered bridge. The
// paired rows stop short of the two opposing doors and the bridge piers.
fn beds(s: &mut Scene) {
    for side in [-1., 1.] {
        let z = 6. + side * 6.;
        for (a, b) in [(115.9, 136.), (145., 163.), (173., 193.)] {
            let x = (a + b) * 0.5;
            s.floor(x, z, b - a, 3.96, 0.043, 0xaba390);
            s.floor(x, z, b - a - 0.32, 3.64, 0.052, GRASS);
            row(s, pt(a + 0.2, z - side * 1.08), pt(b - a - 0.4, 0.), 16);
        }
        for (j, x) in [
            117.8, 122., 126.3, 130.5, 134.5, 146.8, 151., 155.6, 160.6, 175., 180., 185., 190.,
        ]
        .into_iter()
        .enumerate()
        {
            s.scaled_tree(
                x,
                z + 0.8 * side,
                [4, 1, 6, 0][j % 4],
                0.76 + (j % 3) as f32 * 0.064,
            );
        }
    }
    for (a, b) in [(117., 135.), (145., 163.)] {
        s.floor((a + b) * 0.5, -31.5, b - a, 4.9, 0.04, GRASS);
        row(s, pt(a, -33.2), pt(b - a, 0.), 16);
    }
    for x in [119., 123., 128., 133., 147., 151., 156., 161.] {
        s.scaled_tree(x, -31.4, 4, 0.76);
    }
    for z in [-26., -20., -14., -8., 17., 23., 29., 35., 40.] {
        let p = pt(113.5, z);
        s.origin.y = height(p);
        s.scaled_tree(p.x, z, 4, 0.9);
        s.origin.y = 0.;
    }
    for (a, b) in [(-28., -5.), (17., 42.)] {
        surface(s, [111., 115.7], [a, b], 0.041, GRASS);
        row(s, pt(111.7, a), pt(0., b - a), 24);
    }
}

pub(crate) fn build(s: &mut Scene) {
    lanes(s);
    edge(s);
    walk(s);
    beds(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lawn_ends_motor_access_and_the_wall_retains_the_upper_lane() {
        let scene = world();
        for x in 94..155 {
            assert!(!on_road(&scene, pt(x as f32, -74.)));
        }
        assert!(on_road(&scene, pt(177., -74.)));
        for z in [-42., 6., 32.] {
            assert_eq!(grade(pt(98., z)), 0.);
            assert_eq!(grade(pt(107., z)), RISE);
            assert_eq!(grade(pt(116., z)), 0.);
            assert!(!clear_segment(&scene.walls, pt(100., z), pt(102., z), 0.36));
            let p = pt(LIP, z);
            assert!(
                scene
                    .contact_candidates(p)
                    .any(|b| b.overlaps(p, 0.11, 0.15, 0.55))
            );
        }
        for side in [-1., 1.] {
            let row = |x: f32| {
                scene
                    .trees
                    .iter()
                    .any(|(p, _)| p.distance(pt(x, 6. + 6.8 * side)) < 0.05)
            };
            assert!(row(117.8) && row(160.6) && row(175.));
        }
        for (a, b) in [
            (pt(107., 6.), pt(162., 6.)),
            (pt(140.5, -3.), pt(140.5, 14.)),
        ] {
            assert!(clear_segment(&scene.walls, a, b, 2.2));
        }
    }
}
