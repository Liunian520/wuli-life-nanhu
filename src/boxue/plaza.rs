use super::*;

const PALE: u32 = 0xd4c7b4;
const STONE_JOINT: u32 = 0x968577;
const INLAY: u32 = 0xbba490;
const WALK: u32 = 0xdedcd5;

fn pave(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, y: f32, col: u32) {
    let p = vec3(x, y, z);
    let dx = Vec3::X * w * 0.5;
    let dz = Vec3::Z * d * 0.5;
    s.quad(
        [p - dx - dz, p + dx - dz, p + dx + dz, p - dx + dz],
        c(col),
        24.,
    );
}

pub(super) fn shrub(s: &mut Scene, p: Vec2, r: f32, seed: i32) {
    // Multiple small dense crowns give the four clipped groups a solid
    // silhouette without turning the open forecourt into a tree avenue.
    let mut rng = light::Seed(p.x.to_bits() ^ p.y.to_bits() ^ seed as u32);
    let base = s.origin.y;
    s.origin.y += campus::grade(p);
    s.oval(p.x, 0.047, p.y, r * 1.08, r, 0x4c632d);
    for i in 0..7 {
        let pos = p + dir(i as f32 * 2.4) * r * 0.56;
        let h = if i == 0 {
            1.45
        } else {
            0.66 + rng.unit() * 0.42
        };
        let q = xyz(if i == 0 { p } else { pos }, h * r * 0.5);
        s.ball(q, vec3(0.5, h * 0.44, 0.5) * r, 0x2c4825);
        for j in 0..9 {
            let angle = j as f32 * 1.27 + rng.unit() * 0.7;
            let u = xyz(dir(angle), 0.) * r * 0.79;
            let v = xyz(dir(angle).perp() * 0.36, h * 0.69) * r;
            let q = q + xyz(dir(angle).perp(), 0.18) * r * 0.19;
            s.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                shade(0x3c612a, 0.86 + rng.unit() * 0.3),
                6.,
            );
        }
    }
    s.origin.y = base;
}

// The bands are visible on 56889/b. The riser heights and slope through
// the arch are inferred. Use the same breakpoints for treads and contact.
const STEPS: [f32; 5] = [17.90, 18.43, 25.80, 26.33, 26.86];
const RISE: f32 = 0.145;
const TOE: f32 = 0.035;
const CENTER: Vec2 = Vec2::new(0., COURT);
fn terrace(r: f32, angle: f32) -> f32 {
    let edge = ((90. - angle.abs().to_degrees()) / 12.5).clamp(0., 1.);
    let ramp = ((12.5 - angle.abs().to_degrees()) / 5.).clamp(0., 1.);
    let steps = STEPS
        .iter()
        .map(|t| ((r - t) / TOE).clamp(0., 1.))
        .sum::<f32>();
    let run = ((r - 10.85) / (34.28 - 10.85)).clamp(0., 1.) * STEPS.len() as f32;
    let exit = ((52. - r) / (52. - 37.2)).clamp(0., 1.);
    (steps + (run - steps) * ramp) * RISE * edge * exit
}

fn turf(r: f32) -> f32 {
    // Two courses of granite and a gently crowned lawn.
    if r > 10.5 {
        0.13 * ((10.85 - r) / 0.04).clamp(0., 1.)
    } else {
        0.13 + 0.135 * ((10.5 - r) / 0.04).clamp(0., 1.) + 0.42 * (1. - (r / 10.11).powi(2)).max(0.)
    }
}
pub(super) fn court_height(p: Vec2) -> f32 {
    let d = p - CENTER;
    if d.x.abs() > 52. || !(-52. ..=10.85).contains(&d.y) {
        return 0.;
    }
    let r = d.length();
    if r <= 10.85 {
        turf(r)
    } else if d.y < 0. && r < 52. {
        terrace(r, d.x.atan2(-d.y))
    } else {
        0.
    }
}

fn round_lawn(s: &mut Scene) {
    let radii = [
        0., 2., 4., 6., 8., 9., 10.11, 10.39, 10.46, 10.5, 10.76, 10.81, 10.85,
    ];
    for pair in radii.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        let (color, kind) = if hi <= 10.11 {
            (GRASS, 25.)
        } else if hi == 10.5 || hi == 10.85 {
            (0x76695b, 0.)
        } else if lo == 10.11 || lo == 10.5 {
            (0xd2c3aa, 24.)
        } else {
            (0xf1e4cf, 24.)
        };
        for i in 0..144 {
            let p = |k: i32, r| xyz(CENTER + dir(k as f32 * PI / 72.) * r, turf(r) + 0.027);
            s.quad(
                [p(i, lo), p(i, hi), p(i + 1, hi), p(i + 1, lo)],
                c(color),
                kind,
            );
            if i % 3 == 0 && lo >= 10.11 {
                let u = xyz(dir(i as f32 * PI / 72.).perp() * 0.012, 0.);
                let a = p(i, lo) + Vec3::Y * 0.004;
                let b = p(i, hi) + Vec3::Y * 0.004;
                s.face([a - u, b - u, b + u, a + u], c(STONE_JOINT));
            }
        }
    }
}

// Stone courses follow the circular facade. The middle bay is a continuous
// ramp, the outer returns run out flush with the two tower approaches.
fn terraces(s: &mut Scene) {
    let mut radii = vec![
        10.85, 11.14, 17.62, 17.79, 19.1, 25.52, 25.69, 27.47, 33.8, 34.28, 37.2, 39.1, 52.,
    ];
    for r in STEPS {
        radii.extend([r, r + TOE, r + 0.125]);
    }
    radii.sort_by(f32::total_cmp);
    for i in -72i32..72 {
        let a = i as f32 * PI / 144.;
        let b = (i + 1) as f32 * PI / 144.;
        let polar = |theta: f32, r| xyz(CENTER + dir(theta) * r, terrace(r, theta) + 0.027);
        for pair in radii.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            if lo >= 39.1 && !(-9..9).contains(&i) {
                continue;
            }
            let drain = lo == 17.62 || lo == 25.52;
            let riser = STEPS.contains(&lo);
            let nose = STEPS.iter().any(|t| lo == t + TOE);
            let color = if drain {
                0x655e56
            } else if riser && !(-6..6).contains(&i) {
                0x8d7965
            } else if nose {
                0xf5e7cf
            } else if lo == 10.85 || lo == 33.8 {
                STONE_JOINT
            } else if lo >= 34.28 || (-6..6).contains(&i) {
                0xb7a494
            } else if (18.43..25.8).contains(&lo) {
                0xd6c6b0
            } else {
                PALE
            };
            s.quad(
                [polar(a, lo), polar(a, hi), polar(b, hi), polar(b, lo)],
                c(color),
                if drain || riser { 0. } else { 24. },
            );
            if drain {
                for j in 0..5 {
                    let t = a + (b - a) * ((j as f32 + 0.5) / 5.);
                    let u = xyz(dir(t).perp() * 0.016, 0.);
                    let p = polar(t, lo) + Vec3::Y * 0.006;
                    let q = polar(t, hi) + Vec3::Y * 0.006;
                    s.face([p - u, q - u, q + u, p + u], c(0xb1a48e));
                }
            }
            // Darker edge joints on both sides of the step-free approach.
            if !drain && !riser && (i % 6 == 0 || i.abs() == 10) {
                let u = xyz(dir(a).perp(), 0.)
                    * if i.abs() == 6 || i.abs() == 10 {
                        0.09
                    } else {
                        0.029
                    };
                let p = polar(a, lo) + Vec3::Y * 0.009;
                let q = polar(a, hi) + Vec3::Y * 0.009;
                s.quad([p - u, q - u, q + u, p + u], c(STONE_JOINT), 24.);
            }
        }
    }
}

fn forecourt(s: &mut Scene) {
    pave(s, 0., -258., 150., 69., 0.019, PALE);
    round_lawn(s);
    letters::build(s);
    terraces(s);
    for k in [-1., 1.] {
        for (x, z) in [(19.6, -267.5), (29.7, -250.5)] {
            s.origin.y = court_height(pt(k * x, z));
            shrub(s, pt(k * x, z), 3.28, x as i32);
            s.origin = Vec3::ZERO;
        }
        pave(s, k * 23., -236.5, 15.4, 8.1, 0.034, INLAY);
        pave(s, k * 23., -236.5, 14.8, 7.5, 0.038, PALE);
        for dz in [-2.4, 0., 2.4] {
            pave(s, k * 23., -236.5 + dz, 14., 0.17, 0.042, INLAY);
        }
        for (j, x) in [36., 51., 60., 69.].into_iter().enumerate() {
            street_tree(s, k * x, -227., j);
        }
        for x in [41., 54., 67.] {
            pave(s, k * x, -233., 9., 1.1, 0.033, INLAY);
        }
    }
}

// The short clipped edging is permeable. Raised street furniture has its
// own solid base so players can climb it.
fn hedge(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, h: f32) {
    let a = Vec3::X * w * 0.5;
    let b = Vec3::Z * d * 0.5;
    let h = h + campus::grade(pt(x, z));
    let top = Vec3::Y * h;
    s.floor(x, z, w, d, h, HEDGE);
    for k in [-1., 1.] {
        for (q, u) in [(vec3(x, 0., z) + k * a, b), (vec3(x, 0., z) + k * b, a)] {
            s.quad(
                [q - u, q + u, q + u + top, q - u + top],
                shade(HEDGE, 0.9 + 0.1 * k),
                13.,
            );
        }
    }
}

// Low planted beds sit below the first row of windows. Leave gaps in the
// edging for the entrance walks and the recessed stairways.
pub(super) fn border(s: &mut Scene, from: f32, to: f32, z: f32) {
    let (x, w) = ((from + to) * 0.5, to - from);
    pave(s, x, z, w, 2.64, 0.043, INLAY);
    s.floor(x, z, w - 0.38, 2.25, 0.048, GRASS);
    hedge(s, x, z + 0.76, w - 0.42, 0.68, 0.61);
    let n = (w / 5.4).round() as i32;
    for i in 0..n {
        let u = from + w * (i as f32 + 0.5) / n as f32;
        let r = [1.28, 0.98, 1.14][i as usize % 3];
        shrub(s, pt(u, z - 0.22), r, i);
    }
}

const TREE_ROWS: [f32; 10] = [
    -203., -195.5, -188., -142., -134., -126., -118., -106., -98., -90.,
];
const RECTANGLES: [(f32, f32); 3] = [(-195.75, 24.5), (-139.7, 11.6), (-97., 21.5)];
// The lower drives have short returns next to the library. Keep the clear
// crosswalk in front of the two side stairs, including the western offset.
fn drive_bed(z: f32, side: f32) -> (f32, f32) {
    if z > -100. && side > 0. {
        (62.65, 19.5)
    } else {
        (58.6, 27.6)
    }
}
fn extent(z: f32, side: f32) -> f32 {
    if z < -100. {
        13.5
    } else if side > 0. {
        7.
    } else {
        7.9
    }
}

pub(crate) fn beds(out: &mut Vec<campus::Bed>) {
    for k in [-1., 1.] {
        let mut add = |x: f32, z, w, d| out.push(campus::Bed::new(x * k, z, w, d));
        // Split the two planted borders at the stair shelters; the notch
        // continues through the entire bed to leave a clear landing.
        for (x, lo, hi, z, w) in [
            (34., -208., -183.5, -202., 13.8),
            (51.5, -129.5, -111.5, -122., 13.),
        ] {
            for (a, b) in [(lo, z - 2.96), (z + 2.96, hi)] {
                add(x, (a + b) * 0.5, w, b - a);
            }
        }
        for (z, d) in RECTANGLES {
            add(51.5, z, 13., d);
        }
        for x in [62., 69.] {
            for z in TREE_ROWS {
                add(x, z, 4.8, 5.4);
            }
        }
        for z in access::DRIVES {
            for sign in [-1., 1.] {
                let w = extent(z, sign);
                let (x, span) = drive_bed(z, sign);
                add(x, z + sign * (4.28 + w) * 0.5, span, w - 4.28);
            }
            add(45.76, z, 1.95, 8.5);
        }
        for z in [-203.5, -188.] {
            add(13.6, z, 13.1, 7.8);
        }
        // Narrow grass strips alternate with stone seats around the open
        // paved rectangle. The gaps all the way through are intentional.
        for z in MAST_Z {
            for dz in [-12., -4., 4., 12.] {
                add(MAST_X, z + dz, 1.88, 6.5);
            }
        }
    }
}

fn tree_box(s: &mut Scene, x: f32, z: f32, j: usize) {
    let (w, d, t) = (4.8, 5.4, 0.54);
    for k in [-1., 1.] {
        hedge(s, x, z + k * (d - t - 0.36) * 0.5, w - 0.36, t, 0.53);
        hedge(
            s,
            x + k * (w - t - 0.36) * 0.5,
            z,
            t,
            d - 0.36 - t * 2.,
            0.53,
        );
    }
    // Stone tree collars and clipped hedging around the outer double rows.
    // Raise the trunk with the crown of the planted bed, not the pavement.
    s.origin.y = campus::grade(pt(x, z));
    s.cube(x, 0.12, z, 2.64, 0.24, 2.64, 0xb0ab9e);
    s.floor(x, z, 2.27, 2.27, 0.246, 0x615644);
    s.origin.y += 0.24;
    s.scaled_tree(x, z, [1, 4, 7, 5, 4][j % 5], 0.59);
    s.origin.y = 0.;
}

// The planting strip on each side of a ramp ends before its flared mouth.
// Keep the walk between the small stair cover and the two files of trees.
fn planting(s: &mut Scene, k: f32) {
    for (x, z, w, d) in [(34., -189.65, 13.8, 12.3), (51.5, -114.8, 13., 6.6)] {
        hedge(s, k * x, z + d * 0.5 - 0.6, w - 0.36, 0.86, 0.53);
        for side in [-1., 1.] {
            hedge(s, k * x + side * (w * 0.5 - 0.6), z, 0.86, d - 1.8, 0.55);
        }
        for j in 0..4 {
            shrub(
                s,
                pt(k * x + (j as f32 - 1.5) * 2.94, z - d * 0.5 + 1.3),
                0.87,
                j,
            );
        }
    }
    hedge(s, k * 40.4, -201.8, 0.64, 10.8, 0.61);
    hedge(s, k * 57.5, -122., 0.62, 10., 0.62);
    hedge(s, k * 34., -207.2, 13., 0.83, 0.55);
    hedge(s, k * 51.5, -128.7, 12.2, 0.83, 0.55);
    // On the October 2026 aerial the inner lawns are open turf. The two
    // closest to the library contain a small grid of young trees.
    for x in [47.85, 55.15] {
        for (i, z) in [-104.8, -99.6, -94.4, -89.2].into_iter().enumerate() {
            let p = pt(k * x, z);
            s.origin.y = campus::grade(p);
            s.oval(p.x, 0.03, z, 0.61, 0.61, 0x736245);
            s.scaled_tree(p.x, z, [4, 1, 7, 0][i], 0.32);
            s.origin.y = 0.;
        }
    }
    // Adjacent double rows are small clipped trees. The taller and denser
    // row at the road has real breaks for the four vehicle approaches.
    for x in [62., 69.] {
        for (j, z) in TREE_ROWS.into_iter().enumerate() {
            tree_box(s, k * x, z, j + x as usize);
        }
    }
    for (j, z) in [
        -206., -197., -188., -177., -151., -141., -131., -121., -111., -101., -91., -84.,
    ]
    .into_iter()
    .enumerate()
    {
        let x = if k > 0. { 75.1 } else { -72.3 };
        if clear(&s.walls, pt(x, z), 1.15) {
            street_tree_strip(s, x, z, j);
        }
    }
    for z in access::DRIVES {
        for side in [-1., 1.] {
            let width = extent(z, side);
            let center = z + side * (4.28 + width) * 0.5;
            let (x, span) = drive_bed(z, side);
            hedge(s, k * x, z + side * 4.89, span - 0.5, 0.74, 0.71);
            for x in [x - span * 0.5 + 0.62, x + span * 0.5 - 0.62] {
                hedge(s, k * x, center, 0.77, width - 5.1, 0.66);
            }
            if width > 10. {
                // The ridged glazing sits in a low, square clipped border.
                hedge(s, k * 54.1, z + side * 9.95, 16.9, 0.85, 0.55);
                hedge(s, k * 61.98, z + side * 7.42, 0.85, 4.26, 0.55);
            }
        }
        hedge(s, k * 45.69, z, 1.07, 8.56, 0.81);
    }
    // The north road is tree lined even at the top of the open square.
    for (j, x) in [8.8, 17.3, 25.4, 43.6, 52.1, 60.7, 69.5]
        .into_iter()
        .enumerate()
    {
        street_tree(s, k * x, -209.26, j);
    }
    access::build(s, k);
}

fn street_tree_strip(s: &mut Scene, x: f32, z: f32, j: usize) {
    s.floor(x, z, 2.45, 6.8, 0.037, GRASS);
    s.scaled_tree(x, z, [4, 1, 7, 0, 4][j % 5], 1.24);
}

fn promenade(s: &mut Scene, k: f32) {
    let x = MAST_X * k;
    for z in MAST_Z {
        s.wall(x, z, 0.84, 0.84);
        s.cube(x, 0.23, z, 0.84, 0.46, 0.84, BASE);
        s.rod(vec3(x, 0.4, z), vec3(x, 15.45, z), 0.17, 0.064, 0xf2f1e6, 8);
        s.cube(x, 15.51, z, 0.26, 0.21, 0.26, WHITE);
        for side in [-1., 1.] {
            // White, paired lamp heads with downward-facing luminous panels.
            s.cube(x + side * 0.32, 15.24, z, 0.63, 0.082, 0.09, WHITE);
            s.cube(x + side * 0.65, 15.27, z, 0.42, 0.18, 0.75, WHITE);
            s.cube(x + side * 0.65, 15.16, z, 0.34, 0.06, 0.62, 0xfff4cb);
        }
        // Pale slab seats on the inner edge of the grass strips. Leave
        // breaks for walking from the colonnade into the square.
        for t in [-8., 8.] {
            s.cube(x, 0.19, z + t, 1.6, 0.38, 1.09, BASE);
            s.cube(x, 0.42, z + t, 1.86, 0.09, 1.33, TRIM);
        }
    }
}

// The three unequal masts stand on the small stepped plinth between the
// four northern lawn panels. The October overview shows bare poles.
fn flag_court(s: &mut Scene) {
    let z = -195.75;
    for i in 0..3 {
        let inset = 0.62 * i as f32;
        s.cube(
            0.,
            0.09 + 0.18 * i as f32,
            z,
            6.4 - inset,
            0.18,
            3.18 - inset,
            WALK,
        );
    }
    s.cube(0., 0.69, z, 4.9, 0.3, 1.09, 0x918c81);
    s.cube(0., 0.88, z, 5., 0.08, 1.22, WHITE);
    s.wall(0., z, 5., 1.22);
    for i in [-1., 0., 1.] {
        let x = i * 1.92;
        let top = if i == 0. { 14.4 } else { 13.36 };
        s.cube(x, 1.03, z, 0.37, 0.22, 0.37, FRAME);
        s.rod(vec3(x, 1.14, z), vec3(x, top, z), 0.105, 0.047, 0xd3d6d5, 8);
        s.rod(
            vec3(x - 0.16, 1.43, z),
            vec3(x - 0.085, top - 0.12, z),
            0.012,
            0.012,
            FRAME,
            4,
        );
        s.ball(vec3(x, top, z), Vec3::splat(0.087), 0xb5ada0);
    }
}

// Mark just the flat square. The inlays are integrated in the pavement
// material, so the same pixel never has to choose between depth layers
// only 2 mm apart. Real cutouts for all eight entrances stay in the mesh.
fn square(s: &mut Scene) {
    access::panels([-73.5, 73.5, -210., -64.], |x, z, w, d| {
        let p = vec3(x, 0.017, z);
        let dx = Vec3::X * w * 0.5;
        let dz = Vec3::Z * d * 0.5;
        s.quad(
            [p - dx - dz, p + dx - dz, p + dx + dz, p - dx + dz],
            c(WALK),
            24.25,
        );
    });
}

pub fn plaza_and_forecourt(s: &mut Scene) {
    forecourt(s);
    square(s);
    flag_court(s);
    for k in [-1., 1.] {
        promenade(s, k);
        planting(s, k);
    }
}

#[test]
fn open_square_connects_both_library_stairs() {
    let mut scene = Scene::default();
    plaza_and_forecourt(&mut scene);
    assert!(!clear(&scene.walls, pt(0., -195.75), 0.1));
    for x in -48..=42 {
        let p = pt(x as f32, -68.);
        assert!(clear(&scene.walls, p, 1.1));
        assert_eq!(campus::grade(p) + access::grade(p), 0.);
    }
    for x in -34..=34 {
        for z in -176..=-72 {
            let p = pt(x as f32, z as f32);
            assert_eq!(campus::grade(p) + access::grade(p), 0.);
            assert!(clear(&scene.walls, p, 1.0), "obstruction at {p:?}");
        }
    }
}

#[test]
fn plaza_inlays_share_one_depth_layer() {
    let mut scene = Scene::default();
    square(&mut scene);
    let panels: Vec<_> = scene
        .parts
        .iter()
        .flat_map(|m| m.vertices.as_chunks::<4>().0)
        .map(|q| {
            assert!(
                q.iter()
                    .all(|v| v.normal.w == 24.25 && v.position.y == 0.017)
            );
            (q[0].position.xz(), q[2].position.xz())
        })
        .collect();
    for (i, &(a, b)) in panels.iter().enumerate() {
        for &(c, d) in &panels[..i] {
            assert!((b.min(d) - a.max(c)).min_element() < 0.0001);
        }
    }
    for p in [
        pt(0., -125.),
        pt(5.8, -109.5),
        pt(37.5, -125.),
        pt(40.6, -93.),
    ] {
        assert_eq!(
            panels
                .iter()
                .filter(|(a, b)| p.cmpge(*a).all() && p.cmple(*b).all())
                .count(),
            1
        );
    }
}
