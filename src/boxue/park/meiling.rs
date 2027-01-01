//! Meiling, between the north entrance loop and Longyun Lake.
//! The fieldstone and the two blossom colours follow the university's
//! spring photographs. The precise stone station and path widths are inferred.
use super::*;

const ROCK: Vec2 = Vec2::new(312., -326.);
const BARK: u32 = 0x584033;
// The university describes both pink and green-calyx plum cultivars.
// This is a decorative palette variant, not a surveyed tree inventory.
const GREEN_CALYX: u32 = 0xf5f5e4;

fn magnolia(s: &mut Scene, p: Vec2, seed: &mut Seed, hue: u32) {
    let base = xyz(p, height(p) - 0.08);
    s.wall(p.x, p.y, 0.34, 0.34);
    s.collider(base + Vec3::Y * 0.91, vec3(0.29, 1.9, 0.29));
    let fork = base + Vec3::Y * 1.34;
    s.rod(base, fork, 0.146, 0.092, 0x82745d, 6);
    for j in 0..8 {
        let d = dir(j as f32 * 2.4);
        let elbow = fork + xyz(d * (0.4 + seed.unit() * 0.64), 0.46 + seed.unit() * 0.93);
        s.rod(fork, elbow, 0.069, 0.042, BARK, 5);
        for k in -1..=1 {
            let tip = elbow
                + xyz(
                    d * (0.3 + seed.unit() * 0.44) + d.perp() * k as f32 * 0.48,
                    0.91 + seed.signed() * 0.43,
                );
            s.rod(elbow, tip, 0.036, 0.012, BARK, 4);
            for l in 0..3 {
                let a = dir(l as f32 * 2.4 + j as f32);
                let q = elbow.lerp(tip, 1. - l as f32 * 0.26);
                let bud = q + xyz(a * 0.16, 0.21);
                s.rod(q, bud, 0.016, 0.006, BARK, 3);
                for n in 0..4 {
                    let u = xyz(dir(n as f32 * PI * 0.5), 0.);
                    let v = vec3(-u.z, 0., u.x) * 0.076;
                    let b = bud + u * 0.073 + Vec3::Y * 0.135;
                    // The magnolia is an upright cup, with a tapered base
                    // and lighter tips rather than four flat, pointed flags.
                    let petal = [bud, b + v, b + Vec3::Y * 0.092 + u * 0.036, b - v];
                    let normal = (petal[1] - petal[0])
                        .cross(petal[2] - petal[0])
                        .normalize_or_zero();
                    let edge = shade(hue, 0.91 + n as f32 * 0.036);
                    s.emit_colored_quad(
                        petal,
                        [
                            shade(hue, 0.73).into(),
                            edge.into(),
                            shade(hue, 1.04).into(),
                            edge.into(),
                        ],
                        0.,
                        [normal; 4],
                    );
                }
            }
        }
    }
}

fn plum(s: &mut Scene, p: Vec2, seed: &mut Seed, hue: u32) {
    let k = 0.82 + seed.unit() * 0.5;
    let base = xyz(p, height(p) - 0.065);
    let lean = dir(seed.unit() * TAU);
    let knee = base + xyz(lean * 0.2, 0.65) * k;
    let fork = knee + xyz(-lean * 0.34, 0.83) * k;
    s.wall(p.x, p.y, 0.4, 0.4);
    s.collider(base + Vec3::Y * 0.92, vec3(0.34, 1.97, 0.34));
    s.rod(base, knee, 0.165, 0.125, 0xd4d1bb, 6);
    s.rod(knee, fork, 0.13, 0.098, BARK, 6);
    for i in 0..6 {
        let t = i as f32 / 5.;
        let d = dir(i as f32 * 2.4 + lean.x * 2.);
        let end = fork
            + xyz(
                d * (1.83 - 0.85 * t),
                1.32 + 1.31 * t + seed.signed() * 0.38,
            ) * k;
        let elbow =
            fork.lerp(end, 0.45) + xyz(d.perp() * (0.26 + lean.y * 0.21), -0.27 + lean.x * 0.24);
        s.rod(fork, elbow, 0.078, 0.05, BARK, 5);
        s.rod(elbow, end, 0.054, 0.014, BARK, 4);
        for j in [-1., 1.] {
            let twig = end.lerp(elbow, 0.42 + lean.x * j * 0.21);
            let tip = end + xyz(d.perp() * j * 0.74, 0.38 + seed.signed() * 0.43) * k;
            s.rod(twig, tip, 0.036, 0.009, BARK, 4);
            let center = tip.lerp(twig, 0.27);
            let spur = center + xyz(d * j * 0.58, 0.38 + lean.y * 0.32) * k;
            s.rod(twig, spur, 0.021, 0.007, BARK, 3);
            if hue == GREEN_CALYX {
                // A tiny pale green calyx at the branch tip; keep white
                // petals rather than painting the entire blossom green.
                let d = xyz(d, 0.) * 0.058 * k;
                let v = Vec3::Y * 0.052 * k;
                s.face([spur - d, spur - v, spur + d, spur + v], c(0x9cb386));
            }
            for side in 0..3 {
                let a = dir(i as f32 * 2.4 + side as f32 * 1.14 + j);
                let u = xyz(a, seed.signed() * 0.28) * k * 0.98;
                let v = if side == 2 {
                    xyz(a.perp(), 0.4)
                } else {
                    xyz(a.perp() * j * 0.36, 1.1)
                };
                let v = v * k;
                let q = center + xyz(a * 0.29, seed.signed() * 0.31);
                s.quad(
                    [q - u - v, q + u - v, q + u + v, q - u + v],
                    shade(hue, 0.85 + seed.unit() * 0.32),
                    6.3,
                );
            }
        }
    }
    // Scattered petals collect under the canopy and along the path.
    for _ in 0..45 {
        let q = p + dir(seed.unit() * TAU) * seed.unit().sqrt() * 3.12;
        let a = dir(seed.unit() * TAU) * (0.016 + seed.unit() * 0.023);
        let b = a.perp() * 0.79;
        s.face(
            [q - a, q - b, q + a, q + b].map(|r| xyz(r, height(r) + 0.038)),
            shade(hue, 1.07),
        );
    }
}

// Tapered brush strokes on the stone face, written in a 10×10 grid.
fn lettering(s: &mut Scene) {
    let mut stroke = |x: f32, points: &[(f32, f32)]| {
        let to = |p: (f32, f32)| pt(x + 0.089 * p.0, 1.91 - 0.084 * p.1);
        for (i, pair) in points.windows(2).enumerate() {
            let a = to(pair[0]);
            let b = to(pair[1]);
            let d = (b - a).normalize();
            let u = d.perp() * if i == 0 { 0.041 } else { 0.033 };
            let v = d.perp() * if i + 2 == points.len() { 0.021 } else { 0.038 };
            let plane = |q: Vec2| vec3(q.x, q.y, 0.846 - 0.16 * q.y);
            s.face(
                [
                    a - u - d * 0.012,
                    a + u - d * 0.012,
                    b + v + d * 0.012,
                    b - v + d * 0.012,
                ]
                .map(plane),
                c(0xbb3021),
            );
        }
    };
    let x = -1.09;
    // 梅
    stroke(x, &[(0., 3.4), (3.4, 2.9)]);
    stroke(x, &[(1.9, 0.3), (1.84, 6.1), (1.7, 9.6)]);
    stroke(x, &[(1.7, 3.6), (0.85, 5.62), (-0.13, 7.21)]);
    stroke(x, &[(2., 4.1), (3.12, 5.67)]);
    stroke(x, &[(5.1, 0.16), (4.3, 2.11), (3.25, 3.32)]);
    stroke(x, &[(4.54, 1.89), (9.53, 1.44)]);
    stroke(x, &[(4.78, 3.31), (4.24, 5.88), (3.71, 8.24), (9.65, 7.82)]);
    stroke(
        x,
        &[
            (4.74, 3.45),
            (8.83, 3.03),
            (8.32, 7.54),
            (7.99, 9.46),
            (6.86, 8.94),
        ],
    );
    stroke(x, &[(3.25, 5.93), (9.98, 5.41)]);
    stroke(x, &[(5.76, 4.02), (6.88, 5.04)]);
    stroke(x, &[(5.44, 6.43), (6.64, 7.34)]);
    let x = 0.12;
    // 岭
    stroke(x, &[(1.9, 1.1), (1.83, 7.12)]);
    stroke(x, &[(0.36, 3.16), (0.27, 7.57), (3.32, 6.92)]);
    stroke(x, &[(3.42, 2.94), (3.31, 7.76)]);
    stroke(x, &[(6.53, 0.25), (5.36, 2.52), (3.73, 4.76)]);
    stroke(x, &[(6.51, 0.83), (8.42, 3.17), (10.16, 4.06)]);
    stroke(x, &[(5.98, 3.25), (7.17, 4.63)]);
    stroke(x, &[(4.25, 5.88), (8.91, 5.34), (6.8, 8.07)]);
    stroke(x, &[(5.32, 7.39), (7.04, 8.54), (7.85, 9.79)]);
}

fn stone(s: &mut Scene) {
    s.origin = xyz(ROCK, height(ROCK));
    s.yaw = -1.17;
    s.oriented_wall(ROCK, s.yaw, 4.38, 1.86);
    s.collider(vec3(0., 1.12, 0.), vec3(4.21, 2.32, 1.52));
    // Broken upper ridge, planar cut face, chamfered rim and a darker seam.
    let outline = [
        (-2.08, 0.58),
        (-2.24, 1.02),
        (-1.96, 1.86),
        (-1.19, 2.17),
        (-0.7, 2.48),
        (0.26, 2.31),
        (1.36, 2.08),
        (1.91, 1.55),
        (2.08, 0.79),
        (1.49, 0.57),
        (0.26, 0.46),
        (-1.47, 0.49),
    ];
    let face = |x, y| vec3(x, y, 0.835 - 0.16 * y);
    for j in 0..outline.len() {
        let edge = |i: usize| {
            let (x, y) = outline[i % outline.len()];
            [
                face(x, y),
                vec3(x * 1.096, y * 1.053, 0.08),
                vec3(x * 0.92, y * 0.88, -0.95),
            ]
        };
        let [a, b, c1] = edge(j);
        let [d, e, f] = edge(j + 1);
        let tone = 0.76 + 0.153 * (j as f32 * 2.5).sin();
        s.quad([a, d, face(0., 1.34), face(0., 1.34)], c(0xb09b80), 29.);
        s.quad([a, b, e, d], shade(0xc7b89c, tone), 29.);
        s.quad([b, c1, f, e], shade(0x9b8875, tone), 29.);
        s.face(
            [c1, f, vec3(0., 1., -0.95), vec3(0., 1., -0.95)],
            c(0x86755c),
        );
    }
    for (x, z, w, h) in [
        (-0.69, 0., 2.13, 0.85),
        (1.57, -0.11, 1.26, 0.94),
        (-2.4, 0.21, 0.72, 0.66),
    ] {
        s.ball(vec3(x, 0.07, z), vec3(w, h, 1.12), 0x928068);
    }
    lettering(s);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

fn walk(s: &mut Scene, width: f32, knots: &[(f32, f32)]) {
    trail(s, width, knots, true);
}

// East of the lake bridge the two sides of Meiling Road are quite
// different. Fit the paving and the trees to the local road normal.
const WEST: Vec2 = Vec2::new(155., -407.);
const EAST: Vec2 = Vec2::new(215., -389.);
pub(super) fn frontage(p: Vec2) -> bool {
    let d = (EAST - WEST).normalize();
    let q = p - WEST;
    (1. ..59.).contains(&q.dot(d)) && (5. ..16.5).contains(&q.dot(d.perp()))
}

fn lakeside(s: &mut Scene) {
    let d = (EAST - WEST).normalize();
    let at = |along, across| WEST + d * along + d.perp() * across;
    let yaw = d.y.atan2(d.x);
    s.origin = xyz(at(30., 7.1), 0.);
    s.yaw = yaw;
    s.floor(0., 0., 56., 4.18, 0.023, 0xc6bdae);
    for i in 0..=14 {
        s.floor(-27.88 + i as f32 * 3.98, 0., 0.18, 4.18, 0.027, 0xa88270);
    }
    for k in [-1., 1.] {
        s.floor(0., k * 1.91, 56., 0.19, 0.028, 0xa88270);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for i in 0..7 {
        let q = at(5. + i as f32 * 7.96, 7.35);
        if margin(&s.roads, q, 1.) && clear(&s.walls, q, 1.8) {
            s.grow_tree(q, [6, 4, 0][i % 3], 0.66, true);
            s.tree_well(q, 0.03, yaw);
        }
    }
    // Open lawn with alternating tall and low fans. Keep clear of the
    // path around the cove, which is laid out later by lake::gardens.
    for (t, u, h) in [
        (23., 13., 0.23),
        (26., 14., 2.44),
        (28., 11., 0.33),
        (31., 14., 0.26),
        (33., 12., 2.86),
        (36., 14., 0.23),
        (39., 12., 0.42),
        (41., 13., 2.24),
        (44., 11., 0.27),
        (47., 12., 0.4),
        (50., 12., 2.7),
        (54., 11., 0.21),
    ] {
        let q = at(t, u);
        if !margin(&s.roads, q, 1.2) || !clear(&s.walls, q, 1.27) {
            continue;
        }
        if h > 1. {
            s.wall(q.x, q.y, 0.32, 0.32);
            s.rod(xyz(q, -0.04), xyz(q, h), 0.18, 0.14, 0x665039, 7);
        }
        bole::fronds(s, xyz(q, h));
    }
    for (t, u, r) in [
        (15., 12.5, 1.51),
        (18., 14., 1.3),
        (25., 11., 0.85),
        (46., 13., 0.91),
        (56., 12., 0.88),
    ] {
        let q = at(t, u);
        s.clipped_crown(xyz(q, r * 0.64), vec3(r, r * 0.87, r), 0x506e32);
    }
    // Shaded bank behind the opposite pavement. Leave irregular gaps
    // between the crowns instead of filling the whole slope with flowers.
    let mut seed = Seed(19261);
    for i in 0..31 {
        let q = at(i as f32 * 2.8 + seed.signed(), -19. - 3.4 * seed.signed());
        if margin(&s.roads, q, 2.5) && clear(&s.walls, q, 2.2) {
            let r = 1.35 + 1.19 * seed.unit();
            s.clipped_crown(
                xyz(q, r * 0.81),
                vec3(r, 1.15 * r, r),
                [0x405a31, 0x384f2e, 0x4a6230][i % 3],
            );
            if i % 3 == 0 {
                s.grow_tree(q, [1, 7, 4][i / 3 % 3], 1.15, true);
            }
        }
    }
    for i in 0..25 {
        let q = at(i as f32 * 3.55 + seed.signed(), -13. - 3.2 * seed.signed());
        if margin(&s.roads, q, 2.2) && clear(&s.walls, q, 2.4) {
            s.grow_tree(q, [4, 1, 7, 4][i % 4], 0.91 + 0.23 * seed.signed(), true);
            thicket(s, q + d.perp() * 1.13, 1.12, 0x506e2f, &mut seed);
        }
    }
}

// North landing of the crossing from Bole. The straight paved forecourt
// turns along the outside of the island, below the planted slope.
fn south_approach(s: &mut Scene) {
    let center = pt(254., -213.);
    let at = |i: usize, r: f32| {
        let a = 0.24 + i as f32 * 0.045;
        center - pt(a.cos(), a.sin()) * r
    };
    let paving = 0xd6cdbd;
    let joint = 0xa57860;
    s.floor(207., -223.6, 49., 10., 0.038, paving);
    for i in 0..=10 {
        let x = 185. + i as f32 * 4.5;
        s.floor(x, -223.6, 0.145, 10., 0.049, joint);
    }
    for z in [-219.45, -224., -227.9] {
        s.floor(207., z, 49., 0.14, 0.05, joint);
    }
    for i in 0..20 {
        for (a, b, color) in [
            (23.2, 23.42, 0xb6b0a4),
            (23.42, 25.9, paving),
            (25.9, 26.08, joint),
            (26.08, 30.6, paving),
        ] {
            let point = |k, r| xyz(at(k, r), 0.061);
            s.quad(
                [point(i, a), point(i + 1, a), point(i + 1, b), point(i, b)],
                c(color),
                24.,
            );
        }
    }
    // The two crossings of the apron share one open path past the pits.
    for (a, b) in [
        (pt(184., -226.), pt(229., -226.)),
        (pt(224., -218.), pt(224., -226.)),
        (pt(229., -226.), pt(235., -231.)),
        (pt(235., -231.), pt(241., -236.)),
    ] {
        s.roads.push(Road {
            a,
            b,
            width: 2.65,
            carriageway: false,
        });
    }
    for (i, p) in [
        pt(190., -221.),
        pt(198., -221.),
        pt(206., -221.),
        pt(214., -221.),
        at(2, 24.95),
        at(9, 24.95),
        at(16, 24.95),
    ]
    .into_iter()
    .enumerate()
    {
        if margin(&s.roads, p, 0.94) && clear(&s.walls, p, 2.) {
            s.tree_well(p, 0.065, 0.);
            s.grow_tree(p, [4, 0, 6][i % 3], 0.86, true);
        }
    }
    for (x, z) in [
        (188., -233.),
        (193., -231.),
        (205., -232.),
        (218., -231.),
        (222., -233.),
    ] {
        let p = pt(x, z);
        s.clipped_crown(xyz(p, height(p) + 0.84), vec3(1.58, 1.13, 1.38), 0x526a34);
    }
}

pub(super) fn build(s: &mut Scene) {
    land(s, pt(192., -380.), 102, 121);
    let start = s.roads.len();
    walk(
        s,
        2.35,
        &[
            (251., -366.8),
            (253., -351.),
            (254., -335.),
            (255., -323.),
            (263., -308.),
            (274., -300.),
        ],
    );
    // Paired approaches from Meiling Road meet the flared lakeside apron.
    for x in [250., 260.] {
        super::walk(s, 3.15, &[(x, -369.), (x + 8., -383.8)]);
    }
    paving::apron(s);
    walk(
        s,
        2.9,
        &[
            (325., -329.),
            (312., -330.),
            (299., -335.),
            (284., -346.),
            (269., -349.),
            (259., -343.),
            (254., -335.),
        ],
    );
    let grove_end = s.roads.len();
    walk(s, 2.4, &[(269., -349.), (257., -357.), (251., -366.8)]);
    walk(
        s,
        2.45,
        &[
            (286., -374.),
            (284., -346.),
            (273., -329.),
            (252., -315.),
            (240., -298.),
        ],
    );
    walk(
        s,
        2.25,
        &[
            (240., -290.),
            (237., -276.),
            (231., -265.),
            (233., -247.),
            (241., -236.),
        ],
    );
    for p in [pt(269., -349.), pt(284., -346.)] {
        junction(s, p, 2.12);
    }
    south_approach(s);
    stone(s);
    paving::verge(s);
    lakeside(s);
    let mut seed = Seed(10337);
    // White and mauve magnolia buds below the pink and pale plum canopy.
    for (j, (x, z)) in [
        (259., -376.),
        (269., -374.),
        (269., -369.),
        (273., -370.),
        (276., -365.),
        (279., -369.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        if margin(&s.roads, p, 1.58) && clear(&s.walls, p, 2.7) && !lake::reserved(p) {
            magnolia(
                s,
                p,
                &mut seed,
                if j % 3 == 0 { 0xcd83ae } else { 0xfff6f2 },
            );
        }
    }
    // Low groups on the bank opposite the trail lights. Leave the gap
    // immediately above the lake open to the stone court.
    for (j, (x, z)) in [
        (260., -351.),
        (264., -348.),
        (268., -354.),
        (275., -344.),
        (290., -338.),
        (294., -335.),
        (298., -332.),
        (302., -330.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        if margin(&s.roads, p, 1.24) && clear(&s.walls, p, 2.68) {
            plum(s, p, &mut seed, [0xef8bae, 0xe47d96, GREEN_CALYX][j % 3]);
        }
    }
    let mut n = 0;
    for (x, z, rx, rz, count) in [
        (263., -342., 39., 28., 160),
        (303., -332., 12., 15., 40),
        (234., -268., 20., 19., 35),
        (222., -332., 5., 23., 10),
    ] {
        for _ in 0..count {
            let p = pt(x + rx * seed.signed(), z + rz * seed.signed());
            if !margin(&s.roads[start..], p, 1.58)
                || !clear(&s.walls, p, 3.94)
                || p.distance(ROCK) < 4.4
                || !margin(&s.roads[..start], p, 2.1)
                || lake::reserved(p)
            {
                continue;
            }
            let color = [
                0xed859b,
                0xffb7c3,
                0xffe6da,
                0xd65c7e,
                GREEN_CALYX,
                0xf29eaf,
                0xda658c,
            ][n % 7];
            plum(s, p, &mut seed, color);
            n += 1;
        }
    }
    // Keep the first two hillside walks planted, independently of how
    // finely their centerlines are sampled for the map.
    for (j, index) in (start..grove_end).enumerate() {
        let r = s.roads[index];
        let n = (r.b - r.a).normalize().perp();
        for k in [-1., 1.] {
            let q = r.a.lerp(r.b, seed.unit()) + n * k * (3.3 + seed.unit() * 0.72);
            if !clear(&s.walls, q, 2.85)
                || !margin(&s.roads, q, 1.36)
                || q.distance(ROCK) < 5.
                || q.x > 314.
                || lake::reserved(q)
            {
                continue;
            }
            let hue = [0xfac7cb, 0xf095b3, 0xf191a8, 0xf7ede7][j % 4];
            plum(s, q, &mut seed, hue);
        }
    }
    for (i, (x, z)) in [
        (308., -323.),
        (312., -322.),
        (315., -324.),
        (309., -328.),
        (299., -342.),
        (264., -356.),
        (233., -256.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        thicket(s, p, 1.29, 0x7a993e, &mut seed);
        azalea_accent(s, p, 1.29, i);
    }
}

// The older university flower photographs show red and white azalea
// scattered among hill greenery. Reuse the existing decorative shrub
// footprint; petals do not enter the navigation or collision scene.
fn azalea_accent(s: &mut Scene, p: Vec2, scale: f32, variant: usize) {
    let hue = [0xd34c63, 0xf5e8e6, 0xb82f55][variant % 3];
    for i in 0..3 {
        let a = variant as f32 + i as f32 * TAU / 3.;
        let d = dir(a);
        let q = p + d * scale * 0.48;
        let o = xyz(q, height(q) + scale * (0.64 + 0.07 * i as f32));
        let u = xyz(d.perp(), 0.);
        let v = (Vec3::Y + xyz(d, 0.) * 0.52).normalize();
        for j in 0..5 {
            let a = j as f32 * TAU / 5.;
            let (sin, cos) = a.sin_cos();
            let tip = (u * cos + v * sin) * scale * 0.13;
            let side = (v * cos - u * sin) * scale * 0.056;
            s.face(
                [o, o + tip * 0.76 - side, o + tip, o + tip * 0.76 + side],
                shade(hue, 0.88 + j as f32 * 0.035),
            );
        }
    }
}

#[cfg(test)]
mod flora_tests {
    use super::*;
    #[test]
    fn green_calyx_variant_preserves_seed_and_collision_budget() {
        let mut normal = Scene::stage();
        let mut green = Scene::stage();
        let (mut a, mut b) = (Seed(17), Seed(17));
        plum(&mut normal, Vec2::ZERO, &mut a, 0xfffbee);
        plum(&mut green, Vec2::ZERO, &mut b, GREEN_CALYX);
        assert_eq!(a.0, b.0);
        assert_eq!(normal.walls.len(), green.walls.len());
        assert_eq!(
            normal.solids.as_ref().unwrap().len(),
            green.solids.as_ref().unwrap().len()
        );
        let count = |s: &Scene| s.parts.iter().map(|m| m.vertices.len()).sum::<usize>();
        assert_eq!(count(&green) - count(&normal), 6 * 2 * 4);
    }
    #[test]
    fn magnolia_petals_keep_the_original_quad_budget() {
        let mut s = Scene::stage();
        magnolia(&mut s, Vec2::ZERO, &mut Seed(18), 0xcd83ae);
        let tinted = s
            .parts
            .iter()
            .flat_map(|m| m.vertices.as_chunks::<4>().0)
            .filter(|q| q[0].color != q[2].color)
            .count();
        assert_eq!(tinted, 8 * 3 * 3 * 4);
        assert!(
            s.parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite() && v.normal.is_finite())
        );
    }
    #[test]
    fn azalea_petals_are_finite_and_non_colliding() {
        let mut s = Scene::stage();
        azalea_accent(&mut s, Vec2::ZERO, 1.29, 1);
        assert!(s.walls.is_empty() && s.solids.as_ref().unwrap().is_empty());
        assert_eq!(
            s.parts.iter().map(|m| m.vertices.len()).sum::<usize>(),
            3 * 5 * 4
        );
        assert!(
            s.parts
                .iter()
                .flat_map(|m| &m.vertices)
                .all(|v| v.position.is_finite() && v.normal.is_finite())
        );
    }
}
